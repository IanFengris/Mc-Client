<!-- Saves an instance as .zip or .mrpack. Call `show(instance)`. -->
<script lang="ts">
  import { save } from '@tauri-apps/plugin-dialog';
  import { SvelteSet } from 'svelte/reactivity';
  import * as api from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import type { AppError, ExportEntry, ExportFormat, Instance } from '../../lib/types';
  import Button from '../ui/Button.svelte';
  import Modal from '../ui/Modal.svelte';
  import Spinner from '../ui/Spinner.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import TextField from '../ui/TextField.svelte';
  import { toast } from '../ui/toast.svelte';
  import ExportTree from './ExportTree.svelte';

  /** Characters no file name may have. */
  const UNSAFE = /[<>:"/\\|?*]/g;

  let open = $state(false);
  let instance = $state<Instance | null>(null);
  let format = $state<ExportFormat>('zip');
  let version = $state('1.0.0');
  let entries = $state<ExportEntry[]>([]);
  let busy = $state(false);
  /** Until the folders are listed, nothing is left out, so exporting waits for it. */
  let loaded = $state(false);
  /** Counts openings, so a late answer for an earlier one is dropped. */
  let opening = 0;
  let error = $state('');
  const excluded = new SvelteSet<string>();

  const formats = $derived(
    (instance?.kind === 'rust' ? ['zip'] : ['zip', 'mrpack']).map((id) => ({
      id,
      label: `.${id}`,
    })),
  );

  function exclude(list: ExportEntry[]) {
    for (const entry of list) {
      if (!entry.selected) excluded.add(entry.path);
      exclude(entry.children);
    }
  }

  export async function show(target: Instance) {
    instance = target;
    format = 'zip';
    entries = [];
    error = '';
    excluded.clear();
    loaded = false;
    open = true;
    const current = ++opening;
    try {
      const found = await api.exportEntries(target.id);
      if (current !== opening) return;
      entries = found;
      exclude(entries);
      loaded = true;
    } catch (failure) {
      if (current === opening) error = (failure as AppError).message;
    }
  }

  async function run() {
    const { id, name } = instance!;
    const target = await save({
      defaultPath: `${name.replace(UNSAFE, '_')}.${format}`,
      filters: [{ name: `.${format}`, extensions: [format] }],
    });
    if (!target) return;
    busy = true;
    error = '';
    try {
      await api.exportInstance(id, target, format, [...excluded], version);
      toast(t('export.done', { name }), 'success');
      open = false;
    } catch (failure) {
      error = (failure as AppError).message;
    }
    busy = false;
  }
</script>

<Modal bind:open title={t('export.title', { name: instance?.name ?? '' })}>
  <div class="flex flex-col gap-3">
    <div class="flex items-center justify-between">
      <span>{t('export.format')}</span>
      <Tabs
        tabs={formats}
        label={t('export.format')}
        bind:selected={() => format, (next) => (format = next as ExportFormat)}
      />
    </div>
    {#if format === 'mrpack'}
      <TextField label={t('export.version')} bind:value={version} maxlength={32} />
    {/if}
    <fieldset>
      <legend class="text-sm text-(--muted)">{t('export.include')}</legend>
      <div class="max-h-64 overflow-auto">
        <ExportTree {entries} {excluded} />
      </div>
    </fieldset>
    <p class="text-xs text-(--muted)">{t('export.privacy')}</p>
    {#if busy || (!loaded && !error)}<Spinner />{/if}
    {#if error}<p class="text-(--danger)" role="alert">{error}</p>{/if}
  </div>
  {#snippet actions()}
    <Button onclick={() => (open = false)}>{t('dialog.abort')}</Button>
    <Button
      variant="primary"
      disabled={busy || !loaded || (format === 'mrpack' && !version)}
      onclick={run}
    >
      {t('export.button')}
    </Button>
  {/snippet}
</Modal>
