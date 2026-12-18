<!-- One screenshot large, with ←/→ navigation and actions. Open while `index` is not negative. -->
<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core';
  import * as api from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import type { AppError, Screenshot } from '../../lib/types';
  import Button from '../ui/Button.svelte';
  import ConfirmDialog from '../ui/ConfirmDialog.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import Modal from '../ui/Modal.svelte';
  import { toast } from '../ui/toast.svelte';

  let {
    screenshots,
    index = $bindable(),
    ondelete,
  }: {
    screenshots: Screenshot[];
    index: number;
    ondelete: (deleted: Screenshot) => void;
  } = $props();

  let confirming = $state(false);
  const shown = $derived(screenshots[index]);

  function step(by: number) {
    index = (index + by + screenshots.length) % screenshots.length;
  }

  function onkeydown(event: KeyboardEvent) {
    if (!shown || confirming) return;
    if (event.key === 'ArrowLeft') step(-1);
    else if (event.key === 'ArrowRight') step(1);
  }

  async function run(action: 'open' | 'reveal' | 'copy' | 'delete', done?: string) {
    const target = shown;
    try {
      await api.screenshotAction(action, target);
      if (action === 'delete') ondelete(target);
      if (done) toast(t(done), 'success');
    } catch (error) {
      // A toast, because the page's error banner is hidden behind the dialog.
      toast((error as AppError)?.message ?? String(error), 'error');
    }
  }
</script>

<svelte:window {onkeydown} />

<div class="lightbox">
  <Modal
    bind:open={() => !!shown, (open) => open || (index = -1)}
    title={shown ? `${shown.instance_name} · ${new Date(shown.created).toLocaleString()}` : ''}
  >
    <img
      src={convertFileSrc(shown.path)}
      alt={t('screenshots.alt', {
        name: shown.instance_name,
        date: new Date(shown.created).toLocaleString(),
      })}
    />
    <p class="mt-2 text-center text-sm text-(--muted) select-text">
      {shown.file_name} · {shown.width}×{shown.height} · {index + 1}/{screenshots.length}
    </p>
    {#snippet actions()}
      <span class="previous">
        <IconButton icon="chevron" label={t('screenshots.previous')} onclick={() => step(-1)} />
      </span>
      <span class="next">
        <IconButton icon="chevron" label={t('screenshots.next')} onclick={() => step(1)} />
      </span>
      <span class="flex-1"></span>
      <Button icon="external" onclick={() => run('open')}>{t('screenshots.open')}</Button>
      <Button icon="copy" onclick={() => run('copy', 'screenshots.copied')}>
        {t('screenshots.copy')}
      </Button>
      <Button icon="folder" onclick={() => run('reveal')}>{t('screenshots.reveal')}</Button>
      <Button variant="danger" icon="trash" onclick={() => (confirming = true)}>
        {t('screenshots.delete')}
      </Button>
      <Button onclick={() => (index = -1)}>{t('error.dismiss')}</Button>
    {/snippet}
  </Modal>
</div>

<ConfirmDialog
  bind:open={confirming}
  title={t('screenshots.deleteTitle')}
  message={t('screenshots.confirmDelete', { name: shown?.file_name ?? '' })}
  confirmLabel={t('screenshots.delete')}
  danger
  onconfirm={() => run('delete', 'screenshots.deleted')}
/>

<style>
  /* Pictures need more room than a normal dialog. */
  .lightbox :global(dialog) {
    width: min(70rem, calc(100vw - 2rem));
  }

  img {
    width: 100%;
    max-height: 62vh;
    object-fit: contain;
  }

  .previous {
    transform: rotate(90deg);
  }

  .next {
    transform: rotate(-90deg);
  }
</style>
