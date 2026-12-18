<!-- The server list of one instance (`app.contentFor`). -->
<script lang="ts">
  import ServerDialog from '../components/servers/ServerDialog.svelte';
  import ServerRow from '../components/servers/ServerRow.svelte';
  import Button from '../components/ui/Button.svelte';
  import ConfirmDialog from '../components/ui/ConfirmDialog.svelte';
  import EmptyState from '../components/ui/EmptyState.svelte';
  import IconButton from '../components/ui/IconButton.svelte';
  import * as api from '../lib/api';
  import { isActive, play } from '../lib/games.svelte';
  import { t } from '../lib/i18n.svelte';
  import { app, showError } from '../lib/stores.svelte';
  import type { Server } from '../lib/types';

  let dialog: ServerDialog;
  let servers = $state<Server[]>([]);
  /** Changing it rebuilds the rows, which pings every server again. */
  let round = $state(0);
  let asking = $state(false);
  let doomed = $state<Server | null>(null);

  const instance = $derived(app.instances.find((i) => i.id === app.contentFor));
  const active = $derived(isActive(app.contentFor));

  async function load() {
    try {
      servers = await api.listServers(app.contentFor);
    } catch (error) {
      servers = [];
      showError(error);
    }
  }

  async function run(action: () => Promise<void>) {
    try {
      await action();
    } catch (error) {
      showError(error);
    }
    await load();
  }

  // The game saves icons and may add servers, so reload when it starts or stops.
  $effect(() => {
    void active;
    load();
  });
</script>

<section class="flex flex-col gap-3 p-6">
  <div class="flex flex-wrap items-center gap-2">
    <IconButton icon="back" label={t('nav.instances')} onclick={() => (app.page = 'instances')} />
    <h1 class="mr-auto text-2xl">{instance?.name}: {t('nav.servers')}</h1>
    <Button icon="refresh" onclick={() => (round++, load())}>{t('servers.refresh')}</Button>
    <Button icon="plus" disabled={active} onclick={() => dialog.show()}>{t('servers.add')}</Button>
  </div>

  {#if active}
    <p class="text-sm text-(--muted)" role="status">{t('servers.running')}</p>
  {/if}

  <ul class="flex flex-col gap-2">
    {#each servers as server, at (`${round}:${server.index}:${server.address}`)}
      <li>
        <ServerRow
          {server}
          first={at === 0}
          last={at === servers.length - 1}
          running={active}
          onjoin={() => play(app.contentFor, server.address)}
          onmove={(up) => run(() => api.moveServer(app.contentFor, server, up))}
          onedit={() => dialog.show(server)}
          ondelete={() => ((doomed = server), (asking = true))}
        />
      </li>
    {:else}
      <li>
        <EmptyState icon="server" title={t('servers.empty')} text={t('servers.emptyHint')} />
      </li>
    {/each}
  </ul>
</section>

<ServerDialog
  bind:this={dialog}
  instanceId={app.contentFor}
  onsaved={load}
  onfailed={(message) => (showError(message), load())}
/>
<ConfirmDialog
  bind:open={asking}
  title={t('instances.delete')}
  message={t('servers.confirmDelete', { name: doomed?.name ?? '' })}
  confirmLabel={t('instances.delete')}
  danger
  onconfirm={() => run(() => api.deleteServer(app.contentFor, doomed!))}
/>
