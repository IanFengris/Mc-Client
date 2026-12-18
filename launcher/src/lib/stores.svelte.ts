/** App-wide UI state. */
import { convertFileSrc } from '@tauri-apps/api/core';
import * as api from './api';
import type { AccountList, AppError, ContentKind, Instance, Settings, SystemInfo } from './types';

export const PAGES = ['home', 'instances', 'browse', 'skins', 'screenshots', 'settings'] as const;
export type Page = (typeof PAGES)[number];

export const app = $state({
  page: 'home' as Page | 'logs' | 'content' | 'servers',
  /** Instance shown on the content and servers pages. */
  contentFor: '',
  /** Set by the content page's "Add content" button; Browse reads it once and clears it. */
  browseFor: null as { instanceId: string; kind: ContentKind } | null,
  settings: null as Settings | null,
  system: null as SystemInfo | null,
  error: '',
  instances: [] as Instance[],
  accounts: { accounts: [], selected: null } as AccountList,
});

export function showError(error: unknown) {
  app.error = (error as AppError)?.message ?? String(error);
}

export async function loadApp() {
  try {
    [app.settings, app.system] = await Promise.all([api.getSettings(), api.getSystemInfo()]);
    app.accounts = await api.listAccounts();
    await loadInstances();
  } catch (error) {
    showError(error);
  }
}

export async function loadInstances() {
  app.instances = await api.listInstances();
}

/** Runs an account command and shows the new list. Returns false if it failed. */
export async function changeAccounts(
  command: () => Promise<AccountList>,
  onError: (message: string) => void = showError,
): Promise<boolean> {
  try {
    app.accounts = await command();
    return true;
  } catch (error) {
    onError((error as AppError)?.message ?? String(error));
    return false;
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
  // Without an image the sky behind the page shows through.
  if (!image) return '';
  return `background: center / cover url("${convertFileSrc(image)}")`;
}
