<script lang="ts">
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { loadInstances } from '../lib/stores.svelte';
  import type { AppError, GameVersion, Instance, InstanceSetup, LoaderVersion } from '../lib/types';
  import LoaderPicker from './LoaderPicker.svelte';
  import VersionPicker from './VersionPicker.svelte';

  let element: HTMLDialogElement;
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
    element.showModal();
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
      element.close();
    } catch (failure) {
      error = (failure as AppError).message;
    }
  }
</script>

<dialog
  bind:this={element}
  class="card m-auto w-[30rem] text-(--text) backdrop:bg-black/60"
  aria-label={t(editing ? 'instances.edit' : 'instances.new')}
>
  <form class="flex flex-col gap-3" onsubmit={save}>
    <h2 class="text-lg font-bold">{t(editing ? 'instances.edit' : 'instances.new')}</h2>
    <label class="flex flex-col gap-1">
      {t('instances.name')}
      <input class="field" bind:value={setup.name} maxlength="64" required />
    </label>

    {#if !editing}
      <fieldset class="flex gap-4">
        <legend>{t('instances.kind')}</legend>
        <label><input type="radio" bind:group={setup.kind} value="java" /> Java</label>
        <label><input type="radio" bind:group={setup.kind} value="rust" /> Rust</label>
      </fieldset>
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

    {#if error}<p class="text-red-500" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2">
      <button class="button" type="button" onclick={() => element.close()}>
        {t('dialog.cancel')}
      </button>
      <button class="button" type="submit">{t(editing ? 'dialog.save' : 'dialog.create')}</button>
    </div>
  </form>
</dialog>
