<script lang="ts">
  import InstanceDialog from '../components/InstanceDialog.svelte';
  import ExportDialog from '../components/instances/ExportDialog.svelte';
  import ImportButton from '../components/instances/ImportButton.svelte';
  import ImportStatus from '../components/instances/ImportStatus.svelte';
  import InstanceCard from '../components/instances/InstanceCard.svelte';
  import OptionsDialog from '../components/OptionsDialog.svelte';
  import Button from '../components/ui/Button.svelte';
  import ConfirmDialog from '../components/ui/ConfirmDialog.svelte';
  import Icon from '../components/ui/Icon.svelte';
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { app, loadInstances, showError } from '../lib/stores.svelte';
  import type { Instance } from '../lib/types';

  let dialog: InstanceDialog;
  let options: OptionsDialog;
  let exporter: ExportDialog;
  let busy = $state('');

  async function run(instance: Instance, action: () => Promise<unknown>) {
    busy = instance.id;
    try {
      await action();
      await loadInstances();
    } catch (error) {
      showError(error);
    }
    busy = '';
  }

  const duplicate = (instance: Instance) =>
    run(instance, () =>
      api.duplicateInstance(instance.id, t('instances.copyName', { name: instance.name })),
    );

  let asking = $state(false);
  let doomed = $state<Instance | null>(null);

  function remove() {
    const instance = doomed!;
    run(instance, () => api.deleteInstance(instance.id));
  }
</script>

<section class="p-6">
  <div class="mb-4 flex items-center justify-between">
    <h1 class="text-2xl">{t('nav.instances')}</h1>
    <div class="flex gap-2">
      <ImportButton />
      <Button icon="plus" onclick={() => dialog.show()}>{t('instances.new')}</Button>
    </div>
  </div>
  <ImportStatus />

  <ul class="grid grid-cols-[repeat(auto-fill,minmax(17rem,1fr))] gap-4">
    {#each app.instances as instance (instance.id)}
      <li>
        <InstanceCard
          {instance}
          {busy}
          onedit={() => dialog.show(instance)}
          onoptions={() => options.show(instance)}
          onfolder={() => run(instance, () => api.openInstanceFolder(instance.id))}
          onduplicate={() => duplicate(instance)}
          onexport={() => exporter.show(instance)}
          ondelete={() => ((doomed = instance), (asking = true))}
        />
      </li>
    {/each}
    <li>
      <button type="button" class="new-card" onclick={() => dialog.show()}>
        <Icon name="plus" size={32} />
        {t('instances.new')}
      </button>
    </li>
  </ul>
</section>

<InstanceDialog bind:this={dialog} />
<OptionsDialog bind:this={options} />
<ExportDialog bind:this={exporter} />
<ConfirmDialog
  bind:open={asking}
  title={t('instances.delete')}
  message={t('instances.confirmDelete', { name: doomed?.name ?? '' })}
  confirmLabel={t('instances.delete')}
  danger
  onconfirm={remove}
/>

<style>
  .new-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    width: 100%;
    height: 100%;
    min-height: 12rem;
    border: 2px dashed var(--border-2);
    border-radius: 18px;
    color: var(--muted);
    font-weight: 650;
    cursor: pointer;
    transition:
      color 0.2s var(--ease),
      border-color 0.2s var(--ease),
      transform 0.2s var(--ease);
  }

  .new-card:hover {
    transform: translateY(-3px);
    border-color: var(--accent);
    color: var(--text);
  }
</style>
