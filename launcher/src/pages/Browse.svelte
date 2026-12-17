<script lang="ts">
  import { confirm } from '@tauri-apps/plugin-dialog';
  import { openUrl } from '@tauri-apps/plugin-opener';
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
  let installing = $state<string[]>([]);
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
      if (kind === 'shader' && fabricLike && (await confirm(t('browse.needsIris')))) {
        await api.installContent(target.id, 'modrinth', 'mod', 'iris', null);
      }
    } catch (error) {
      showError(error);
    }
    installing = installing.filter((id) => id !== hit.project_id);
  }
</script>

<section class="flex flex-col gap-3 p-6">
  <h1 class="text-2xl font-bold">{t('nav.browse')}</h1>
  {#if !instance}
    <p class="text-(--muted)">{t('browse.needInstance')}</p>
  {:else}
    <div class="flex flex-wrap items-center gap-2">
      <select
        class="field"
        value={instance.id}
        onchange={(e) => (chosen = e.currentTarget.value)}
        aria-label={t('nav.instances')}
      >
        {#each instances as option (option.id)}
          <option value={option.id}>{option.name} · {describe(option)}</option>
        {/each}
      </select>
      <select class="field" bind:value={source} aria-label={t('browse.source')}>
        <option value="modrinth">Modrinth</option>
        <option value="curseforge" disabled={!curseforge}>
          CurseForge{curseforge ? '' : ` (${t('browse.noKey')})`}
        </option>
      </select>
      {#each KINDS as value (value)}
        <button
          class="button {kind === value ? 'border-(--accent)! font-bold' : ''}"
          aria-pressed={kind === value}
          onclick={() => (kind = value)}
        >
          {t(`kind.${value}`)}
        </button>
      {/each}
    </div>
    <div class="flex flex-wrap gap-2">
      <input
        class="field flex-1"
        type="search"
        bind:value={query}
        placeholder={t('browse.search')}
        aria-label={t('browse.search')}
      />
      <select class="field" bind:value={category} aria-label={t('browse.category')}>
        <option value="">{t('browse.allCategories')}</option>
        {#each categories as option (option.id)}
          <option value={option.id}>{option.name}</option>
        {/each}
      </select>
      {#if kind === 'datapack'}
        <select class="field" bind:value={world} aria-label={t('browse.world')}>
          {#each worlds as name (name)}<option>{name}</option>{/each}
        </select>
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
        <li class="card flex items-center gap-3 p-3!">
          {#if hit.icon_url}
            <img class="size-14 rounded-lg" src={hit.icon_url} alt="" loading="lazy" />
          {:else}
            <div class="size-14 rounded-lg bg-(--bg)"></div>
          {/if}
          <div class="min-w-0 flex-1">
            <h2 class="truncate font-bold">{hit.title}</h2>
            <p class="truncate text-sm text-(--muted)">{hit.description}</p>
            <p class="text-xs text-(--muted)">
              {hit.author} · {t('browse.downloads', { count: hit.downloads.toLocaleString() })}
            </p>
          </div>
          <button class="button" onclick={() => openUrl(hit.page_url).catch(showError)}>
            {t('browse.page')}
          </button>
          <button
            class="button"
            onclick={() => install(hit)}
            disabled={done ||
              installing.includes(hit.project_id) ||
              (kind === 'datapack' && !world)}
          >
            {t(
              done
                ? 'browse.installed'
                : installing.includes(hit.project_id)
                  ? 'browse.installing'
                  : 'browse.install',
            )}
          </button>
        </li>
      {/each}
    </ul>
    {#if loading}
      <p role="status">{t('instances.loading')}</p>
    {:else if more}
      <button class="button self-center" onclick={() => search(hits.length)}>
        {t('browse.more')}
      </button>
    {/if}
  {/if}
</section>
