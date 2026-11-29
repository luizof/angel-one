<script lang="ts">
  import { app } from '../lib/store.svelte'
  import { router } from '../lib/router.svelte'
  import type { Equipment } from '../lib/types'
  import Icon from '../components/Icon.svelte'
  import Sheet from '../components/Sheet.svelte'
  import EquipmentForm from './EquipmentForm.svelte'

  let query = $state('')
  let formOpen = $state(false)
  let editing = $state<Equipment | null>(null)
  let detailOpen = $state(false)
  const selectedId = $derived(Number(router.path.split('/')[2]) || null)
  const selected = $derived(app.equipment.find((e) => e.id === selectedId))
  const list = $derived(app.equipment.filter((e) => e.name.toLocaleLowerCase('pt-BR').includes(query.trim().toLocaleLowerCase('pt-BR'))))

  $effect(() => {
    detailOpen = !!selected
  })

  function create() {
    editing = null
    formOpen = true
  }
  function edit(e: Equipment) {
    detailOpen = false
    router.go('/equipamentos', true)
    editing = e
    setTimeout(() => (formOpen = true), 250)
  }
  function closeDetail() {
    router.go('/equipamentos', true)
  }
</script>

<div class="page equipment-page">
  <div class="page-title">
    <button class="icon-btn" onclick={() => router.go('/')} aria-label="Voltar ao Convés"><Icon name="back" /></button>
    <div class="grow">
      <h1>Equipamentos</h1>
      <div class="sub">Tudo que tem a bordo para curtir o mar.</div>
    </div>
    {#if app.isCrew}<button class="icon-btn add" onclick={create} aria-label="Cadastrar equipamento"><Icon name="plus" /></button>{/if}
  </div>

  {#if app.equipment.length > 6}
    <div class="search"><Icon name="search" size={18} /><input type="search" bind:value={query} placeholder="Buscar equipamentos" /></div>
  {/if}

  {#if list.length}
    <div class="grid stagger">
      {#each list as e (e.id)}
        <button class="equipment" onclick={() => router.go(`/equipamentos/${e.id}`)}>
          <div class="photo">
            {#if e.photo}<img src={e.photo} alt="" loading="lazy" />{:else}<span>🛥️</span>{/if}
          </div>
          <h2>{e.name}</h2>
          {#if e.description}<p>{e.description}</p>{/if}
        </button>
      {/each}
    </div>
  {:else if app.loaded}
    <div class="card empty">
      <div class="art">🛟</div>
      <p>{query ? 'Nenhum equipamento com esse nome.' : 'Nenhum equipamento cadastrado ainda.'}</p>
      {#if app.isCrew && !query}<button class="btn" style="margin-top:14px" onclick={create}>Cadastrar equipamento</button>{/if}
    </div>
  {/if}
</div>

<Sheet bind:open={detailOpen} onclose={closeDetail}>
  {#if selected}
    <div class="detail-photo">
      {#if selected.photo}<img src={selected.photo} alt="" />{:else}<span>🛥️</span>{/if}
    </div>
    <h2 class="detail-name">{selected.name}</h2>
    {#if selected.description}<p class="detail-text">{selected.description}</p>{/if}
    {#if app.isCrew}<button class="btn soft block" style="margin-top:18px" onclick={() => edit(selected)}><Icon name="edit" size={18} /> Editar equipamento</button>{/if}
  {/if}
</Sheet>

{#if app.isCrew}<EquipmentForm bind:open={formOpen} item={editing} />{/if}

<style>
  .add { background:var(--accent); color:var(--accent-ink); border:0; box-shadow:0 8px 18px -8px var(--accent); }
  .search { display:flex; align-items:center; gap:10px; padding:0 14px; height:48px; margin-bottom:16px; border-radius:16px; background:var(--card); border:1px solid var(--line); color:var(--muted); }
  .search input { flex:1; width:100%; border:0; outline:none; background:none; }
  .grid { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:15px; }
  .equipment { min-width:0; text-align:left; transition:transform .3s var(--spring); }
  .equipment:active { transform:scale(.96); }
  .photo { aspect-ratio:4/3; border-radius:23px; overflow:hidden; background:var(--card-2); box-shadow:var(--shadow); display:grid; grid-template-rows:minmax(0,1fr); place-items:center; }
  .photo img { width:100%; height:100%; object-fit:cover; }
  .photo span { font-size:45px; }
  .equipment h2 { font-size:18px; margin:8px 2px 3px; }
  .equipment p { margin:0 2px; color:var(--muted); font-size:13px; line-height:1.25; display:-webkit-box; -webkit-line-clamp:2; line-clamp:2; -webkit-box-orient:vertical; overflow:hidden; }
  .detail-photo { height:240px; margin:-10px -20px 0; background:var(--card-2); display:grid; grid-template-rows:minmax(0,1fr); overflow:hidden; place-items:center; }
  .detail-photo img { width:100%; height:100%; object-fit:cover; }
  .detail-photo span { font-size:75px; }
  .detail-name { font-size:28px; margin:4px 0 10px; }
  .detail-text { white-space:pre-wrap; color:var(--muted); line-height:1.55; }
</style>
