<script lang="ts">
  import Sheet from '../components/Sheet.svelte'
  import { untrack } from 'svelte'
  import { api, ApiError, type Job } from '../lib/api'
  import { app } from '../lib/store.svelte'
  import type { Inventory, Item } from '../lib/types'

  type Result = { id: number; name: string; status: 'imported' | 'skipped' | 'failed'; error?: string }
  let { open = $bindable(false), onimported }: { open?: boolean; onimported: () => void } = $props()
  let inventory = $state<Item[]>([])
  let loading = $state(false)
  let loadError = $state('')
  let query = $state('')
  let selected = $state<number[]>([])
  let busy = $state(false)
  let results = $state<Result[]>([])
  let uncertain = $state('')
  let startError = $state('')
  let jobId = $state('')
  let jobIds: number[] = []
  let loadVersion = 0
  const visible = $derived([...inventory].filter((i) => i.name.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())).sort((a, b) => a.name.localeCompare(b.name)))
  const failed = $derived(results.filter((r) => r.status === 'failed'))
  const canAi = $derived(!!app.settings?.openrouter_key_set)

  $effect(() => {
    if (open) untrack(() => { void load() })
  })

  async function load() {
    const version = ++loadVersion
    loading = true
    loadError = ''
    try {
      const data = await api<Inventory>('/api/inventory')
      if (version !== loadVersion) return
      inventory = data.items
      selected = selected.filter((id) => inventory.some((item) => item.id === id))
    } catch (e) {
      if (version !== loadVersion) return
      loadError = e instanceof Error ? e.message : 'Não foi possível carregar a despensa.'
    } finally {
      if (version === loadVersion) loading = false
    }
  }

  function toggle(id: number) {
    if (selected.includes(id)) selected = selected.filter((value) => value !== id)
    else if (selected.length < 12) selected = [...selected, id]
  }

  async function submit(ids: number[]) {
    if (busy || uncertain || !ids.length || !canAi) return
    busy = true
    startError = ''
    try {
      const response = await api<{ job_id: string }>('/api/ai/import-beverages', { body: { item_ids: ids } })
      if (!response?.job_id) throw new Error('Resposta sem identificação do trabalho.')
      jobId = response.job_id
      jobIds = [...ids]
    } catch (e) {
      if (e instanceof ApiError && ((e.status >= 400 && e.status < 500) || (e.status === 503 && e.message === 'Chave do OpenRouter não configurada'))) {
        startError = e.message
      } else {
        uncertain = `${e instanceof Error ? e.message : 'Não foi possível iniciar.'} A importação pode continuar no servidor. Confira o cardápio antes de tentar novamente para evitar duplicatas.`
        onimported()
      }
      busy = false
      return
    }
    await poll()
  }

  async function poll() {
    if (!jobId) return
    busy = true
    uncertain = ''
    try {
      const started = Date.now()
      let wait = 1200
      while (Date.now() - started < 55 * 60_000) {
        await new Promise((resolve) => setTimeout(resolve, wait))
        wait = Math.min(2500, wait + 200)
        const job = await api<Job<{ items: Result[] }>>(`/api/ai/jobs/${encodeURIComponent(jobId)}`)
        if (job.status === 'pending') continue
        if (job.status !== 'done' || !Array.isArray(job.result?.items)) throw new Error(job.error || 'Não foi possível obter o resultado completo.')
        const received = job.result.items
        results = [...results.filter((r) => !jobIds.includes(r.id)), ...received]
        const incomplete = received.length !== jobIds.length || jobIds.some((id) => !received.some((r) => r.id === id))
        jobId = ''
        jobIds = []
        selected = []
        onimported()
        if (incomplete) uncertain = 'O resultado veio incompleto. Confira o cardápio antes de tentar novamente.'
        return
      }
      throw new Error('A consulta demorou demais.')
    } catch (e) {
      uncertain = `${e instanceof Error ? e.message : 'Não foi possível obter o resultado.'} A importação pode continuar no servidor. Confira o cardápio antes de tentar novamente para evitar duplicatas.`
      onimported()
    } finally {
      busy = false
    }
  }
</script>

