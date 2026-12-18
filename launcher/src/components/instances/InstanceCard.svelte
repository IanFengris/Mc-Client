<!-- One instance on the Instances page. Right click or "more" opens all actions. -->
<script lang="ts">
  import { isActive, openLogs, play, stop } from '../../lib/games.svelte';
  import { lastPlayed, playtime } from '../../lib/format';
  import { t } from '../../lib/i18n.svelte';
  import { openScreenshots } from '../../lib/screenshots.svelte';
  import { app } from '../../lib/stores.svelte';
  import { LOADERS, type Instance } from '../../lib/types';
  import HorizonInfo from '../HorizonInfo.svelte';
  import PlayButton from '../PlayButton.svelte';
  import Badge from '../ui/Badge.svelte';
  import Card from '../ui/Card.svelte';
  import ContextMenu, { type MenuItem } from '../ui/ContextMenu.svelte';
  import IconButton from '../ui/IconButton.svelte';

  let {
    instance,
    busy,
    onedit,
    onoptions,
    onfolder,
    onduplicate,
    onexport,
    ondelete,
  }: {
    instance: Instance;
    /** Id of the instance being worked on, empty when none. */
    busy: string;
    onedit: () => void;
    onoptions: () => void;
    onfolder: () => void;
    onduplicate: () => void;
    onexport: () => void;
    ondelete: () => void;
  } = $props();

  let menu: ContextMenu;

  const java = $derived(instance.kind === 'java');
  const active = $derived(isActive(instance.id));
  const loader = $derived(
    java ? LOADERS.find(([id]) => id === instance.loader.type)?.[1] : 'Horizon',
  );

  const showContent = () => ((app.contentFor = instance.id), (app.page = 'content'));

  const showServers = () => ((app.contentFor = instance.id), (app.page = 'servers'));

  const items = $derived<MenuItem[]>([
    {
      label: t(active ? 'game.stop' : 'home.play'),
      icon: active ? 'x' : 'play',
      onclick: () => (active ? stop(instance.id) : play(instance.id)),
    },
    ...(java
      ? ([
          { label: t('instances.content'), icon: 'boxes', onclick: showContent },
          { label: t('nav.servers'), icon: 'server', onclick: showServers },
          { label: t('options.short'), icon: 'settings', onclick: onoptions },
          {
            label: t('nav.screenshots'),
            icon: 'image',
            onclick: () => openScreenshots(instance.id),
          },
        ] satisfies MenuItem[])
      : []),
    { label: t('instances.logs'), icon: 'file', onclick: () => openLogs(instance.id) },
    { label: t('instances.editShort'), icon: 'pencil', onclick: onedit },
    { label: t('instances.clone'), icon: 'copy', disabled: busy !== '', onclick: onduplicate },
    { label: t('instances.folder'), icon: 'folder', onclick: onfolder },
    { label: t('instances.export'), icon: 'upload', onclick: onexport },
    {
      label: t('instances.delete'),
      icon: 'trash',
      danger: true,
      disabled: busy !== '' || active,
      onclick: ondelete,
    },
  ]);
</script>

<Card
  lift
  class="h-full"
  aria-busy={busy === instance.id}
  oncontextmenu={(event) => menu.show(event)}
>
  <div class="flex items-start justify-between gap-2">
    <h2 class="min-w-0 truncate normal-case! tracking-normal! text-base!">{instance.name}</h2>
    <IconButton
      icon="more"
      label={t('instances.more', { name: instance.name })}
      onclick={(event) => menu.show(event)}
    />
  </div>
  <div class="flex items-center gap-2 text-sm text-(--muted)">
    <Badge>{loader}</Badge>
    <span>{instance.mc_version}</span>
  </div>
  <p class="text-xs text-(--muted)">
    {lastPlayed(instance)}<br />{playtime(instance)}
  </p>
  {#if !java}<HorizonInfo {instance} />{/if}
  <div class="mt-auto flex flex-wrap items-center justify-between gap-2">
    <PlayButton {instance} />
    <span class="flex">
      {#if java}
        <IconButton icon="boxes" label={t('instances.content')} onclick={showContent} />
        <IconButton icon="server" label={t('nav.servers')} onclick={showServers} />
        <IconButton icon="settings" label={t('options.short')} onclick={onoptions} />
        <IconButton
          icon="image"
          label={t('nav.screenshots')}
          onclick={() => openScreenshots(instance.id)}
        />
      {/if}
      <IconButton icon="file" label={t('instances.logs')} onclick={() => openLogs(instance.id)} />
      <IconButton icon="folder" label={t('instances.folder')} onclick={onfolder} />
    </span>
  </div>
  <ContextMenu bind:this={menu} {items} />
</Card>
