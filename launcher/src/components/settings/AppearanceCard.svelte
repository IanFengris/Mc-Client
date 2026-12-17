<!-- Settings card for palette, theme, accent, background image and language. -->
<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { LANGUAGES, t } from '../../lib/i18n.svelte';
  import { updateSettings } from '../../lib/stores.svelte';
  import type { Settings, Theme } from '../../lib/types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Select from '../ui/Select.svelte';
  import AccentPicker from './AccentPicker.svelte';
  import StylePicker from './StylePicker.svelte';

  let { settings }: { settings: Settings } = $props();

  const themes = $derived(
    (['system', 'light', 'dark'] as const).map((value) => ({
      value,
      label: t(`settings.theme.${value}`),
    })),
  );
  const languages = Object.entries(LANGUAGES).map(([value, dictionary]) => ({
    value,
    label: dictionary['language.name'],
  }));

  async function chooseBackground() {
    const path = await open({
      filters: [{ name: 'Image', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
    });
    if (path) await updateSettings({ background_image: path });
  }
</script>

<Card title={t('settings.appearance')}>
  <span>{t('settings.style')}</span>
  <StylePicker selected={settings.style} onchange={(style) => updateSettings({ style })} />
  <Select
    label={t('settings.theme')}
    value={settings.theme}
    options={themes}
    onchange={(theme) => updateSettings({ theme: theme as Theme })}
  />
  <AccentPicker accent={settings.accent} onchange={(accent) => updateSettings({ accent })} />
  <div class="flex items-center justify-between gap-2">
    <span>{t('settings.background')}</span>
    <span class="flex gap-2">
      <Button onclick={chooseBackground}>{t('settings.choose')}</Button>
      <Button onclick={() => updateSettings({ background_image: null })}>
        {t('settings.reset')}
      </Button>
    </span>
  </div>
  <Select
    label={t('settings.language')}
    value={settings.language}
    options={languages}
    onchange={(language) => updateSettings({ language })}
  />
</Card>
