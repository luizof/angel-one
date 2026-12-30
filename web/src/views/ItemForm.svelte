<script lang="ts">
  import Sheet from '../components/Sheet.svelte'
  import PhotoInput from '../components/PhotoInput.svelte'
  import QtyEditor from '../components/QtyEditor.svelte'
  import { app } from '../lib/store.svelte'
  import { api, runJob } from '../lib/api'
  import type { ContentUnit, Item, Tag, TagUnit } from '../lib/types'
  import { COUNT_UNITS } from '../lib/inv'
  import { burst } from '../lib/fx'
  import { tada } from '../lib/sound'

  let { open = $bindable(false), item = null as Item | null, presetTag = null as number | null }: { open?: boolean; item?: Item | null; presetTag?: number | null } = $props()

  let name = $state('')
  let photo = $state<string | null>(null)
  let original = $state<string | null>(null)
  let tagIds = $state<number[]>([])
  let countUnit = $state('garrafa')
  let contentAmount = $state<number | null>(null)
  let contentUnit = $state<ContentUnit | ''>('ml')
  let fractional = $state(true)
  let quantity = $state(1)
  let minQty = $state<number | null>(null)
  let busy = $state(false)
  let photoBusy = $state(false)
  let key = $state(0)
  let newTag = $state('')
  let newTagUnit = $state<TagUnit>('L')
  let addingTag = $state(false)
  type PhotoSuggestion = { name: string | null; count_unit: string | null; content_amount: number | null; content_unit: string | null; quantity: number | null }
  let suggestionStatus = $state<'idle' | 'loading' | 'done' | 'error'>('idle')
  let suggestionError = $state('')
  let generation = 0
  let edited = { name: false, unit: false, content: false, fractional: false, quantity: false }

  $effect(() => {
    if (open) {
      name = item?.name ?? ''
      photo = item?.photo ?? null
      original = item?.photo_original ?? null
      tagIds = [...(item?.tag_ids ?? (presetTag != null ? [presetTag] : []))]
      countUnit = item?.count_unit ?? 'garrafa'
      contentAmount = item?.content_amount ?? null
      contentUnit = item?.content_unit ?? 'ml'
      fractional = item?.fractional ?? true
      quantity = item?.quantity ?? 1
      minQty = item?.min_qty ?? null
      addingTag = false
      photoBusy = false
      key = item?.id ?? 0
      suggestionStatus = 'idle'
      suggestionError = ''
      edited = { name: false, unit: false, content: false, fractional: false, quantity: false }
      return () => { generation++ }
    }
  })

  function photoGuard() {
    const request = generation
    return () => request === generation && open
  }

  // Captura a sessão no início do upload, antes da ilustração automática.
  function photoUploadStart() {
    generation++
    const isCurrent = photoGuard()
    suggestionStatus = 'idle'
    return (url: string | null) => {
      if (!isCurrent()) return false
      if (url === null) return true
      if (item) return true
      // Descarte sugestões da foto anterior, mas preserve tudo que foi digitado.
      if (!edited.name) name = ''
      const preserveUnit = edited.unit || edited.content || edited.quantity || edited.fractional
      if (!preserveUnit) { countUnit = 'garrafa'; fractional = true }
      if (!edited.content) { contentAmount = null; contentUnit = 'ml' }
      if (!edited.quantity) quantity = 1
      if (!app.settings?.openrouter_key_set) return true
      suggestionStatus = 'loading'
      void runJob<PhotoSuggestion>('/api/ai/item-photo', { url }).then((r) => {
        if (!isCurrent() || item || original !== url) return
        if (r && !edited.name && !name.trim() && typeof r.name === 'string' && r.name.trim()) name = r.name.trim().slice(0, 60)
        if (r && !edited.unit && !edited.quantity && !edited.content && !edited.fractional && typeof r.count_unit === 'string' && COUNT_UNITS.includes(r.count_unit)) {
          countUnit = r.count_unit
          fractional = ['garrafa', 'galão', 'vidro', 'pote'].includes(countUnit)
        }
        const compatibleUnit = r?.count_unit === countUnit || (r?.count_unit == null && !edited.unit && !edited.quantity)
        if (r && compatibleUnit && !edited.content && contentAmount == null && typeof r.content_amount === 'number' && Number.isFinite(r.content_amount) && r.content_amount > 0 && r.content_unit && ['ml', 'L', 'g', 'kg', 'un'].includes(r.content_unit)) {
          contentAmount = r.content_amount
          contentUnit = r.content_unit as ContentUnit
        }
        // Quantidade é número de embalagens visíveis, nunca nível restante.
        if (r && !edited.quantity && !edited.unit && r.count_unit === countUnit && COUNT_UNITS.includes(countUnit) && Number.isSafeInteger(r.quantity) && r.quantity! > 0) quantity = r.quantity!
        suggestionStatus = 'done'
      }).catch((e: unknown) => {
        if (!isCurrent() || item || original !== url) return
        suggestionError = e instanceof Error ? e.message : 'Não foi possível analisar a foto.'
        suggestionStatus = 'error'
      })
      return true
    }
  }

  // sugestão: garrafas e galões costumam ser fracionados
  function setUnit(u: string) {
    edited.unit = true
    countUnit = u
    if (!item && !edited.fractional) fractional = ['garrafa', 'galão', 'vidro', 'pote'].includes(u)
  }

  function toggleTag(id: number) {
    tagIds = tagIds.includes(id) ? tagIds.filter((x) => x !== id) : [...tagIds, id]
  }

  async function createTag() {
    if (!newTag.trim()) return
    try {
      const t = await api<Tag>('/api/tags', { body: { name: newTag.trim(), unit: newTagUnit, emoji: null, min_qty: null } })
      tagIds = [...tagIds, t.id]
      newTag = ''
      addingTag = false
      app.loadInventory()
    } catch (e) {
      app.fail(e)
    }
  }

  async function save() {
    if (!name.trim()) return
    busy = true
    try {
      const body = {
        name: name.trim(), photo, photo_original: original, tag_ids: tagIds, count_unit: countUnit,
        content_amount: contentAmount || null, content_unit: contentAmount ? contentUnit || null : null,
        fractional, min_qty: minQty === null || (minQty as unknown) === '' ? null : Number(minQty),
      }
      if (item) {
        await api(`/api/items/${item.id}`, { method: 'PATCH', body })
        if (Math.abs(quantity - item.quantity) > 1e-9) await api(`/api/items/${item.id}/adjust`, { body: { quantity, reason: 'ajuste' } })
      } else {
        await api('/api/items', { body: { ...body, quantity } })
        tada()
        burst('confetti', innerWidth / 2, innerHeight * 0.4, 60)
      }
      app.toast(item ? 'Item atualizado' : 'Item na despensa!', 'ok', '📦')
      open = false
      app.loadInventory()
    } catch (e) {
      app.fail(e)
    } finally {
      busy = false
    }
  }

  async function remove() {
    if (!item || !confirm(`Apagar "${item.name}" da despensa?`)) return
    try {
      await api(`/api/items/${item.id}`, { method: 'DELETE' })
      app.toast('Item apagado', 'info', '🗑️')
      open = false
      app.loadInventory()
    } catch (e) {
      app.fail(e)
    }
  }

  const tags = $derived([...app.inventory.tags].sort((a, b) => a.name.localeCompare(b.name)))
