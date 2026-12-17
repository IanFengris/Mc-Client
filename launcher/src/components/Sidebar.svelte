<script lang="ts">
  import { appName } from '../lib/app';
  import { t } from '../lib/i18n.svelte';
  import { app, PAGES } from '../lib/stores.svelte';
  import AccountSwitcher from './AccountSwitcher.svelte';
</script>

<nav
  class="flex w-52 flex-col gap-1 border-r border-(--border) bg-(--surface) p-3"
  aria-label={t('nav.label')}
>
  <div class="px-3 py-2 text-lg font-bold">{appName}</div>
  {#each PAGES as page (page)}
    <button
      class="cursor-pointer rounded-lg px-3 py-2 text-left {app.page === page
        ? 'bg-(--accent) text-white'
        : 'hover:bg-(--bg)'}"
      aria-current={app.page === page ? 'page' : undefined}
      onclick={() => (app.page = page)}
    >
      {t(`nav.${page}`)}
    </button>
  {/each}
  <div class="mt-auto max-h-1/2 overflow-auto"><AccountSwitcher /></div>
</nav>
