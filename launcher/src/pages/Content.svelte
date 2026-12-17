<script lang="ts">
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { confirm, open } from '@tauri-apps/plugin-dialog';
  import { onMount } from 'svelte';
  import * as api from '../lib/api';
  import { hasOptimization, installOptimization, KINDS } from '../lib/content';
  import { t } from '../lib/i18n.svelte';
  import { app, showError } from '../lib/stores.svelte';
  import type { ContentItem, ContentKind, ContentUpdate } from '../lib/types';

  let kind = $state<ContentKind>('mod');
  let items = $state<ContentItem[]>([]);
  let updates = $state<ContentUpdate[]>([]);
  let busy = $state('');

  const instance = $derived(app.instances.find((i) => i.id === app.contentFor));
  // Data packs live inside worlds and are installed from the Browse page only.
  const kinds = KINDS.filter((value) => value !== 'datapack');

  async function load() {
    if (!instance) return;
    try {
      items = await api.listContent(instance.id, kind);
    } catch (error) {
      showError(error);
    }
  }

  async function run(label: string, action: () => Promise<unknown>) {
    busy = label;
    try {
      await action();
    } catch (error) {
      showError(error);
    }
    await load();
    busy = '';
  }

  $effect(() => {
    void [kind, app.contentFor];
    updates = [];
    load();
  });

  onMount(() => {
    const unlisten = getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === 'drop' && instance) {
        const files = event.payload.paths;
        run('add', () => api.addContentFiles(instance.id, kind, files));
      }
    });
    return () => void unlisten.then((stop) => stop());
  });

  async function addFiles() {
    const files = await open({
      multiple: true,
      filters: [{ name: 'Files', extensions: [kind === 'mod' ? 'jar' : 'zip'] }],
    });
    if (files && instance) await run('add', () => api.addContentFiles(instance.id, kind, files));
  }

  async function remove(item: ContentItem) {
    const sure = await confirm(t('content.confirmDelete', { name: item.title }), {
      kind: 'warning',
    });
    if (sure && instance)
      await run('delete', () => api.deleteContent(instance.id, kind, item.file_name));
  }

  const check = () =>
    run('check', async () => {
      updates = await api.contentUpdates(instance!.id, kind);
      if (updates.length === 0) showError(t('content.upToDate'));
    });

  async function update(list: ContentUpdate[]) {
    await run('update', async () => {
      for (const next of list) {
        await api.updateContent(instance!.id, kind, next);
        updates = updates.filter((u) => u.file_name !== next.file_name);
      }
    });
  }

  const optimize = () =>
    run('optimize', async () => {
      const skipped = await installOptimization(instance!);
      if (skipped.length) showError(t('content.skipped', { names: skipped.join(', ') }));
    });
</script>

<section class="flex flex-col gap-3 p-6">
  <div class="flex flex-wrap items-center gap-2">
    <button class="button" onclick={() => (app.page = 'instances')} aria-label={t('nav.instances')}>
      ←
    </button>
    <h1 class="mr-auto text-2xl font-bold">{instance?.name}</h1>
    {#each kinds as value (value)}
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
    <button class="button" onclick={() => (app.page = 'browse')}>{t('content.browse')}</button>
    <button class="button" onclick={addFiles}>{t('content.addFiles')}</button>
    <button class="button" disabled={busy !== ''} onclick={check}>{t('content.check')}</button>
    {#if updates.length}
      <button class="button" disabled={busy !== ''} onclick={() => update(updates)}>
        {t('content.updateAll', { count: updates.length })}
      </button>
    {/if}
    {#if kind === 'mod' && instance && hasOptimization(instance)}
      <button class="button" disabled={busy !== ''} onclick={optimize}>
        {t('content.optimize')}
      </button>
    {/if}
    {#if busy}<span role="status">{t('instances.loading')}</span>{/if}
  </div>

  <ul class="flex flex-col gap-2">
    {#each items as item (item.file_name)}
      {@const next = updates.find((u) => u.file_name === item.file_name)}
      <li class="card flex items-center gap-3 p-3!">
        <input
          type="checkbox"
          checked={item.enabled}
          aria-label={t('content.enabled', { name: item.title })}
          onchange={(e) => {
            const enabled = e.currentTarget.checked;
            run('toggle', () => api.setContentEnabled(instance!.id, kind, item.file_name, enabled));
          }}
        />
        {#if item.icon_url}<img class="size-10 rounded" src={item.icon_url} alt="" />{/if}
        <div class="min-w-0 flex-1 {item.enabled ? '' : 'opacity-50'}">
          <p class="truncate font-bold">{item.title}</p>
          <p class="truncate text-xs text-(--muted)">{item.version ?? ''} {item.file_name}</p>
        </div>
        {#if next}
          <button class="button" disabled={busy !== ''} onclick={() => update([next])}>
            {t('content.update')}
          </button>
        {/if}
        <button class="button" onclick={() => remove(item)}>{t('instances.delete')}</button>
      </li>
    {:else}
      <p class="text-(--muted)">{t('content.empty')}</p>
    {/each}
  </ul>
</section>
