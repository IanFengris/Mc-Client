<!-- The Skins page: preview and capes on the left, the library on the right. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { library, loadAccount, loadSkins } from '../components/skins/library.svelte';
  import SkinGrid from '../components/skins/SkinGrid.svelte';
  import SkinModal from '../components/skins/SkinModal.svelte';
  import SkinRail from '../components/skins/SkinRail.svelte';
  import Button from '../components/ui/Button.svelte';
  import EmptyState from '../components/ui/EmptyState.svelte';
  import Spinner from '../components/ui/Spinner.svelte';
  import TextField from '../components/ui/TextField.svelte';
  import { t } from '../lib/i18n.svelte';
  import { app } from '../lib/stores.svelte';

  const SEARCH_DELAY_MS = 250;

  let modal: SkinModal;
  let typed = $state('');
  let query = $state('');

  const matches = $derived(library.skins.filter((skin) => skin.name.toLowerCase().includes(query)));

  onMount(loadSkins);

  $effect(() => {
    // Reload what the account wears whenever another account is selected.
    void app.accounts.selected;
    loadAccount();
  });

  $effect(() => {
    const next = String(typed).trim().toLowerCase();
    const timer = setTimeout(() => (query = next), SEARCH_DELAY_MS);
    return () => clearTimeout(timer);
  });
</script>

<section class="flex items-start gap-4 p-6">
  <SkinRail />

  <div class="flex min-w-0 flex-1 flex-col gap-4">
    <h1 class="text-2xl">{t('nav.skins')}</h1>
    <div class="flex gap-2">
      <div class="flex-1">
        <TextField
          type="search"
          placeholder={t('skins.search')}
          aria-label={t('skins.search')}
          bind:value={typed}
        />
      </div>
      <Button variant="primary" icon="plus" onclick={() => modal.show()}>{t('skins.add')}</Button>
    </div>

    {#if library.loading}
      <div class="flex justify-center p-8"><Spinner size={32} /></div>
    {:else if library.libraryError}
      <div role="alert" class="flex items-center gap-3">
        <span class="select-text">{library.libraryError}</span>
        <Button icon="refresh" onclick={loadSkins}>{t('skins.retry')}</Button>
      </div>
    {:else}
      <SkinGrid skins={matches} onadd={() => modal.show()} onedit={(skin) => modal.show(skin)} />
      {#if query && !matches.length}
        <EmptyState icon="search" title={t('skins.noMatch')} />
      {/if}
    {/if}
  </div>
</section>

<SkinModal bind:this={modal} />
