<!-- The library: the "add" tile, one card per skin, their menu and the delete question. -->
<script lang="ts">
  import { t } from '../../lib/i18n.svelte';
  import type { Skin } from '../../lib/types';
  import ConfirmDialog from '../ui/ConfirmDialog.svelte';
  import ContextMenu, { type MenuItem } from '../ui/ContextMenu.svelte';
  import Icon from '../ui/Icon.svelte';
  import { applySkin, deleteSkin, microsoftAccount } from './library.svelte';
  import SkinCard from './SkinCard.svelte';

  const STAGGER_MS = 30;
  const MAX_STAGGERED = 12;

  let { skins, onadd, onedit }: { skins: Skin[]; onadd: () => void; onedit: (skin: Skin) => void } =
    $props();

  let menu: ContextMenu;
  let target = $state<Skin>();
  let confirming = $state(false);

  const items = $derived<MenuItem[]>([
    {
      label: t('skins.apply'),
      icon: 'check',
      disabled: !microsoftAccount(),
      onclick: () => target && applySkin(target.id),
    },
    { label: t('skins.editShort'), icon: 'pencil', onclick: () => target && onedit(target) },
    { label: t('skins.delete'), icon: 'trash', danger: true, onclick: () => (confirming = true) },
  ]);

  function askDelete(skin: Skin) {
    target = skin;
    confirming = true;
  }

  function openMenu(skin: Skin, event: MouseEvent) {
    target = skin;
    menu.show(event);
  }
</script>

<div class="grid-skins">
  <button type="button" class="add" onclick={onadd}>
    <Icon name="plus" size={32} />
    {t('skins.addNew')}
  </button>
  {#each skins as skin, index (skin.id)}
    <SkinCard
      {skin}
      delay={Math.min(index, MAX_STAGGERED) * STAGGER_MS}
      onedit={() => onedit(skin)}
      ondelete={() => askDelete(skin)}
      onmenu={(event) => openMenu(skin, event)}
    />
  {/each}
</div>

<ContextMenu bind:this={menu} {items} />

<ConfirmDialog
  bind:open={confirming}
  title={t('skins.delete')}
  message={t('skins.confirmDelete', { name: target?.name ?? '' })}
  confirmLabel={t('skins.delete')}
  danger
  onconfirm={() => target && deleteSkin(target.id)}
/>

<style>
  .grid-skins {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 12px;
  }

  .add {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-height: 260px;
    border: 2px dashed var(--border-2);
    border-radius: 18px;
    color: var(--muted);
    font-weight: 650;
    cursor: pointer;
  }

  .add:hover {
    border-color: var(--accent);
    color: var(--text);
  }

  .add:hover :global(svg) {
    color: var(--accent);
  }
</style>
