<script lang="ts">
  import Sheet from '../components/Sheet.svelte'
  import { app } from '../lib/store.svelte'
  import { api } from '../lib/api'
  import type { Tag, TagUnit } from '../lib/types'

  let {
    open = $bindable(false), tag = null as Tag | null, onremoved,
  }: { open?: boolean; tag?: Tag | null; onremoved?: (id: number) => void } = $props()

  const EMOJIS = ['🍸', '🍺', '🍷', '🥃', '🍾', '🧉', '🥤', '💧', '🧊', '🍋', '🍓', '🧂', '🍬', '🥖', '🧀', '🥩', '🐟', '🍤', '🍟', '🥜', '☕', '🧻', '🧴', '🧽', '⛽', '🏷️']
  let name = $state('')
  let emoji = $state('🏷️')
  let unit = $state<TagUnit>('L')
  let minQtyText = $state('')
  let busy = $state(false)

  function parseMinQty(text: string): number | null {
    const value = text.trim()
    if (!value) return null
    if (!/^(?:\d+(?:[.,]\d+)?|[.,]\d+)$/.test(value)) return NaN
    const number = Number(value.replace(',', '.'))
    return Number.isFinite(number) ? number : NaN
  }

  const minQty = $derived(parseMinQty(minQtyText))
  const invalidMinQty = $derived(Number.isNaN(minQty))

  $effect(() => {
    if (open) {
      name = tag?.name ?? ''
      emoji = tag?.emoji ?? '🏷️'
      unit = tag?.unit ?? 'L'
      minQtyText = tag?.min_qty?.toLocaleString('pt-BR', { useGrouping: false, maximumSignificantDigits: 21 }) ?? ''
    }
  })

  async function save() {
    if (!name.trim() || invalidMinQty) return
    busy = true
    try {
      const body = { name: name.trim(), emoji, unit, min_qty: minQty }
      if (tag) await api(`/api/tags/${tag.id}`, { method: 'PATCH', body })
      else await api('/api/tags', { body })
      app.toast(tag ? 'Grupo atualizado' : 'Grupo criado', 'ok', emoji)
      open = false
      app.loadInventory()
    } catch (e) {
      app.fail(e)
    } finally {
      busy = false
    }
  }
  async function remove() {
    if (!tag || !confirm(`Apagar o grupo "${tag.name}"? Os itens continuam na despensa.`)) return
    try {
      await api(`/api/tags/${tag.id}`, { method: 'DELETE' })
      onremoved?.(tag.id)
      open = false
      await app.loadInventory()
    } catch (e) {
      app.fail(e)
    }
  }
</script>

<Sheet bind:open title={tag ? 'Editar grupo' : 'Novo grupo'}>
  <label class="field">
    <span>Nome</span>
    <input class="input" bind:value={name} placeholder="Ex.: Vodka, Cerveja, Açúcar" maxlength="30" />
  </label>
  <div class="label" style="margin-bottom:8px">Ícone</div>
  <div class="emojis">
    {#each EMOJIS as e}<button class="emo" class:on={emoji === e} onclick={() => (emoji = e)}>{e}</button>{/each}
  </div>
  <div class="two">
    <label class="field">
      <span>Somar em</span>
      <select class="input" bind:value={unit}>
        <option value="L">litros (L)</option>
        <option value="ml">mililitros (ml)</option>
        <option value="kg">quilos (kg)</option>
        <option value="g">gramas (g)</option>
        <option value="un">unidades</option>
      </select>
    </label>
    <label class="field">
      <span>Mínimo do grupo</span>
      <input class="input" type="text" inputmode="decimal" bind:value={minQtyText} placeholder="Ex.: 0,5" aria-invalid={invalidMinQty} aria-describedby={invalidMinQty ? 'group-min-error' : undefined} />
    </label>
  </div>
  {#if invalidMinQty}<p class="small" id="group-min-error">Digite um número igual ou maior que zero, sem a unidade (ex.: 0,5).</p>{/if}
  <p class="small muted">Ex.: Vodka em litros com mínimo 0,5 → entra na lista de compras quando a soma de todas as marcas ficar abaixo de 0,5 L.</p>
  {#snippet footer()}
    <div class="row">
      {#if tag}<button class="btn danger" onclick={remove}>Apagar</button>{/if}
      <button class="btn grow" onclick={save} disabled={busy || !name.trim() || invalidMinQty}>Salvar grupo</button>
    </div>
  {/snippet}
</Sheet>

<style>
  .emojis {
    display: grid;
    grid-template-columns: repeat(9, 1fr);
    gap: 5px;
    margin-bottom: 16px;
  }
  .emo {
    aspect-ratio: 1;
    border-radius: 12px;
    font-size: 20px;
    background: var(--card);
    border: 1.5px solid var(--line);
  }
  .emo.on {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .two {
    display: grid;
    grid-template-columns: 1.2fr 1fr;
    gap: 10px;
  }
</style>
