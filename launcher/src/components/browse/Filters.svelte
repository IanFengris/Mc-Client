<!-- The search and filter bar of the Browse page. Edits `filters` in place. -->
<script module lang="ts">
  import type { Sort } from '../../lib/types';

  /** What the user has chosen. `sort` is null until they pick one. */
  export interface Chosen {
    query: string;
    sort: Sort | null;
    categories: string[];
    compatibleOnly: boolean;
    mcVersion: string;
    loader: string;
  }

  /** A fresh set of filters. */
  export const defaultFilters = (): Chosen => ({
    query: '',
    sort: null,
    categories: [],
    compatibleOnly: true,
    mcVersion: '',
    loader: '',
  });

  /** Without a choice: downloads for an empty search, relevance once something is typed. */
  export const effectiveSort = (filters: Chosen): Sort =>
    filters.sort ?? (filters.query ? 'relevance' : 'downloads');
</script>

<script lang="ts">
  import Select from '../ui/Select.svelte';
  import TextField from '../ui/TextField.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import * as api from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import { showError } from '../../lib/stores.svelte';
  import type { Category, ContentKind } from '../../lib/types';

  let {
    filters = $bindable(),
    kind,
    categories,
  }: { filters: Chosen; kind: ContentKind; categories: Category[] } = $props();

  const SORTS: Sort[] = ['relevance', 'downloads', 'follows', 'newest', 'updated'];
  const LOADERS = ['fabric', 'quilt', 'forge'];

  let releases = $state<string[]>([]);
  const sort = $derived(effectiveSort(filters));

  // The version list is only needed once "only compatible" is off.
  $effect(() => {
    if (filters.compatibleOnly || releases.length) return;
    api
      .gameVersions()
      .then((list) => (releases = list.filter((v) => v.type === 'release').map((v) => v.id)))
      .catch(showError);
  });

  function toggle(id: string) {
    const has = filters.categories.includes(id);
    filters.categories = has
      ? filters.categories.filter((c) => c !== id)
      : [...filters.categories, id];
  }
</script>

<div class="flex flex-col gap-2">
  <div class="flex flex-wrap items-center gap-2">
    <div class="min-w-48 flex-1">
      <TextField
        type="search"
        bind:value={filters.query}
        placeholder={t('browse.search')}
        aria-label={t('browse.search')}
      />
    </div>
    <Select
      aria-label={t('browse.sort')}
      value={sort}
      options={SORTS.map((id) => ({ value: id, label: t(`browse.sort.${id}`) }))}
      onchange={(value) => (filters.sort = value as Sort)}
    />
  </div>

  <div class="flex flex-wrap items-center gap-x-4 gap-y-2">
    <Toggle bind:checked={filters.compatibleOnly} label={t('browse.onlyCompatible')} />
    {#if !filters.compatibleOnly}
      <Select
        aria-label={t('browse.mcVersion')}
        bind:value={filters.mcVersion}
        options={[
          { value: '', label: t('browse.anyVersion') },
          ...releases.map((id) => ({ value: id, label: id })),
        ]}
      />
      {#if kind === 'mod'}
        <Select
          aria-label={t('browse.loader')}
          bind:value={filters.loader}
          options={[
            { value: '', label: t('browse.anyLoader') },
            ...LOADERS.map((id) => ({ value: id, label: id[0].toUpperCase() + id.slice(1) })),
          ]}
        />
      {/if}
    {/if}
  </div>

  {#if categories.length}
    <div class="flex flex-wrap gap-1.5" role="group" aria-label={t('browse.categories')}>
      {#each categories as { id, name } (id)}
        <button
          type="button"
          class="chip"
          aria-pressed={filters.categories.includes(id)}
          onclick={() => toggle(id)}
        >
          {name}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .chip {
    padding: 3px 10px;
    border: 1px solid var(--border-2);
    border-radius: 999px;
    background: var(--glass);
    color: var(--text);
    font-size: 0.8rem;
    text-transform: capitalize;
    cursor: pointer;
  }

  .chip:hover {
    border-color: color-mix(in srgb, var(--accent) 55%, var(--border-2));
  }

  .chip[aria-pressed='true'] {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
  }
</style>
