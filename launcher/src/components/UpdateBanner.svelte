<!-- "Update available → Restart", checked once when the launcher starts. -->
<script lang="ts">
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { app, showError } from '../lib/stores.svelte';
  import Button from './ui/Button.svelte';
  import Card from './ui/Card.svelte';

  let version = $state<string | null>(null);
  let installing = $state(false);
  let checked = false;

  $effect(() => {
    if (checked || !app.settings) return;
    checked = true;
    if (app.settings.auto_update)
      api.checkForUpdate().then((found) => (version = found), showError);
  });

  async function install() {
    installing = true;
    try {
      await api.installUpdate();
    } catch (error) {
      showError(error);
    }
    installing = false;
  }
</script>

{#if version}
  <div class="m-4">
    <Card row class="justify-between" role="status">
      <span>{t('update.available', { version })}</span>
      <Button variant="primary" disabled={installing} onclick={install}>
        {t(installing ? 'update.installing' : 'update.restart')}
      </Button>
    </Card>
  </div>
{/if}
