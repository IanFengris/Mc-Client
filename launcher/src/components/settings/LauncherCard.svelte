<!-- Settings card for the Discord status and the update check. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import * as api from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import { showError, updateSettings } from '../../lib/stores.svelte';
  import type { Settings } from '../../lib/types';
  import Card from '../ui/Card.svelte';
  import Toggle from '../ui/Toggle.svelte';

  let { settings }: { settings: Settings } = $props();

  let discord = $state<boolean | null>(null);
  onMount(() => {
    api.discordAvailable().then((available) => (discord = available), showError);
  });
</script>

<Card title={t('settings.launcher')}>
  <Toggle
    label={t('settings.discord')}
    checked={settings.discord_rpc && discord === true}
    disabled={!discord}
    onchange={(discord_rpc) => updateSettings({ discord_rpc })}
  />
  {#if discord === false}
    <p class="text-sm text-(--muted)">{t('settings.discordMissing')}</p>
  {/if}
  <Toggle
    label={t('settings.autoUpdate')}
    checked={settings.auto_update}
    onchange={(auto_update) => updateSettings({ auto_update })}
  />
</Card>
