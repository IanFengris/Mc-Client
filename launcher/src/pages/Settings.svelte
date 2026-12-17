<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { LANGUAGES, t } from '../lib/i18n.svelte';
  import { app, updateSettings } from '../lib/stores.svelte';
  import type { Theme } from '../lib/types';

  async function chooseBackground() {
    const path = await open({
      filters: [{ name: 'Image', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
    });
    if (path) await updateSettings({ background_image: path });
  }

  async function chooseDataDir() {
    const path = await open({ directory: true });
    if (path) await updateSettings({ data_dir: path });
  }

  const value = (event: Event) => (event.currentTarget as HTMLInputElement).value;
</script>

{#if app.settings}
  <section class="flex max-w-2xl flex-col gap-4 p-6">
    <h1 class="text-2xl font-bold">{t('nav.settings')}</h1>

    <div class="card flex flex-col gap-3">
      <h2 class="font-semibold">{t('settings.appearance')}</h2>
      <label class="flex items-center justify-between">
        {t('settings.language')}
        <select
          class="field"
          value={app.settings.language}
          onchange={(e) => updateSettings({ language: value(e) })}
        >
          {#each Object.entries(LANGUAGES) as [code, dictionary] (code)}
            <option value={code}>{dictionary['language.name']}</option>
          {/each}
        </select>
      </label>
      <label class="flex items-center justify-between">
        {t('settings.theme')}
        <select
          class="field"
          value={app.settings.theme}
          onchange={(e) => updateSettings({ theme: value(e) as Theme })}
        >
          <option value="dark">{t('settings.theme.dark')}</option>
          <option value="light">{t('settings.theme.light')}</option>
        </select>
      </label>
      <label class="flex items-center justify-between">
        {t('settings.accent')}
        <input
          type="color"
          value={app.settings.accent}
          onchange={(e) => updateSettings({ accent: value(e) })}
        />
      </label>
      <div class="flex items-center justify-between gap-2">
        <span>{t('settings.background')}</span>
        <span class="flex gap-2">
          <button class="button" onclick={chooseBackground}>{t('settings.choose')}</button>
          <button class="button" onclick={() => updateSettings({ background_image: null })}>
            {t('settings.reset')}
          </button>
        </span>
      </div>
    </div>

    <div class="card flex flex-col gap-3">
      <h2 class="font-semibold">{t('settings.memory')}</h2>
      <label class="flex items-center justify-between">
        {t('settings.minMemory')}
        <input
          class="field w-32"
          type="number"
          min="256"
          step="256"
          value={app.settings.default_min_mem_mb}
          onchange={(e) => updateSettings({ default_min_mem_mb: Number(value(e)) })}
        />
      </label>
      <label class="flex items-center justify-between">
        {t('settings.maxMemory')}
        <input
          class="field w-32"
          type="number"
          min="256"
          step="256"
          value={app.settings.default_max_mem_mb}
          onchange={(e) => updateSettings({ default_max_mem_mb: Number(value(e)) })}
        />
      </label>
      <p class="text-sm text-(--muted)">
        {t('settings.systemMemory', { total: app.system?.total_memory_mb ?? 0 })}
      </p>
    </div>

    <div class="card flex flex-col gap-3">
      <h2 class="font-semibold">{t('settings.data')}</h2>
      <p class="text-sm break-all select-text">{app.system?.data_dir}</p>
      <p class="text-sm text-(--muted)">{t('settings.dataHint')}</p>
      <div class="flex gap-2">
        <button class="button" onclick={chooseDataDir}>{t('settings.choose')}</button>
        <button class="button" onclick={() => updateSettings({ data_dir: null })}>
          {t('settings.reset')}
        </button>
      </div>
    </div>
  </section>
{/if}
