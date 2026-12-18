/** The running import. Kept outside the page so it survives switching pages. */
import { listen } from '@tauri-apps/api/event';
import * as api from '../../lib/api';
import { t } from '../../lib/i18n.svelte';
import { loadInstances, showError } from '../../lib/stores.svelte';
import type { Imported, ImportProgress } from '../../lib/types';
import { toast } from '../ui/toast.svelte';

export const ARCHIVES = ['zip', 'mrpack'];

export const importing = $state({
  progress: null as ImportProgress | null,
  /** Files of the last import the user has to fetch by hand. */
  manual: [] as Imported['manual'],
});

export async function importArchive(path: string) {
  if (importing.progress) return;
  importing.progress = { stage: 'reading', done: 0, total: 0 };
  let stopListening = () => {};
  try {
    stopListening = await listen<ImportProgress>('task://progress', (event) => {
      importing.progress = event.payload;
    });
    const { instance, manual } = await api.importInstance(path);
    importing.manual = manual;
    await loadInstances();
    toast(t('import.done', { name: instance.name }), 'success');
  } catch (error) {
    showError(error);
  }
  stopListening();
  importing.progress = null;
}
