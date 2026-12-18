<!-- One library skin in the grid. -->
<script lang="ts">
  import { t } from '../../lib/i18n.svelte';
  import type { Skin } from '../../lib/types';
  import Badge from '../ui/Badge.svelte';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import Spinner from '../ui/Spinner.svelte';
  import { isWorn, library } from './library.svelte';
  import { skinPicture } from './render';

  let {
    skin,
    delay,
    onedit,
    ondelete,
    onmenu,
  }: {
    skin: Skin;
    /** Milliseconds before the card fades in. */
    delay: number;
    onedit: () => void;
    ondelete: () => void;
    onmenu: (event: MouseEvent) => void;
  } = $props();

  const selected = $derived(library.selectedId === skin.id);
</script>

<div
  class={['skin', { selected }]}
  style="animation-delay: {delay}ms"
  role="group"
  aria-label={skin.name}
  oncontextmenu={onmenu}
>
  <button
    type="button"
    class="pick"
    aria-pressed={selected}
    onclick={() => (library.selectedId = skin.id)}
  >
    <span class="picture">
      {#if skin.image}
        {#await skinPicture(skin.id, skin.image, skin.variant)}
          <Spinner />
        {:then picture}
          <img src={picture} alt="" />
        {/await}
      {/if}
    </span>
    <span class="name" title={skin.name}>{skin.name}</span>
    <span class="badges">
      <Badge>{t(`skins.${skin.variant}`)}</Badge>
      {#if isWorn(skin)}<Badge><Icon name="check" size={12} />{t('skins.applied')}</Badge>{/if}
    </span>
  </button>
  <div class="tools">
    <IconButton icon="pencil" label={t('skins.editName', { name: skin.name })} onclick={onedit} />
    <IconButton
      icon="trash"
      label={t('skins.deleteName', { name: skin.name })}
      onclick={ondelete}
    />
  </div>
  {#if library.applyingId === skin.id}
    <div class="overlay"><Spinner size={32} /></div>
  {/if}
</div>

<style>
  .skin {
    position: relative;
    border: 2px solid var(--border);
    border-radius: 18px;
    background: var(--list-bg);
    animation: appear 0.25s var(--ease) backwards;
  }

  .skin.selected {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 12%, var(--list-bg));
  }

  .pick {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    width: 100%;
    height: 100%;
    padding: 10px;
    border-radius: 16px;
    cursor: pointer;
  }

  .picture {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    aspect-ratio: 3 / 4;
  }

  img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    image-rendering: pixelated;
  }

  .name {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 650;
  }

  .badges {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 4px;
  }

  .tools {
    position: absolute;
    top: 6px;
    right: 6px;
    display: flex;
    border-radius: 10px;
    background: var(--modal-bg);
    opacity: 0;
  }

  .skin:hover .tools,
  .skin:focus-within .tools {
    opacity: 1;
  }

  .overlay {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 16px;
    background: color-mix(in srgb, var(--s-floor) 60%, transparent);
  }

  @keyframes appear {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
</style>
