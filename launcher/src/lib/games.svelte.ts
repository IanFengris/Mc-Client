/** Running games and their logs. */
import { listen } from '@tauri-apps/api/event';
import * as api from './api';
import { t } from './i18n.svelte';
import { app, loadInstances, showError } from './stores.svelte';
import type { GameStatus, LogLine } from './types';

const MAX_LOG_LINES = 3000;

export const games = $state({
  status: {} as Record<string, GameStatus>,
  logs: {} as Record<string, LogLine[]>,
  /** Instance whose log is shown on the log page. */
  logsFor: '',
});

export const isActive = (id: string) =>
  games.status[id] !== undefined && games.status[id].state !== 'stopped';

function onStatus(status: GameStatus) {
  games.status[status.id] = status;
  if (status.state !== 'stopped') return;
  if (status.error) showError(status.error);
  else if (status.exit_code) {
    showError(t('game.crashed', { code: status.exit_code }));
    openLogs(status.id);
  }
  loadInstances().catch(showError);
}

/** Call once at startup. */
export async function watchGames() {
  await listen<GameStatus>('game://status', (event) => onStatus(event.payload));
  await listen<{ id: string; lines: LogLine[] }>('game://log', ({ payload }) => {
    games.logs[payload.id] ??= [];
    // Read back after the assignment, so this is the reactive array and not the raw one.
    const lines = games.logs[payload.id];
    lines.push(...payload.lines);
    if (lines.length > MAX_LOG_LINES) lines.splice(0, lines.length - MAX_LOG_LINES);
  });
}

export async function play(id: string, joinServer?: string) {
  if (isActive(id)) return;
  app.error = '';
  games.logs[id] = [];
  games.status[id] = {
    id,
    state: 'preparing',
    stage: '',
    done: 0,
    total: 0,
    error: null,
    exit_code: null,
  };
  try {
    const { shared_account } = await api.launchInstance(id, joinServer);
    if (shared_account) showError(t('game.sharedAccount'));
  } catch (error) {
    delete games.status[id];
    showError(error);
  }
}

export const stop = (id: string) => api.stopInstance(id).catch(showError);

export function openLogs(id: string) {
  games.logsFor = id;
  app.page = 'logs';
}