<Sheet bind:open title="Importar da despensa" full>
  <p class="intro">Escolha até 12 itens. A IA cria uma ilustração de bebida usando a foto da despensa como referência. Os itens importados ficam disponíveis no Bar; a despensa e seu estoque não são alterados nem sincronizados.</p>
  {#if !canAi}<p class="notice">Configure a chave do OpenRouter em Ajustes para usar a IA.</p>{/if}
  {#if busy}
    <p class="notice" role="status">Criando as bebidas, uma por vez… Isso pode levar vários minutos. Você pode fechar esta tela: o trabalho continua no servidor. Volte aqui para acompanhar.</p>
  {/if}
  {#if uncertain}<p class="notice" role="alert">{uncertain}</p>{/if}
  {#if startError}<p class="notice" role="alert">{startError}</p>{/if}
  {#if uncertain}
    {#if jobId}<button class="btn soft block" disabled={busy} onclick={poll}>Consultar andamento novamente</button>{/if}
    <button class="btn soft block" style="margin-top:8px" disabled={busy} onclick={() => { uncertain = ''; jobId = ''; jobIds = []; results = []; selected = [] }}>Entendi, começar uma nova seleção</button>
  {/if}
  {#if results.length}
    <section aria-label="Resultado da importação" aria-live="polite">
      <h3>Resultado</h3>
      {#each results as result (result.id)}
        <div class="result"><b>{result.name}</b><span>{result.status === 'imported' ? 'Importado' : result.status === 'skipped' ? 'Ignorado' : 'Falhou'}</span>{#if result.error}<small>{result.error}</small>{/if}</div>
      {/each}
    </section>
    {#if failed.length && !uncertain}
      <button class="btn soft block" style="margin-top:12px" disabled={busy || !canAi} onclick={() => submit(failed.map((r) => r.id))}>Tentar novamente apenas os que falharam ({failed.length})</button>
    {/if}
    {#if !uncertain}<button class="btn soft block" style="margin-top:8px" disabled={busy} onclick={() => { results = []; selected = [] }}>Selecionar outros itens</button>{/if}
  {:else if !uncertain}
    {#if loading}<p role="status">Carregando despensa…</p>
    {:else if loadError}
      <p role="alert">{loadError}</p><button class="btn soft" onclick={load}>Tentar carregar novamente</button>
    {:else}
      <label class="field"><span>Buscar na despensa</span><input class="input" type="search" bind:value={query} placeholder="Nome do item" /></label>
      <p class="count">{selected.length}/12 selecionados</p>
      {#if !visible.length}<p>{inventory.length ? 'Nenhum item encontrado.' : 'A despensa está vazia.'}</p>{/if}
      <div class="list">
        {#each visible as item (item.id)}
          <label class="option">
            <input type="checkbox" checked={selected.includes(item.id)} disabled={busy || (!selected.includes(item.id) && selected.length >= 12)} onchange={() => toggle(item.id)} />
            {#if item.photo}<img src={item.photo} alt="" />{:else}<span class="placeholder">🥤</span>{/if}
            <span>{item.name}</span>
          </label>
        {/each}
      </div>
    {/if}
  {/if}
  {#snippet footer()}
    {#if !results.length && !uncertain}
      <button class="btn block" disabled={busy || loading || !!loadError || !canAi || !selected.length} onclick={() => submit(selected)}>{busy ? 'Importando…' : `Importar ${selected.length || ''} ${selected.length === 1 ? 'item' : 'itens'}`}</button>
    {/if}
  {/snippet}
</Sheet>

<style>
  .intro { color: var(--muted); line-height: 1.45; margin: 0 0 14px; }
  .notice { padding: 12px; border-radius: 14px; background: var(--card); margin: 10px 0; }
  .count { color: var(--muted); font-weight: 700; margin: 10px 0; }
  .list { display: grid; gap: 8px; }
  .option { display: flex; align-items: center; gap: 12px; padding: 9px; border: 1px solid var(--line); border-radius: 15px; font-weight: 700; }
  .option input { width: 20px; height: 20px; flex: none; accent-color: var(--accent); }
  .option img, .placeholder { width: 48px; height: 48px; object-fit: cover; border-radius: 10px; background: var(--card-2); }
  .placeholder { display: grid; place-items: center; font-size: 24px; }
  .result { padding: 10px 0; border-bottom: 1px solid var(--line); display: flex; flex-wrap: wrap; justify-content: space-between; gap: 6px; }
  .result small { flex-basis: 100%; color: var(--muted); }
</style>