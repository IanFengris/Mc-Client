<script module lang="ts">
  // Kept outside the page so that leaving Browse during an install loses neither the busy state nor
  // the Iris question; it is asked when the page shows again.
  let installing = $state<string[]>([]);
  const iris = $state({ ask: false, instanceId: '', shaderId: '' });
</script>

<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Button from '../components/ui/Button.svelte';
  import Card from '../components/ui/Card.svelte';
  import ConfirmDialog from '../components/ui/ConfirmDialog.svelte';
  import EmptyState from '../components/ui/EmptyState.svelte';
  import Select from '../components/ui/Select.svelte';
  import Spinner from '../components/ui/Spinner.svelte';
  import Tabs from '../components/ui/Tabs.svelte';
  import TextField from '../components/ui/TextField.svelte';
  import * as api from '../lib/api';
  import { KINDS } from '../lib/content';
  import { t } from '../lib/i18n.svelte';
  import { app, showError } from '../lib/stores.svelte';
  import {
    describe,
    type Category,
    type ContentKind,
    type ContentSource,
    type SearchHit,
  } from '../lib/types';

  const SEARCH_DELAY_MS = 300;
  const PAGE_SIZE = 20;

  let source = $state<ContentSource>('modrinth');
  let kind = $state<ContentKind>('mod');
  let query = $state('');
  let category = $state('');
  let categories = $state<Category[]>([]);
  let hits = $state<SearchHit[]>([]);
  let world = $state('');
  let worlds = $state<string[]>([]);
  let installed = $state<string[]>([]);
  let loading = $state(false);
  let more = $state(false);
  let curseforge = $state(false);
  let chosen = $state(app.settings?.selected_instance ?? '');
  // Only results of the newest search are shown.
  let latest = 0;

  api.curseforgeAvailable().then((available) => (curseforge = available));

  const instances = $derived(app.instances.filter((instance) => instance.kind === 'java'));
  const instance = $derived(instances.find((i) => i.id === chosen) ?? instances[0]);
  const noMods = $derived(kind === 'mod' && instance?.loader.type === 'vanilla');

  async function search(offset = 0) {
    if (!instance || noMods) return void (hits = []);
    const request = ++latest;
    loading = true;
    try {
      const found = await api.searchContent(
        instance.id,
        source,
        kind,
        query,
        category || null,
        offset,
      );
      if (request !== latest) return;
      hits = offset ? [...hits, ...found] : found;
      more = found.length === PAGE_SIZE;
    } catch (error) {
      if (request === latest) showError(error);
    }
    if (request === latest) loading = false;
  }

  // Categories differ per source and kind.
  $effect(() => {
    category = '';
    api
      .contentCategories(source, kind)
      .then((list) => (categories = list))
      .catch(showError);
  });

  $effect(() => {
    // Named so the effect runs again when one of them changes.
    void [instance?.id, source, kind, query, category];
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
      await api.installContent(
        target.id,
        source,
        kind,
        hit.project_id,
        kind === 'datapack' ? world : null,
      );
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
      await api.installContent(instanceId, 'modrinth', 'mod', 'iris', null);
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
      <Select
        aria-label={t('browse.source')}
        bind:value={() => source, (value) => (source = value as ContentSource)}
        options={[
          { value: 'modrinth', label: 'Modrinth' },
          {
            value: 'curseforge',
            label: `CurseForge${curseforge ? '' : ` (${t('browse.noKey')})`}`,
            disabled: !curseforge,
          },
        ]}
      />
      <Tabs
        label={t('nav.browse')}
        tabs={KINDS.map((id) => ({ id, label: t(`kind.${id}`) }))}
        bind:selected={() => kind, (value) => (kind = value as ContentKind)}
      />
    </div>
    <div class="flex flex-wrap gap-2">
      <div class="min-w-48 flex-1">
        <TextField
          type="search"
          bind:value={query}
          placeholder={t('browse.search')}
          aria-label={t('browse.search')}
        />
      </div>
      <Select
        aria-label={t('browse.category')}
        bind:value={category}
        options={[
          { value: '', label: t('browse.allCategories') },
          ...categories.map(({ id, name }) => ({ value: id, label: name })),
        ]}
      />
      {#if kind === 'datapack'}
        <Select
          aria-label={t('browse.world')}
          bind:value={world}
          options={worlds.map((name) => ({ value: name, label: name }))}
        />
      {/if}
    </div>

    {#if noMods}
      <p class="text-(--muted)">{t('browse.vanillaNoMods')}</p>
    {:else if kind === 'datapack' && worlds.length === 0}
      <p class="text-(--muted)">{t('browse.noWorld')}</p>
    {/if}

    <ul class="flex flex-col gap-2">
      {#each hits as hit (hit.project_id)}
        {@const done = installed.includes(hit.project_id)}
        <li>
          <Card row lift>
            {#if hit.icon_url}
              <img class="size-14 rounded-xl" src={hit.icon_url} alt="" loading="lazy" />
            {:else}
              <div class="size-14 rounded-xl bg-(--glass)"></div>
            {/if}
            <div class="min-w-0 flex-1">
              <h2 class="truncate normal-case! tracking-normal! text-base!">{hit.title}</h2>
              <p class="truncate text-sm text-(--muted)">{hit.description}</p>
              <p class="text-xs text-(--muted)">
                {hit.author} · {t('browse.downloads', { count: hit.downloads.toLocaleString() })}
              </p>
            </div>
            <Button
              variant="ghost"
              icon="external"
              onclick={() => openUrl(hit.page_url).catch(showError)}
            >
              {t('browse.page')}
            </Button>
            <Button
              icon={done && !installing.includes(hit.project_id) ? 'check' : 'download'}
              onclick={() => install(hit)}
              disabled={done ||
                installing.includes(hit.project_id) ||
                (kind === 'datapack' && !world)}
            >
              {t(
                installing.includes(hit.project_id)
                  ? 'browse.installing'
                  : done
                    ? 'browse.installed'
                    : 'browse.install',
              )}
            </Button>
          </Card>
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
