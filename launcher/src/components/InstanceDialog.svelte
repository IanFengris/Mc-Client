<script lang="ts">
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { loadInstances } from '../lib/stores.svelte';
  import type { AppError, GameVersion, Instance, InstanceSetup, LoaderVersion } from '../lib/types';
  import LoaderPicker from './LoaderPicker.svelte';
  import Button from './ui/Button.svelte';
  import Modal from './ui/Modal.svelte';
  import Tabs from './ui/Tabs.svelte';
  import TextField from './ui/TextField.svelte';
  import VersionPicker from './VersionPicker.svelte';

  const FORM_ID = 'instance-form';
  const KINDS = [
    { id: 'java', label: 'Java' },
    { id: 'rust', label: 'Rust' },
  ];

  let open = $state(false);
  let editing = $state<Instance | null>(null);
  let setup = $state<InstanceSetup>(emptySetup());
  let versions = $state<GameVersion[]>([]);
  let loaderVersions = $state<LoaderVersion[]>([]);
  let error = $state('');

  function emptySetup(): InstanceSetup {
    return { name: '', kind: 'java', mc_version: '', loader: { type: 'vanilla', version: null } };
  }

  /** Opens the dialog, either for a new instance or to edit one. */
  export async function show(instance: Instance | null = null) {
    editing = instance;
    setup = instance ? structuredClone($state.snapshot(instance)) : emptySetup();
    error = '';
    open = true;
    try {
      versions = await api.gameVersions();
      setup.mc_version ||= versions.find((version) => version.type === 'release')?.id ?? '';
    } catch (failure) {
      error = (failure as AppError).message;
    }
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    try {
      const wanted = $state.snapshot(setup);
      if (editing) await api.updateInstance(editing.id, wanted);
      else await api.createInstance(wanted);
      await loadInstances();
      open = false;
    } catch (failure) {
      error = (failure as AppError).message;
    }
  }
</script>

<Modal bind:open title={t(editing ? 'instances.edit' : 'instances.new')}>
  <form id={FORM_ID} class="flex flex-col gap-3" onsubmit={save}>
    <TextField label={t('instances.name')} bind:value={setup.name} maxlength={64} required />

    {#if !editing}
      <div class="flex items-center justify-between">
        <span>{t('instances.kind')}</span>
        <Tabs
          tabs={KINDS}
          label={t('instances.kind')}
          bind:selected={() => setup.kind, (kind) => (setup.kind = kind as InstanceSetup['kind'])}
        />
      </div>
    {/if}

    {#if setup.kind === 'rust'}
      <p class="rounded-lg border border-amber-500 p-3 text-sm" role="note">
        {t('instances.rustWarning')}
      </p>
    {:else}
      {#if editing}<p class="text-sm text-(--muted)">{t('instances.changeWarning')}</p>{/if}
      <VersionPicker {versions} bind:selected={setup.mc_version} />
      <LoaderPicker
        mcVersion={setup.mc_version}
        bind:loader={setup.loader}
        bind:versions={loaderVersions}
        onError={(message) => (error = message)}
      />
    {/if}

    {#if error}<p class="text-(--danger)" role="alert">{error}</p>{/if}
  </form>
  {#snippet actions()}
    <Button onclick={() => (open = false)}>{t('dialog.abort')}</Button>
    <Button variant="primary" type="submit" form={FORM_ID}>
      {t(editing ? 'dialog.save' : 'dialog.create')}
    </Button>
  {/snippet}
</Modal>
