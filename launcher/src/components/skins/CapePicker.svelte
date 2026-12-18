<!-- The account's capes as thumbnails, plus "no cape". -->
<script lang="ts">
  import { t } from '../../lib/i18n.svelte';
  import Card from '../ui/Card.svelte';
  import Icon from '../ui/Icon.svelte';
  import { library, selectCape } from './library.svelte';
  import { capeFront } from './render';
</script>

<Card title={t('skins.capes')}>
  <div class="row">
    <button
      type="button"
      title={t('skins.noCape')}
      aria-label={t('skins.noCape')}
      aria-pressed={!library.capes.some((cape) => cape.active)}
      onclick={() => selectCape(null)}
    >
      <Icon name="x" />
    </button>
    {#each library.capes as cape (cape.id)}
      <button
        type="button"
        title={cape.name}
        aria-label={cape.name}
        aria-pressed={cape.active}
        onclick={() => selectCape(cape.id)}
      >
        {#await capeFront(cape.image) then picture}<img src={picture} alt="" />{/await}
      </button>
    {/each}
  </div>
</Card>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  button {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 60px;
    overflow: hidden;
    border: 2px solid var(--border-2);
    border-radius: 8px;
    color: var(--muted);
    cursor: pointer;
  }

  button[aria-pressed='true'] {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    image-rendering: pixelated;
  }
</style>
