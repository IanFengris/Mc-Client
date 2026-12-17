<script lang="ts">
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { LOADERS, type AppError, type Loader, type LoaderVersion } from '../lib/types';
  import Select from './ui/Select.svelte';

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

<Select
  label={t('instances.loader')}
  options={LOADERS.map(([value, label]) => ({ value, label }))}
  bind:value={() => loader.type, (value) => (loader.type = value as Loader['type'])}
  onchange={() => (loader.version = null)}
/>

{#if type !== 'vanilla'}
  {#if loading}
    <p class="text-sm text-(--muted)">{t('instances.loading')}</p>
  {:else if versions.length === 0}
    <p class="text-sm text-(--muted)">{t('instances.noBuilds', { version: mcVersion })}</p>
  {:else}
    <Select
      label={t('instances.loaderVersion')}
      options={versions.map((version) => ({
        value: version.id,
        label: version.label + (version.recommended ? ' ★' : ''),
      }))}
      bind:value={() => loader.version ?? '', (value) => (loader.version = value)}
    />
  {/if}
{/if}
