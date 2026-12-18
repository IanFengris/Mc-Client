<!-- One server of an instance's list. Asks the server for its status when it appears. -->
<script lang="ts">
  import * as api from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import type { Server, ServerStatus } from '../../lib/types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';

  let {
    server,
    first,
    last,
    running,
    onjoin,
    onmove,
    onedit,
    ondelete,
  }: {
    server: Server;
    first: boolean;
    last: boolean;
    /** The game overwrites the file while it runs, so nothing may be changed then. */
    running: boolean;
    onjoin: () => void;
    onmove: (up: boolean) => void;
    onedit: () => void;
    ondelete: () => void;
  } = $props();

  /** `undefined` while asking, `null` without an answer. */
  let status = $state<ServerStatus | null>();

  // shortcut: every row pings at once; limit them if someone keeps hundreds of servers.
  $effect(() => {
    api.pingServer(server.address).then(
      (answer) => (status = answer),
      () => (status = null),
    );
  });

  const icon = $derived(
    status?.icon ?? (server.icon ? `data:image/png;base64,${server.icon}` : null),
  );
</script>

<Card row class="flex-wrap">
  {#if icon}
    <img class="size-12 rounded-lg" src={icon} alt={t('servers.icon', { name: server.name })} />
  {:else}
    <span class="flex size-12 items-center justify-center text-(--muted)">
      <Icon name="server" size={28} />
    </span>
  {/if}
  <div class="min-w-32 flex-1">
    <p class="truncate font-bold">{server.name}</p>
    <p class="truncate text-xs text-(--muted) select-text">{server.address}</p>
    {#if status?.motd}
      <p class="line-clamp-2 text-xs whitespace-pre-line">{status.motd}</p>
    {/if}
  </div>
  <p class="text-right text-xs text-(--muted)" role="status">
    {#if status}
      {t('servers.players', { online: status.online, max: status.max })}<br />
      {t('servers.latency', { ms: status.latency_ms })}
    {:else}
      {t(status === null ? 'servers.offline' : 'servers.pinging')}
    {/if}
  </p>
  <Button variant="primary" icon="play" disabled={running} onclick={onjoin}>
    {t('servers.join')}
  </Button>
  <span class="flex">
    <IconButton
      icon="chevronUp"
      label={t('servers.up', { name: server.name })}
      disabled={running || first}
      onclick={() => onmove(true)}
    />
    <IconButton
      icon="chevron"
      label={t('servers.down', { name: server.name })}
      disabled={running || last}
      onclick={() => onmove(false)}
    />
    <IconButton
      icon="pencil"
      label={t('servers.editName', { name: server.name })}
      disabled={running}
      onclick={onedit}
    />
    <IconButton
      icon="trash"
      label={t('servers.deleteName', { name: server.name })}
      disabled={running}
      onclick={ondelete}
    />
  </span>
</Card>
