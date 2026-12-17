/** Display text for instance times. */
import { t } from './i18n.svelte';
import { app } from './stores.svelte';
import type { Instance } from './types';

export const lastPlayed = (instance: Instance) =>
  instance.last_played
    ? t('instances.lastPlayed', {
        date: new Date(instance.last_played).toLocaleDateString(app.settings?.language),
      })
    : t('instances.neverPlayed');

export const playtime = (instance: Instance) =>
  t('instances.playtime', {
    hours: Math.floor(instance.playtime_secs / 3600),
    minutes: Math.floor((instance.playtime_secs % 3600) / 60),
  });