</script>

<Sheet bind:open title={item ? 'Editar item' : 'Novo item'} full>
  {#key key}
    <div class="field">
      <span>Foto</span>
      <PhotoInput bind:photo bind:original bind:busy={photoBusy} mode="clean" aspect="1 / 1" onuploadstart={photoUploadStart} {photoGuard} />
      {#if photoBusy}
        <button class="btn sm ghost" onclick={() => { generation++; photoBusy = false; suggestionStatus = 'idle'; key++ }}>Continuar sem aguardar a foto</button>
      {/if}
      {#if suggestionStatus === 'loading'}
        <p class="small muted" role="status">Analisando a foto original para sugerir dados… Você pode preencher os campos enquanto isso.</p>
      {:else if suggestionStatus === 'done'}
        <p class="small muted" role="status">Sugestões da foto preenchidas quando possível. Confira nome, embalagem, conteúdo e quantidade antes de salvar.</p>
      {:else if suggestionStatus === 'error'}
        <p class="small" role="status">Não foi possível sugerir os dados: {suggestionError} Preencha manualmente para continuar.</p>
      {/if}
    </div>
  {/key}

  <label class="field">
    <span>Nome</span>
    <input class="input" bind:value={name} oninput={() => (edited.name = true)} placeholder="Ex.: Vodka Absolut 1 L" maxlength="60" />
  </label>

  <div class="field">
    <span>Grupos (tags)</span>
    <div class="tags">
      {#each tags as t (t.id)}
        <button class="chip" class:on={tagIds.includes(t.id)} onclick={() => toggleTag(t.id)}>{t.emoji ?? '🏷️'} {t.name} <small>({t.unit})</small></button>
      {/each}
      <button class="chip add" onclick={() => (addingTag = !addingTag)}>＋ novo grupo</button>
    </div>
    {#if addingTag}
      <div class="newtag">
        <input class="input" bind:value={newTag} placeholder="Ex.: Vodka" maxlength="30" />
        <select class="input" bind:value={newTagUnit}>
          <option value="L">litros</option>
          <option value="ml">ml</option>
          <option value="kg">kg</option>
          <option value="g">g</option>
          <option value="un">unidades</option>
        </select>
        <button class="btn sm" onclick={createTag} disabled={!newTag.trim()}>Criar</button>
      </div>
      <small class="muted">A unidade do grupo é usada para somar tudo (ex.: Vodka em litros soma garrafas de 750 ml e de 1 L).</small>
    {/if}
  </div>

  <div class="two">
    <label class="field">
      <span>Conta-se em</span>
      <select class="input" value={countUnit} onchange={(e) => setUnit((e.target as HTMLSelectElement).value)}>
        {#each COUNT_UNITS as u}<option value={u}>{u}</option>{/each}
      </select>
    </label>
    <div class="field">
      <span>Conteúdo de cada</span>
      <div class="content">
        <input class="input" type="number" inputmode="decimal" step="any" min="0" bind:value={contentAmount} oninput={() => (edited.content = true)} placeholder="750" />
        <select class="input" bind:value={contentUnit} onchange={() => (edited.content = true)}>
          <option value="ml">ml</option>
          <option value="L">L</option>
          <option value="g">g</option>
          <option value="kg">kg</option>
          <option value="un">un</option>
        </select>
      </div>
    </div>
  </div>

  <button class="frac" onclick={() => { edited.fractional = true; fractional = !fractional }}>
    <span class="switch" class:on={fractional}></span>
    <span><b>Pode ficar pela metade</b><small>Mostra o nível da {countUnit} aberta (¼, ½, ¾)</small></span>
  </button>

  <div class="field" style="margin-top:16px">
    <span>Quantidade agora</span>
    <QtyEditor bind:value={quantity} {fractional} unit={countUnit} onchange={() => (edited.quantity = true)} />
  </div>

  <label class="field">
    <span>Estoque mínimo deste item (opcional)</span>
    <input class="input" type="number" inputmode="decimal" step="any" min="0" bind:value={minQty} placeholder="Deixe vazio se o mínimo for pelo grupo" />
  </label>

  {#snippet footer()}
    <div class="row">
      {#if item}<button class="btn danger" onclick={remove}>Apagar</button>{/if}
      <button class="btn grow" onclick={save} disabled={busy || photoBusy || !name.trim()}>{busy ? 'Salvando…' : photoBusy ? 'Aguardando a foto…' : 'Salvar item'}</button>
    </div>
  {/snippet}
</Sheet>

<style>
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .tags small {
    opacity: 0.6;
  }
  .chip.add {
    color: var(--accent);
    border-style: dashed;
  }
  .newtag {
    display: grid;
    grid-template-columns: 1fr 110px auto;
    gap: 8px;
    margin-top: 10px;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1.3fr;
    gap: 10px;
  }
  .content {
    display: grid;
    grid-template-columns: 1fr 76px;
    gap: 6px;
  }
  .content .input {
    padding-right: 10px;
  }
  .frac {
    display: flex;
    align-items: center;
    gap: 12px;
    text-align: left;
  }
  .frac b {
    display: block;
  }
  .frac small {
    color: var(--muted);
    font-weight: 700;
  }
</style>
