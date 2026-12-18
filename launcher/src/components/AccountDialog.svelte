<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { changeAccounts } from '../lib/stores.svelte';
  import type { AppError, DeviceCode } from '../lib/types';
  import Button from './ui/Button.svelte';
  import Modal from './ui/Modal.svelte';
  import TextField from './ui/TextField.svelte';

  let isOpen = $state(false);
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
    isOpen = true;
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
        isOpen = false;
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
      isOpen = false;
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

  /** Closing the dialog also stops a login that is still waiting. */
  function setOpen(open: boolean) {
    if (!open && isOpen && busy) api.cancelMicrosoftLogin();
    isOpen = open;
  }
</script>

<Modal bind:open={() => isOpen, setOpen} title={t('accounts.add')}>
  <div class="flex flex-col gap-3">
    {#if code}
      <p>{t('accounts.enterCode')}</p>
      <p class="text-center text-3xl font-bold tracking-widest select-text">{code.user_code}</p>
      <Button variant="primary" icon="copy" onclick={copyAndOpen}>
        {t('accounts.copyAndOpen')}
      </Button>
      <p class="text-sm text-(--muted)">{t('accounts.waiting')}</p>
    {:else}
      <Button variant="primary" disabled={!microsoftAvailable || busy} onclick={startMicrosoft}>
        {t('accounts.signInMicrosoft')}
      </Button>
      {#if !microsoftAvailable}
        <p class="text-sm text-(--muted)">{t('accounts.noClientId')}</p>
      {/if}
      <form class="flex gap-2" onsubmit={addOffline}>
        <div class="min-w-0 flex-1">
          <TextField
            bind:value={name}
            maxlength={16}
            placeholder={t('accounts.offlineName')}
            aria-label={t('accounts.offlineName')}
          />
        </div>
        <Button type="submit">{t('accounts.addOffline')}</Button>
      </form>
    {/if}

    {#if error}<p class="text-(--danger)" role="alert">{error}</p>{/if}
  </div>
  {#snippet actions()}
    <Button onclick={() => setOpen(false)}>{t('dialog.cancel')}</Button>
  {/snippet}
</Modal>
