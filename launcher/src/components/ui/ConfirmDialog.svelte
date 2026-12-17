<!-- "Are you sure?" dialog. `onconfirm` runs when the user agrees. -->
<script lang="ts">
  import { t } from '../../lib/i18n.svelte';
  import Button from './Button.svelte';
  import Modal from './Modal.svelte';

  let {
    open = $bindable(false),
    title,
    message,
    confirmLabel,
    danger = false,
    onconfirm,
  }: {
    open?: boolean;
    title: string;
    message: string;
    confirmLabel: string;
    danger?: boolean;
    onconfirm: () => void;
  } = $props();

  function confirm() {
    open = false;
    onconfirm();
  }
</script>

<Modal bind:open {title}>
  <p>{message}</p>
  {#snippet actions()}
    <Button onclick={() => (open = false)}>{t('dialog.abort')}</Button>
    <Button variant={danger ? 'danger' : 'primary'} onclick={confirm}>{confirmLabel}</Button>
  {/snippet}
</Modal>
