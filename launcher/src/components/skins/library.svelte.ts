/** State and actions of the Skins page. */
import * as api from '../../lib/api';
import { t } from '../../lib/i18n.svelte';
import { app } from '../../lib/stores.svelte';
import type { AppError, Cape, CurrentSkin, Skin, SkinVariant } from '../../lib/types';
import { toast } from '../ui/toast.svelte';

const message = (error: unknown) => (error as AppError)?.message ?? String(error);

export const library = $state({
  skins: [] as Skin[],
  loading: true,
  selectedId: null as string | null,
  current: null as CurrentSkin | null,
  capes: [] as Cape[],
  /** ID of the skin being uploaded. */
  applyingId: null as string | null,
  libraryError: '',
  accountError: '',
});

/** The selected account, if it is one that skins can be applied to. */
export function microsoftAccount() {
  const account = app.accounts.accounts.find((entry) => entry.id === app.accounts.selected);
  return account?.kind === 'microsoft' ? account : null;
}

/** Whether the account wears this skin with this arm width. */
export const isWorn = (skin: Skin) =>
  library.current?.skin_id === skin.id && library.current.variant === skin.variant;

export async function loadSkins() {
  try {
    library.skins = await api.listSkins();
    library.libraryError = '';
  } catch (error) {
    library.libraryError = message(error);
  }
  library.loading = false;
}

/** Asks Mojang what the account wears and which capes it has. */
export async function loadAccount() {
  const id = microsoftAccount()?.id;
  [library.current, library.capes, library.accountError] = [null, [], ''];
  if (!id) return;
  try {
    const current = await api.currentSkin(id);
    const capes = await api.listCapes(id);
    // The user may have switched accounts while we waited.
    if (microsoftAccount()?.id !== id) return;
    [library.current, library.capes] = [current, capes];
  } catch (error) {
    if (microsoftAccount()?.id === id) library.accountError = message(error);
  }
}

/** Runs an action and reports the result as a toast. Returns false if it failed. */
async function report(action: () => Promise<unknown>, done: string) {
  try {
    await action();
    toast(t(done), 'success');
    return true;
  } catch (error) {
    toast(message(error), 'error');
    return false;
  }
}

export async function addSkin(name: string, variant: SkinVariant, image: string) {
  let added: Skin | undefined;
  await report(async () => {
    added = await api.addSkin(name, variant, image);
    library.selectedId = added.id;
    await loadSkins();
  }, 'skins.saved');
  return added;
}

export const updateSkin = (id: string, name: string, variant: SkinVariant) =>
  report(async () => {
    await api.updateSkin(id, name, variant);
    await loadSkins();
  }, 'skins.saved');

export const deleteSkin = (id: string) =>
  report(async () => {
    await api.deleteSkin(id);
    if (library.selectedId === id) library.selectedId = null;
    await loadSkins();
  }, 'skins.deleted');

export async function applySkin(id: string) {
  const account = microsoftAccount();
  if (!account || library.applyingId) return;
  library.applyingId = id;
  const applied = await report(() => api.applySkin(account.id, id), 'skins.appliedToast');
  if (applied) await loadAccount();
  library.applyingId = null;
}

export async function resetSkin() {
  const account = microsoftAccount();
  if (!account) return;
  if (await report(() => api.resetSkin(account.id), 'skins.resetToast')) await loadAccount();
}

export async function selectCape(capeId: string | null) {
  const account = microsoftAccount();
  if (!account) return;
  const changed = await report(() => api.selectCape(account.id, capeId), 'skins.capeChanged');
  // The list may belong to another account by now.
  if (changed && microsoftAccount()?.id === account.id) {
    for (const cape of library.capes) cape.active = cape.id === capeId;
  }
}
