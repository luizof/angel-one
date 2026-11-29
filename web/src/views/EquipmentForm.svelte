<script lang="ts">
  import Sheet from '../components/Sheet.svelte'
  import PhotoInput from '../components/PhotoInput.svelte'
  import { app } from '../lib/store.svelte'
  import { api } from '../lib/api'
  import type { Equipment } from '../lib/types'
  import { burst } from '../lib/fx'
  import { tada } from '../lib/sound'

  let {
    open = $bindable(false), item = null as Equipment | null,
  }: { open?: boolean; item?: Equipment | null } = $props()

  let name = $state('')
  let description = $state('')
  let photo = $state<string | null>(null)
  let original = $state<string | null>(null)
  let photoBusy = $state(false)
  let saving = $state(false)

  $effect(() => {
    if (!open) return
    name = item?.name ?? ''
    description = item?.description ?? ''
    photo = item?.photo ?? null
    original = item?.photo_original ?? null
  })

  async function save() {
    if (!name.trim() || photoBusy || saving) return
    saving = true
    try {
      const body = {
        name: name.trim(), description: description.trim(),
        photo, photo_original: original,
      }
      if (item) await api(`/api/equipment/${item.id}`, { method: 'PATCH', body })
      else {
        await api('/api/equipment', { body })
        tada()
        burst('sparkles', innerWidth / 2, innerHeight * 0.4)
      }
      app.toast(item ? 'Equipamento atualizado' : 'Equipamento a bordo!', 'ok', '🛥️')
      open = false
      app.loadEquipment()
    } catch (e) {
      app.fail(e)
    } finally {
      saving = false
    }
  }

  async function remove() {
    if (!item || !confirm(`Remover "${item.name}" da lista de equipamentos?`)) return
    try {
      await api(`/api/equipment/${item.id}`, { method: 'DELETE' })
      app.toast('Equipamento removido da lista', 'info', '🛟')
      open = false
      app.loadEquipment()
    } catch (e) {
      app.fail(e)
    }
  }
</script>

<Sheet bind:open title={item ? 'Editar equipamento' : 'Novo equipamento'} full>
  <label class="field">
    <span>Nome do equipamento</span>
    <input class="input" bind:value={name} placeholder="Ex.: Jet ski, prancha, snorkel…" maxlength="80" />
  </label>
  <label class="field">
    <span>Sobre ele (opcional)</span>
    <textarea class="input" bind:value={description} rows="4" maxlength="1000" placeholder="Para que serve, onde fica guardado, dicas de uso…"></textarea>
  </label>
  <div class="field">
    <span>Foto no ambiente de uso</span>
    <PhotoInput bind:photo bind:original bind:busy={photoBusy}
      mode="equipment" contextName={name} contextDescription={description} aspect="4 / 3" />
    <small class="muted">A foto original é preservada. A IA ilustra o equipamento no lugar onde ele é usado — um jet ski no mar, por exemplo.</small>
  </div>
  {#snippet footer()}
    <div class="row">
      {#if item}<button class="btn danger" onclick={remove}>Remover</button>{/if}
      <button class="btn grow" onclick={save} disabled={!name.trim() || photoBusy || saving}>
        {saving ? 'Salvando…' : photoBusy ? 'Aguardando ilustração…' : 'Salvar equipamento'}
      </button>
    </div>
  {/snippet}
</Sheet>
