<script lang="ts">
  import { confirm } from '@tauri-apps/plugin-dialog';
  import InstanceDialog from '../components/InstanceDialog.svelte';
  import OptionsDialog from '../components/OptionsDialog.svelte';
  import PlayButton from '../components/PlayButton.svelte';
  import * as api from '../lib/api';
  import { isActive, openLogs } from '../lib/games.svelte';
  import { t } from '../lib/i18n.svelte';
  import { openScreenshots } from '../lib/screenshots.svelte';
  import { app, loadInstances, showError } from '../lib/stores.svelte';
  import { describe, type Instance } from '../lib/types';

  let dialog: InstanceDialog;
  let options: OptionsDialog;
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

  async function remove(instance: Instance) {
    const sure = await confirm(t('instances.confirmDelete', { name: instance.name }), {
      kind: 'warning',
    });
    if (sure) await run(instance, () => api.deleteInstance(instance.id));
  }
</script>

<section class="p-6">
  <div class="mb-4 flex items-center justify-between">
    <h1 class="text-2xl font-bold">{t('nav.instances')}</h1>
    <button class="button" onclick={() => dialog.show()}>{t('instances.new')}</button>
  </div>

  {#if app.instances.length === 0}
    <p class="text-(--muted)">{t('home.noInstance')}</p>
  {/if}

  <ul class="grid grid-cols-[repeat(auto-fill,minmax(17rem,1fr))] gap-4">
    {#each app.instances as instance (instance.id)}
      <li class="card flex flex-col gap-3" aria-busy={busy === instance.id}>
        <div>
          <h2 class="truncate font-bold">{instance.name}</h2>
          <p class="text-sm text-(--muted)">{describe(instance)}</p>
        </div>
        <PlayButton {instance} />
        <div class="flex flex-wrap gap-2 text-sm">
          <button class="button" onclick={() => openLogs(instance.id)}>
            {t('instances.logs')}
          </button>
          {#if instance.kind === 'java'}
            <button
              class="button"
              onclick={() => ((app.contentFor = instance.id), (app.page = 'content'))}
            >
              {t('instances.content')}
            </button>
            <button class="button" onclick={() => options.show(instance)}>
              {t('options.short')}
            </button>
            <button class="button" onclick={() => openScreenshots(instance.id)}>
              {t('nav.screenshots')}
            </button>
          {/if}
          <button class="button" onclick={() => dialog.show(instance)}>
            {t('instances.editShort')}
          </button>
          <button
            class="button"
            onclick={() => run(instance, () => api.openInstanceFolder(instance.id))}
          >
            {t('instances.folder')}
          </button>
          <button class="button" disabled={busy !== ''} onclick={() => duplicate(instance)}>
            {t('instances.clone')}
          </button>
          <button
            class="button"
            disabled={busy !== '' || isActive(instance.id)}
            onclick={() => remove(instance)}
          >
            {t('instances.delete')}
          </button>
        </div>
      </li>
    {/each}
  </ul>
</section>

<InstanceDialog bind:this={dialog} />
<OptionsDialog bind:this={options} />
