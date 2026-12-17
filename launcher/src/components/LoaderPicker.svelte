<script lang="ts">
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { LOADERS, type AppError, type Loader, type LoaderVersion } from '../lib/types';

  let {
    mcVersion,
    loader = $bindable(),
    versions = $bindable(),
    onError,
  }: {
    mcVersion: string;
    loader: Loader;
    versions: LoaderVersion[];
    onError: (message: string) => void;
  } = $props();

  let loading = $state(false);
  // Only the two inputs of the request, so picking a build does not load the list again.
  const type = $derived(loader.type);

  $effect(() => {
    const wanted = { type, mcVersion };
    versions = [];
    if (wanted.type === 'vanilla' || !wanted.mcVersion) return;
    let outdated = false;
    loading = true;
    api
      .loaderVersions(wanted.type, wanted.mcVersion)
      .then((list) => {
        if (outdated) return;
        versions = list;
        if (!list.some((version) => version.id === loader.version)) {
          loader.version = (list.find((version) => version.recommended) ?? list[0])?.id ?? null;
        }
      })
      .catch((failure: AppError) => !outdated && onError(failure.message))
      .finally(() => !outdated && (loading = false));
    return () => (outdated = true);
  });
</script>

<label class="flex items-center justify-between">
  {t('instances.loader')}
  <select class="field" bind:value={loader.type} onchange={() => (loader.version = null)}>
    {#each LOADERS as [id, name] (id)}
      <option value={id}>{name}</option>
    {/each}
  </select>
</label>

{#if type !== 'vanilla'}
  {#if loading}
    <p class="text-sm text-(--muted)">{t('instances.loading')}</p>
  {:else if versions.length === 0}
    <p class="text-sm text-(--muted)">{t('instances.noBuilds', { version: mcVersion })}</p>
  {:else}
    <label class="flex items-center justify-between">
      {t('instances.loaderVersion')}
      <select class="field" bind:value={loader.version}>
        {#each versions as version (version.id)}
          <option value={version.id}>{version.label}{version.recommended ? ' ★' : ''}</option>
        {/each}
      </select>
    </label>
  {/if}
{/if}
