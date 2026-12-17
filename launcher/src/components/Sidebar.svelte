<!-- Brand, main navigation and the account switcher. -->
<script lang="ts">
  import { appName } from '../lib/app';
  import { t } from '../lib/i18n.svelte';
  import { app, PAGES, type Page } from '../lib/stores.svelte';
  import AccountSwitcher from './AccountSwitcher.svelte';
  import Icon, { type IconName } from './ui/Icon.svelte';

  const ICONS: Record<Page, IconName> = {
    home: 'home',
    instances: 'boxes',
    browse: 'compass',
    skins: 'shirt',
    screenshots: 'image',
    settings: 'settings',
  };
</script>

<nav aria-label={t('nav.label')}>
  <div class="brand">
    <span class="logo-mark" aria-hidden="true"><i></i><i></i><i></i></span>
    <span class="truncate">{appName}</span>
  </div>
  {#each PAGES as page (page)}
    <button
      type="button"
      class="item"
      aria-current={app.page === page ? 'page' : undefined}
      onclick={() => (app.page = page)}
    >
      <Icon name={ICONS[page]} />
      {t(`nav.${page}`)}
    </button>
  {/each}
  <div class="mt-auto max-h-1/2 overflow-auto"><AccountSwitcher /></div>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 13rem;
    flex-shrink: 0;
    padding: 0.75rem;
    border-right: 1px solid var(--border);
    background: color-mix(in srgb, var(--bg) 55%, transparent);
    backdrop-filter: blur(10px);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 4px 14px;
    font-size: 15px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.18em;
  }

  .logo-mark {
    display: flex;
    flex-shrink: 0;
    align-items: flex-start;
    justify-content: center;
    gap: 2.5px;
    width: 30px;
    height: 30px;
    padding: 7px 6px;
    border-radius: 10px;
    background: linear-gradient(
      135deg,
      color-mix(in srgb, var(--accent) 65%, #fff),
      var(--accent) 50%,
      color-mix(in srgb, var(--accent) 65%, var(--s-floor))
    );
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.55),
      inset 0 -3px 0 rgb(0 0 0 / 0.26),
      0 4px 14px -4px var(--accent);
  }

  i {
    width: 4px;
    height: 14px;
    border-radius: 2px;
    background: #fff;
  }

  i:nth-child(2) {
    height: 9px;
    opacity: 0.85;
  }

  i:nth-child(3) {
    height: 6px;
    opacity: 0.7;
  }

  .item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    border-radius: 10px;
    color: var(--muted);
    font-weight: 650;
    text-align: left;
    cursor: pointer;
    transition:
      background-color 0.15s var(--ease),
      color 0.15s var(--ease);
  }

  .item:hover {
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    color: var(--text);
  }

  .item[aria-current='page'] {
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 45%, transparent);
    color: var(--text);
  }
</style>
