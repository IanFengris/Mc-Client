<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { changeAccounts } from '../lib/stores.svelte';
  import type { AppError, DeviceCode } from '../lib/types';

  let element: HTMLDialogElement;
  let name = $state('');
  let error = $state('');
  let code = $state<DeviceCode | null>(null);
  let microsoftAvailable = $state(false);
  let busy = $state(false);

  export function show() {
    name = '';
    error = '';
    code = null;
    busy = false;
    element.showModal();
  }

  onMount(() => {
    api.microsoftLoginAvailable().then((available) => (microsoftAvailable = available));
    const unlisten = listen<{ error: string | null }>('auth://done', async (event) => {
      code = null;
      busy = false;
      if (event.payload.error) {
        error = event.payload.error;
      } else {
        await changeAccounts(api.listAccounts);
        element.close();
      }
    });
    return () => void unlisten.then((stop) => stop());
  });

  async function addOffline(event: SubmitEvent) {
    event.preventDefault();
    if (
      await changeAccounts(
        () => api.addOfflineAccount(name),
        (message) => (error = message),
      )
    )
      element.close();
  }

  async function startMicrosoft() {
    error = '';
    busy = true;
    try {
      code = await api.startMicrosoftLogin();
    } catch (failure) {
      busy = false;
      error = (failure as AppError).message;
    }
  }

  async function copyAndOpen() {
    if (!code) return;
    await navigator.clipboard.writeText(code.user_code);
    await openUrl(code.verification_uri);
  }

  function cancelLogin() {
    if (busy) api.cancelMicrosoftLogin();
  }
</script>

<dialog
  bind:this={element}
  onclose={cancelLogin}
  class="card m-auto w-96 text-(--text) backdrop:bg-black/60"
  aria-label={t('accounts.add')}
>
  <div class="flex flex-col gap-3">
    <h2 class="text-lg font-bold">{t('accounts.add')}</h2>

    {#if code}
      <p>{t('accounts.enterCode')}</p>
      <p class="text-center text-3xl font-bold tracking-widest select-text">{code.user_code}</p>
      <button class="button" onclick={copyAndOpen}>{t('accounts.copyAndOpen')}</button>
      <p class="text-sm text-(--muted)">{t('accounts.waiting')}</p>
    {:else}
      <button class="button" disabled={!microsoftAvailable || busy} onclick={startMicrosoft}>
        {t('accounts.signInMicrosoft')}
      </button>
      {#if !microsoftAvailable}
        <p class="text-sm text-(--muted)">{t('accounts.noClientId')}</p>
      {/if}
      <form class="flex gap-2" onsubmit={addOffline}>
        <input
          class="field min-w-0 flex-1"
          bind:value={name}
          maxlength="16"
          placeholder={t('accounts.offlineName')}
          aria-label={t('accounts.offlineName')}
        />
        <button class="button" type="submit">{t('accounts.addOffline')}</button>
      </form>
    {/if}

    {#if error}<p class="text-red-500" role="alert">{error}</p>{/if}
    <button class="button" onclick={() => element.close()}>{t('dialog.cancel')}</button>
  </div>
</dialog>
