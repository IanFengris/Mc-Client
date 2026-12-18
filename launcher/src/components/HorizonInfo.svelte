<!-- What every Rust instance shows: the warning, the Horizon version and "Update Horizon". -->
<script lang="ts">
  import * as api from '../lib/api';
  import { games, isActive } from '../lib/games.svelte';
  import { t } from '../lib/i18n.svelte';
  import { app, showError } from '../lib/stores.svelte';
  import type { HorizonStatus, Instance } from '../lib/types';
  import Button from './ui/Button.svelte';

  let { instance }: { instance: Instance } = $props();

  let status = $state<HorizonStatus | null>(null);
  let updating = $state(false);

  $effect(() => {
    // What gets downloaded depends on the account, and a first start installs it.
    void [app.accounts.selected, games.status[instance.id]?.state];
    api
      .horizonStatus()
      .then((next) => (status = next))
      .catch(showError);
  });

  async function update() {
    updating = true;
    try {
      status = await api.updateHorizon();
    } catch (error) {
      showError(error);
    }
    updating = false;
  }
</script>

<div class="flex flex-col gap-2 text-left text-xs">
  <p class="rounded-lg border border-amber-500 p-2" role="note">{t('instances.rustWarning')}</p>
  {#if status}
    <p class="text-(--muted)">{t(`horizon.starts.${status.channel}`)}</p>
    <div class="flex flex-wrap items-center justify-between gap-2">
      <span class="text-(--muted)">{status.version ?? t('horizon.notDownloaded')}</span>
      <Button icon="refresh" disabled={updating || isActive(instance.id)} onclick={update}>
        {t(updating ? 'horizon.updating' : 'horizon.update')}
      </Button>
    </div>
  {/if}
</div>
