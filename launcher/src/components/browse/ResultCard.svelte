<!-- One search result. The page decides what installing does. -->
<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import { t } from '../../lib/i18n.svelte';
  import { showError } from '../../lib/stores.svelte';
  import type { SearchHit } from '../../lib/types';

  let {
    hit,
    instanceName,
    installing,
    done,
    blocked,
    oninstall,
  }: {
    hit: SearchHit;
    instanceName: string;
    installing: boolean;
    done: boolean;
    /** Something else stops the install, e.g. a data pack without a world. */
    blocked: boolean;
    oninstall: () => void;
  } = $props();
</script>

<Card row lift>
  {#if hit.icon_url}
    <img class="size-14 rounded-xl" src={hit.icon_url} alt="" loading="lazy" />
  {:else}
    <div class="size-14 rounded-xl bg-(--glass)"></div>
  {/if}
  <div class="min-w-0 flex-1">
    <h2 class="truncate normal-case! tracking-normal! text-base!">{hit.title}</h2>
    <p class="truncate text-sm text-(--muted)">{hit.description}</p>
    <p class="text-xs text-(--muted)">
      {hit.author} · {t('browse.downloads', { count: hit.downloads.toLocaleString() })}
      {#if !hit.compatible}
        · <span class="text-(--danger)">{t('browse.notCompatible', { name: instanceName })}</span>
      {/if}
    </p>
  </div>
  <Button variant="ghost" icon="external" onclick={() => openUrl(hit.page_url).catch(showError)}>
    {t('browse.page')}
  </Button>
  <Button
    icon={done && !installing ? 'check' : 'download'}
    onclick={oninstall}
    disabled={done || installing || blocked || !hit.compatible}
  >
    {t(installing ? 'browse.installing' : done ? 'browse.installed' : 'browse.install')}
  </Button>
</Card>
