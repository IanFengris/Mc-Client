<script module lang="ts">
  // Kept outside the page so that leaving Browse during an install loses neither the busy state nor
  // the Iris question; it is asked when the page shows again.
  let installing = $state<string[]>([]);
  const iris = $state({ ask: false, instanceId: '', shaderId: '' });
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import Button from '../components/ui/Button.svelte';
  import Filters, {
    defaultFilters,
    effectiveSort,
    type Chosen,
  } from '../components/browse/Filters.svelte';
  import ResultCard from '../components/browse/ResultCard.svelte';
  import ConfirmDialog from '../components/ui/ConfirmDialog.svelte';
  import EmptyState from '../components/ui/EmptyState.svelte';
  import Select from '../components/ui/Select.svelte';
  import Spinner from '../components/ui/Spinner.svelte';
  import Tabs from '../components/ui/Tabs.svelte';
  import * as api from '../lib/api';
  import { KINDS } from '../lib/content';
  import { t } from '../lib/i18n.svelte';
  import { app, showError } from '../lib/stores.svelte';
  import { describe, type Category, type ContentKind, type SearchHit } from '../lib/types';

  const SEARCH_DELAY_MS = 300;
  const PAGE_SIZE = 20;

  // Handoff from the content page: start on its instance and kind tab.
  const handoff = app.browseFor;
  app.browseFor = null;

  let kind = $state<ContentKind>(handoff?.kind ?? 'mod');
  let filters = $state<Chosen>(defaultFilters());
  let categories = $state<Category[]>([]);
  let hits = $state<SearchHit[]>([]);
  let world = $state('');
  let worlds = $state<string[]>([]);
  let installed = $state<string[]>([]);
  let loading = $state(false);
  let more = $state(false);
  let chosen = $state(handoff?.instanceId ?? app.settings?.selected_instance ?? '');
  // Only results of the newest search are shown.
  let latest = 0;

  const instances = $derived(app.instances.filter((instance) => instance.kind === 'java'));
  const instance = $derived(instances.find((i) => i.id === chosen) ?? instances[0]);
  const noMods = $derived(kind === 'mod' && instance?.loader.type === 'vanilla');

  async function search(offset = 0) {
    if (!instance || noMods) {
      latest++;
      hits = [];
      more = false;
      loading = false;
      return;
    }
    const request = ++latest;
    loading = true;
    try {
      const found = await api.searchContent(instance.id, kind, {
        query: filters.query,
        categories: [...filters.categories],
        sort: effectiveSort(filters),
        compatible_only: filters.compatibleOnly,
        mc_version: filters.mcVersion || null,
        loader: kind === 'mod' ? filters.loader || null : null,
        offset,
      });
      if (request !== latest) return;
      hits = offset ? [...hits, ...found] : found;
      more = found.length === PAGE_SIZE;
    } catch (error) {
      if (request === latest) {
        more = false;
        showError(error);
      }
    }
    if (request === latest) loading = false;
  }

  // Categories differ per kind.
  $effect(() => {
    categories = [];
    // Everything but the search text starts over; reading `query` must not re-run this effect.
    filters = { ...defaultFilters(), query: untrack(() => filters.query) };
    api
      .contentCategories(kind)
      .then((list) => (categories = list))
      .catch(showError);
  });

  $effect(() => {
    // Named so the effect runs again when one of them changes.
    void [instance?.id, kind, JSON.stringify(filters)];
    // A pending "load more" must not add to the old list.
    latest++;
    hits = [];
    const timer = setTimeout(() => search(), SEARCH_DELAY_MS);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    const id = instance?.id;
    installed = [];
    worlds = [];
    if (id && kind === 'datapack') {
      api.instanceWorlds(id).then((list) => {
        worlds = list;
        world = list[0] ?? '';
      });
    }
  });

  async function install(hit: SearchHit) {
    if (!instance) return;
    const target = instance;
    installing.push(hit.project_id);
    try {
      await api.installContent(target.id, kind, hit.project_id, kind === 'datapack' ? world : null);
      installed.push(hit.project_id);
      const fabricLike = target.loader.type === 'fabric' || target.loader.type === 'quilt';
      if (kind === 'shader' && fabricLike) {
        Object.assign(iris, { ask: true, instanceId: target.id, shaderId: hit.project_id });
      }
    } catch (error) {
      showError(error);
    }
    installing = installing.filter((id) => id !== hit.project_id);
  }

  async function installIris() {
    const { instanceId, shaderId } = iris;
    installing.push(shaderId);
    try {
      await api.installContent(instanceId, 'mod', 'iris', null);
    } catch (error) {
      showError(error);
    }
    installing = installing.filter((id) => id !== shaderId);
  }
</script>

<section class="flex flex-col gap-3 p-6">
  <h1 class="text-2xl">{t('nav.browse')}</h1>
  {#if !instance}
    <EmptyState icon="compass" title={t('browse.needInstance')}>
      <Button onclick={() => (app.page = 'instances')}>{t('nav.instances')}</Button>
    </EmptyState>
  {:else}
    <div class="flex flex-wrap items-center gap-2">
      <Select
        aria-label={t('nav.instances')}
        value={instance.id}
        options={instances.map((i) => ({ value: i.id, label: `${i.name} · ${describe(i)}` }))}
        onchange={(id) => (chosen = id)}
      />
      <Tabs
        label={t('nav.browse')}
        tabs={KINDS.map((id) => ({ id, label: t(`kind.${id}`) }))}
        bind:selected={() => kind, (value) => (kind = value as ContentKind)}
      />
    </div>
    <Filters bind:filters {kind} {categories} />
    {#if kind === 'datapack'}
      <div class="flex flex-wrap gap-2">
        <Select
          aria-label={t('browse.world')}
          bind:value={world}
          options={worlds.map((name) => ({ value: name, label: name }))}
        />
      </div>
    {/if}

    {#if noMods}
      <p class="text-(--muted)">{t('browse.vanillaNoMods')}</p>
    {:else if kind === 'datapack' && worlds.length === 0}
      <p class="text-(--muted)">{t('browse.noWorld')}</p>
    {/if}

    <ul class="flex flex-col gap-2">
      {#each hits as hit (hit.project_id)}
        {@const done = installed.includes(hit.project_id)}
        <li>
          <ResultCard
            {hit}
            instanceName={instance.name}
            installing={installing.includes(hit.project_id)}
            {done}
            blocked={kind === 'datapack' && !world}
            oninstall={() => install(hit)}
          />
        </li>
      {/each}
    </ul>
    {#if loading}
      <span class="self-center"><Spinner /></span>
    {:else if more}
      <Button class="self-center" onclick={() => search(hits.length)}>{t('browse.more')}</Button>
    {/if}
  {/if}
</section>

<ConfirmDialog
  bind:open={iris.ask}
  title="Iris"
  message={t('browse.needsIris')}
  confirmLabel={t('browse.install')}
  onconfirm={installIris}
/>
