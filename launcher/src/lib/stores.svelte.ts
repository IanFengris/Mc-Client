/** App-wide UI state. */
import { convertFileSrc } from '@tauri-apps/api/core';
import * as api from './api';
import type { AppError, Settings, SystemInfo } from './types';

export const PAGES = ['home', 'instances', 'browse', 'skins', 'screenshots', 'settings'] as const;
export type Page = (typeof PAGES)[number];

export const app = $state({
  page: 'home' as Page,
  settings: null as Settings | null,
  system: null as SystemInfo | null,
  error: '',
});

export function showError(error: unknown) {
  app.error = (error as AppError)?.message ?? String(error);
}

export async function loadApp() {
  try {
    [app.settings, app.system] = await Promise.all([api.getSettings(), api.getSystemInfo()]);
  } catch (error) {
    showError(error);
  }
}

/** Saves a change and applies it only if the backend accepted it. */
export async function updateSettings(patch: Partial<Settings>) {
  if (!app.settings) return;
  const next = { ...$state.snapshot(app.settings), ...patch };
  try {
    await api.saveSettings(next);
    app.settings = next;
    app.system = await api.getSystemInfo();
    app.error = '';
  } catch (error) {
    showError(error);
  }
}

export function backgroundStyle(): string {
  const image = app.settings?.background_image;
  if (!image)
    return 'background: linear-gradient(135deg, var(--bg), color-mix(in srgb, var(--accent) 35%, var(--bg)))';
  return `background: center / cover url("${convertFileSrc(image)}")`;
}
