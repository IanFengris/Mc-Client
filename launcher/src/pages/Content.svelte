<script lang="ts">
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { open } from '@tauri-apps/plugin-dialog';
  import { onMount } from 'svelte';
  import Button from '../components/ui/Button.svelte';
  import Card from '../components/ui/Card.svelte';
  import ConfirmDialog from '../components/ui/ConfirmDialog.svelte';
  import EmptyState from '../components/ui/EmptyState.svelte';
  import IconButton from '../components/ui/IconButton.svelte';
  import Spinner from '../components/ui/Spinner.svelte';
  import Tabs from '../components/ui/Tabs.svelte';
  import TextField from '../components/ui/TextField.svelte';
  import Toggle from '../components/ui/Toggle.svelte';
  import * as api from '../lib/api';
  import { hasOptimization, installOptimization, KINDS } from '../lib/content';
  import { t } from '../lib/i18n.svelte';
  import { app, showError } from '../lib/stores.svelte';
  import type { ContentItem, ContentKind, ContentUpdate } from '../lib/types';

  let kind = $state<ContentKind>('mod');
  let items = $state<ContentItem[]>([]);
  let updates = $state<ContentUpdate[]>([]);
  let busy = $state('');
  let query = $state('');

  const instance = $derived(app.instances.find((i) => i.id === app.contentFor));
  const visible = $derived.by(() => {
    const needle = query.trim().toLowerCase();
    return items.filter(
      (item) =>
        item.title.toLowerCase().includes(needle) || item.file_name.toLowerCase().includes(needle),
    );
  });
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
    query = '';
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

  function browse() {
    app.browseFor = { instanceId: instance!.id, kind };
    app.page = 'browse';
  }

  async function addFiles() {
    const files = await open({
      multiple: true,
      filters: [{ name: 'Files', extensions: [kind === 'mod' ? 'jar' : 'zip'] }],
    });
    if (files && instance) await run('add', () => api.addContentFiles(instance.id, kind, files));
  }

  let asking = $state(false);
  let doomed = $state<ContentItem | null>(null);

  function remove() {
    const file = doomed!.file_name;
    run('delete', () => api.deleteContent(instance!.id, kind, file));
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
    <IconButton icon="back" label={t('nav.instances')} onclick={() => (app.page = 'instances')} />
    <h1 class="mr-auto text-2xl">{instance?.name}</h1>
    <Tabs
      label={t('instances.content')}
      tabs={kinds.map((id) => ({ id, label: t(`kind.${id}`) }))}
      bind:selected={() => kind, (value) => (kind = value as ContentKind)}
    />
  </div>
  <div class="flex flex-wrap items-center gap-2">
    <Button icon="compass" onclick={browse}>{t('content.browse')}</Button>
    <Button icon="plus" onclick={addFiles}>{t('content.addFiles')}</Button>
    <Button icon="refresh" disabled={busy !== ''} onclick={check}>{t('content.check')}</Button>
    {#if updates.length}
      <Button variant="primary" disabled={busy !== ''} onclick={() => update(updates)}>
        {t('content.updateAll', { count: updates.length })}
      </Button>
    {/if}
    {#if kind === 'mod' && instance && hasOptimization(instance)}
      <Button disabled={busy !== ''} onclick={optimize}>{t('content.optimize')}</Button>
    {/if}
    {#if busy}<Spinner />{/if}
  </div>

  <TextField
    type="search"
    placeholder={t('content.search')}
    aria-label={t('content.search')}
    bind:value={query}
  />

  <ul class="flex flex-col gap-2">
    {#each visible as item (item.file_name)}
      {@const next = updates.find((u) => u.file_name === item.file_name)}
      <li>
        <Card row>
          <Toggle
            hideLabel
            label={t('content.enabled', { name: item.title })}
            checked={item.enabled}
            onchange={(enabled) =>
              run('toggle', () =>
                api.setContentEnabled(instance!.id, kind, item.file_name, enabled),
              )}
          />
          {#if item.icon_url}<img class="size-10 rounded-lg" src={item.icon_url} alt="" />{/if}
          <div class="min-w-0 flex-1 {item.enabled ? '' : 'opacity-50'}">
            <p class="truncate font-bold">{item.title}</p>
            <p class="truncate text-xs text-(--muted)">{item.version ?? ''} {item.file_name}</p>
          </div>
          {#if next}
            <Button icon="download" disabled={busy !== ''} onclick={() => update([next])}>
              {t('content.update')}
            </Button>
          {/if}
          <IconButton
            icon="trash"
            label="{t('instances.delete')}: {item.title}"
            onclick={() => ((doomed = item), (asking = true))}
          />
        </Card>
      </li>
    {:else}
      <li>
        <EmptyState icon="boxes" title={items.length ? t('content.noMatch') : t('content.empty')} />
      </li>
    {/each}
  </ul>
</section>

<ConfirmDialog
  bind:open={asking}
  title={t('instances.delete')}
  message={t('content.confirmDelete', { name: doomed?.title ?? '' })}
  confirmLabel={t('instances.delete')}
  danger
  onconfirm={remove}
/>
