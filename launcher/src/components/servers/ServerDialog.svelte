<!-- Adds a server, or edits the one given to `show`. -->
<script lang="ts">
  import * as api from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import type { AppError, Server } from '../../lib/types';
  import Button from '../ui/Button.svelte';
  import Modal from '../ui/Modal.svelte';
  import TextField from '../ui/TextField.svelte';

  let {
    instanceId,
    onsaved,
    onfailed,
  }: {
    instanceId: string;
    onsaved: () => void;
    /** An edit failed because of the file, so the list is stale. */
    onfailed: (message: string) => void;
  } = $props();

  let open = $state(false);
  let editing = $state<Server>();
  let name = $state('');
  let address = $state('');
  let error = $state('');

  /** Opens the dialog; without a server it adds a new one. */
  export function show(server?: Server) {
    editing = server;
    name = server?.name ?? '';
    address = server?.address ?? '';
    error = '';
    open = true;
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    try {
      if (editing) await api.editServer(instanceId, editing, name, address.trim());
      else await api.addServer(instanceId, name, address.trim());
      open = false;
      onsaved();
    } catch (failure) {
      const message = (failure as AppError).message ?? String(failure);
      // Retrying a changed entry can never work; typing errors can be corrected here.
      if (editing && (failure as AppError).code === 'stale') {
        open = false;
        onfailed(message);
      } else error = message;
    }
  }
</script>

<Modal bind:open title={t(editing ? 'servers.edit' : 'servers.add')}>
  <form id="server-form" class="flex flex-col gap-3" onsubmit={save}>
    <TextField label={t('servers.name')} bind:value={name} required />
    <TextField label={t('servers.address')} bind:value={address} required />
    {#if error}<p class="text-(--danger)" role="alert">{error}</p>{/if}
  </form>
  {#snippet actions()}
    <Button onclick={() => (open = false)}>{t('dialog.abort')}</Button>
    <Button variant="primary" type="submit" form="server-form">{t('dialog.save')}</Button>
  {/snippet}
</Modal>
