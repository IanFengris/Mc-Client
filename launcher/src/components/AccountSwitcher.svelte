<script lang="ts">
  import { confirm } from '@tauri-apps/plugin-dialog';
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { app, changeAccounts } from '../lib/stores.svelte';
  import type { Account } from '../lib/types';
  import AccountDialog from './AccountDialog.svelte';

  let dialog: AccountDialog;

  async function remove(account: Account) {
    const sure = await confirm(t('accounts.confirmRemove', { name: account.name }), {
      kind: 'warning',
    });
    if (sure) await changeAccounts(() => api.removeAccount(account.id));
  }
</script>

<div class="flex flex-col gap-1 border-t border-(--border) pt-3">
  {#each app.accounts.accounts as account (account.id)}
    {@const selected = account.id === app.accounts.selected}
    <div class="flex items-center rounded-lg {selected ? 'bg-(--bg)' : ''}">
      <button
        class="flex min-w-0 flex-1 cursor-pointer items-center gap-2 p-2 text-left"
        aria-pressed={selected}
        onclick={() => changeAccounts(() => api.selectAccount(account.id))}
      >
        {#if account.kind === 'microsoft'}
          <img class="size-8 rounded" src="https://mc-heads.net/avatar/{account.id}/32" alt="" />
        {:else}
          <span
            class="flex size-8 shrink-0 items-center justify-center rounded bg-(--accent) font-bold text-(--accent-text)"
            aria-hidden="true"
          >
            {account.name[0].toUpperCase()}
          </span>
        {/if}
        <span class="min-w-0">
          <span class="block truncate {selected ? 'font-bold' : ''}">{account.name}</span>
          <span class="block text-xs text-(--muted)">{t(`accounts.${account.kind}`)}</span>
        </span>
      </button>
      <button
        class="cursor-pointer p-2 text-(--muted) hover:text-red-500"
        aria-label={t('accounts.remove', { name: account.name })}
        onclick={() => remove(account)}
      >
        ✕
      </button>
    </div>
  {/each}
  <button class="button" onclick={() => dialog.show()}>{t('accounts.add')}</button>
</div>

<AccountDialog bind:this={dialog} />
