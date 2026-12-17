<script lang="ts">
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { app, changeAccounts } from '../lib/stores.svelte';
  import type { Account } from '../lib/types';
  import AccountDialog from './AccountDialog.svelte';
  import Button from './ui/Button.svelte';
  import ConfirmDialog from './ui/ConfirmDialog.svelte';
  import IconButton from './ui/IconButton.svelte';

  let dialog: AccountDialog;

  let asking = $state(false);
  let doomed = $state<Account | null>(null);

  function remove() {
    const id = doomed!.id;
    changeAccounts(() => api.removeAccount(id));
  }
</script>

<div class="flex flex-col gap-1 border-t border-(--border) pt-3">
  {#each app.accounts.accounts as account (account.id)}
    {@const selected = account.id === app.accounts.selected}
    <div class="flex items-center rounded-lg {selected ? 'bg-(--accent)/15' : ''}">
      <button
        class="flex min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-lg p-2 text-left"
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
      <IconButton
        icon="x"
        label={t('accounts.remove', { name: account.name })}
        onclick={() => ((doomed = account), (asking = true))}
      />
    </div>
  {/each}
  <Button icon="plus" onclick={() => dialog.show()}>{t('accounts.add')}</Button>
</div>

<AccountDialog bind:this={dialog} />
<ConfirmDialog
  bind:open={asking}
  title={t('accounts.remove', { name: doomed?.name ?? '' })}
  message={t('accounts.confirmRemove', { name: doomed?.name ?? '' })}
  confirmLabel={t('instances.delete')}
  danger
  onconfirm={remove}
/>
