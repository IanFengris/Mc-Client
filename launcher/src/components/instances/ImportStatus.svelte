<!-- Progress of the running import, and afterwards the files to download by hand. -->
<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { t } from '../../lib/i18n.svelte';
  import { showError } from '../../lib/stores.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Modal from '../ui/Modal.svelte';
  import { importing } from './import.svelte';
</script>

{#if importing.progress}
  {@const { stage, done, total } = importing.progress}
  <div class="mb-4" role="status">
    <Card row>
      <span>{t(`import.stage.${stage}`)}</span>
      <progress
        class="flex-1 accent-(--accent)"
        aria-label={t(`import.stage.${stage}`)}
        max={total || undefined}
        value={total ? done : undefined}
      ></progress>
      {#if total}<span class="text-sm text-(--muted)">{done} / {total}</span>{/if}
    </Card>
  </div>
{/if}

<Modal
  title={t('import.manualTitle')}
  bind:open={() => importing.manual.length > 0, (open) => open || (importing.manual = [])}
>
  <p class="mb-3 text-sm text-(--muted)">{t('import.manualHint')}</p>
  <ul class="flex flex-col gap-2">
    {#each importing.manual as file (file.path)}
      <li class="flex items-center justify-between gap-3">
        <span class="min-w-0 break-all select-text">{file.path}</span>
        {#if file.url}
          {@const url = file.url}
          <Button icon="external" onclick={() => openUrl(url).catch(showError)}>
            {t('import.openPage')}
          </Button>
        {/if}
      </li>
    {/each}
  </ul>
  {#snippet actions()}
    <Button onclick={() => (importing.manual = [])}>{t('dialog.cancel')}</Button>
  {/snippet}
</Modal>
