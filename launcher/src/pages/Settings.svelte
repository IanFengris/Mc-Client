<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import AppearanceCard from '../components/settings/AppearanceCard.svelte';
  import LauncherCard from '../components/settings/LauncherCard.svelte';
  import Button from '../components/ui/Button.svelte';
  import Card from '../components/ui/Card.svelte';
  import TextField from '../components/ui/TextField.svelte';
  import { t } from '../lib/i18n.svelte';
  import { app, updateSettings } from '../lib/stores.svelte';

  async function chooseDataDir() {
    const path = await open({ directory: true });
    if (path) await updateSettings({ data_dir: path });
  }
</script>

{#if app.settings}
  <section class="flex max-w-2xl flex-col gap-4 p-6">
    <h1 class="text-2xl">{t('nav.settings')}</h1>

    <AppearanceCard settings={app.settings} />

    <LauncherCard settings={app.settings} />

    <Card title={t('settings.memory')}>
      <div class="grid grid-cols-2 gap-3">
        <TextField
          label={t('settings.minMemory')}
          type="number"
          min="256"
          step="256"
          value={app.settings.default_min_mem_mb}
          onchange={(value) => updateSettings({ default_min_mem_mb: Number(value) })}
        />
        <TextField
          label={t('settings.maxMemory')}
          type="number"
          min="256"
          step="256"
          value={app.settings.default_max_mem_mb}
          onchange={(value) => updateSettings({ default_max_mem_mb: Number(value) })}
        />
      </div>
      <p class="text-sm text-(--muted)">
        {t('settings.systemMemory', { total: app.system?.total_memory_mb ?? 0 })}
      </p>
    </Card>

    <Card title={t('settings.data')}>
      <p class="text-sm break-all select-text">{app.system?.data_dir}</p>
      <p class="text-sm text-(--muted)">{t('settings.dataHint')}</p>
      <div class="flex gap-2">
        <Button onclick={chooseDataDir}>{t('settings.choose')}</Button>
        <Button onclick={() => updateSettings({ data_dir: null })}>{t('settings.reset')}</Button>
      </div>
    </Card>
  </section>
{/if}
