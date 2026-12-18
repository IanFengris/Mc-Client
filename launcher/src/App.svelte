<script lang="ts">
  import { onMount } from 'svelte';
  import Sidebar from './components/Sidebar.svelte';
  import Toasts from './components/ui/Toasts.svelte';
  import { watchGames } from './lib/games.svelte';
  import { t } from './lib/i18n.svelte';
  import { app, loadApp, showError } from './lib/stores.svelte';
  import { applyTheme, DEFAULT_LOOK } from './lib/theme';
  import Browse from './pages/Browse.svelte';
  import Content from './pages/Content.svelte';
  import Home from './pages/Home.svelte';
  import Instances from './pages/Instances.svelte';
  import Logs from './pages/Logs.svelte';
  import Placeholder from './pages/Placeholder.svelte';
  import Screenshots from './pages/Screenshots.svelte';
  import Settings from './pages/Settings.svelte';

  onMount(() => {
    watchGames().catch(showError);
    loadApp();
  });

  $effect(() => {
    if (!app.settings) return applyTheme(DEFAULT_LOOK);
    document.documentElement.lang = app.settings.language;
    applyTheme(app.settings);
  });
</script>

<div class="flex h-screen">
  <Sidebar />
  <main class="flex-1 overflow-auto">
    {#if app.error}
      <div class="card m-4 flex items-center justify-between gap-4" role="alert">
        <span class="select-text">{app.error}</span>
        <button class="button" onclick={() => (app.error = '')}>{t('error.dismiss')}</button>
      </div>
    {/if}
    {#if app.page === 'home'}
      <Home />
    {:else if app.page === 'instances'}
      <Instances />
    {:else if app.page === 'browse'}
      <Browse />
    {:else if app.page === 'content'}
      <Content />
    {:else if app.page === 'screenshots'}
      <Screenshots />
    {:else if app.page === 'logs'}
      <Logs />
    {:else if app.page === 'settings'}
      <Settings />
    {:else}
      <Placeholder />
    {/if}
  </main>
</div>

<Toasts />
