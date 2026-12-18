<!-- Adds a new skin or edits name and arm model of a saved one. -->
<script lang="ts">
  import * as api from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import type { AppError, Skin, SkinVariant } from '../../lib/types';
  import Button from '../ui/Button.svelte';
  import Modal from '../ui/Modal.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import TextField from '../ui/TextField.svelte';
  import { toast } from '../ui/toast.svelte';
  import { addSkin, applySkin, microsoftAccount, updateSkin } from './library.svelte';
  import { detectVariant } from './render';
  import SkinSource from './SkinSource.svelte';
  import SkinViewer from './SkinViewer.svelte';

  let open = $state(false);
  let editing = $state<Skin | null>(null);
  let image = $state('');
  let name = $state('');
  let variant = $state<string>('classic');
  let busy = $state(false);

  /** Opens the dialog, empty for a new skin or filled with `skin`. */
  export function show(skin: Skin | null = null) {
    editing = skin;
    [image, name, variant] = [skin?.image ?? '', skin?.name ?? '', skin?.variant ?? 'classic'];
    open = true;
  }

  async function load(input: string) {
    if (busy) return;
    busy = true;
    try {
      const draft = await api.loadSkin(input);
      variant = draft.variant ?? (await detectVariant(draft.image).catch(() => 'classic'));
      [image, name] = [draft.image, draft.name];
    } catch (error) {
      toast((error as AppError)?.message ?? String(error), 'error');
    }
    busy = false;
  }

  async function save(apply: boolean) {
    busy = true;
    const model = variant as SkinVariant;
    if (editing) {
      if (await updateSkin(editing.id, name, model)) open = false;
    } else {
      const added = await addSkin(name, model, image);
      if (added) {
        open = false;
        if (apply) applySkin(added.id);
      }
    }
    busy = false;
  }
</script>

<Modal bind:open title={t(editing ? 'skins.edit' : 'skins.add')}>
  {#if !editing}
    <SkinSource {busy} onload={load} />
  {/if}
  {#if image}
    <div class="mt-3 flex items-center gap-4">
      <SkinViewer {image} variant={variant as SkinVariant} width={130} height={180} />
      <div class="flex min-w-0 flex-1 flex-col items-start gap-3">
        <div class="w-full">
          <TextField label={t('skins.name')} maxlength={64} bind:value={name} />
        </div>
        <Tabs
          label={t('skins.model')}
          tabs={[
            { id: 'classic', label: t('skins.classic') },
            { id: 'slim', label: t('skins.slim') },
          ]}
          bind:selected={variant}
        />
      </div>
    </div>
  {/if}

  {#snippet actions()}
    <Button onclick={() => (open = false)}>{t('dialog.abort')}</Button>
    <Button disabled={busy || !image || !name.trim()} onclick={() => save(false)}>
      {t('skins.save')}
    </Button>
    {#if !editing}
      <Button
        variant="primary"
        disabled={busy || !image || !name.trim() || !microsoftAccount()}
        title={microsoftAccount() ? undefined : t('skins.needMicrosoft')}
        onclick={() => save(true)}
      >
        {t('skins.saveApply')}
      </Button>
    {/if}
  {/snippet}
</Modal>
