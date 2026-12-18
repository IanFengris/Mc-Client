<!-- Left side of the Skins page: 3D preview, arm model, Apply and capes. -->
<script lang="ts">
  import { t } from '../../lib/i18n.svelte';
  import type { SkinVariant } from '../../lib/types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import ConfirmDialog from '../ui/ConfirmDialog.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import CapePicker from './CapePicker.svelte';
  import {
    applySkin,
    isWorn,
    library,
    loadAccount,
    microsoftAccount,
    resetSkin,
    updateSkin,
  } from './library.svelte';
  import SkinViewer from './SkinViewer.svelte';

  const selected = $derived(library.skins.find((skin) => skin.id === library.selectedId));
  const shown = $derived(selected ?? library.current);
  const cape = $derived(library.capes.find((entry) => entry.active)?.image ?? null);
  const applying = $derived(library.applyingId !== null);
  const worn = $derived(!!selected && isWorn(selected));
  const label = $derived(applying ? 'skins.applying' : worn ? 'skins.applied' : 'skins.apply');

  let confirmingReset = $state(false);

  function setVariant(variant: string) {
    if (selected) updateSkin(selected.id, selected.name, variant as SkinVariant);
  }
</script>

<div class="rail">
  <Card>
    <div class="stage">
      {#if shown?.image}
        <SkinViewer image={shown.image} variant={shown.variant} {cape} />
      {:else}
        <p class="text-center text-(--muted)">{t('skins.pick')}</p>
      {/if}
    </div>
    {#if selected}
      <div class="flex justify-center">
        <Tabs
          label={t('skins.model')}
          tabs={[
            { id: 'classic', label: t('skins.classic') },
            { id: 'slim', label: t('skins.slim') },
          ]}
          bind:selected={() => selected.variant, setVariant}
        />
      </div>
    {/if}
    <Button
      variant="primary"
      class="apply"
      disabled={!microsoftAccount() || !selected || applying || worn}
      title={microsoftAccount() ? undefined : t('skins.needMicrosoft')}
      onclick={() => selected && applySkin(selected.id)}
    >
      {t(label)}
    </Button>
    {#if microsoftAccount()}
      <Button variant="ghost" onclick={() => (confirmingReset = true)}>{t('skins.reset')}</Button>
    {/if}
  </Card>

  {#if !microsoftAccount()}
    <Card>
      <EmptyState
        icon="user"
        title={t('skins.needMicrosoft')}
        text={t('skins.needMicrosoftHint')}
      />
    </Card>
  {:else if library.accountError}
    <Card>
      <p role="alert" class="select-text">{library.accountError}</p>
      <Button icon="refresh" onclick={loadAccount}>{t('skins.retry')}</Button>
    </Card>
  {:else}
    <CapePicker />
  {/if}
</div>

<ConfirmDialog
  bind:open={confirmingReset}
  title={t('skins.reset')}
  message={t('skins.confirmReset')}
  confirmLabel={t('skins.reset')}
  danger
  onconfirm={resetSkin}
/>

<style>
  .rail {
    position: sticky;
    top: 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
    width: 260px;
    flex-shrink: 0;
    align-self: flex-start;
    max-height: calc(100vh - 3rem);
    overflow-y: auto;
  }

  /* Without this the cards shrink instead of the rail scrolling. */
  .rail > :global(*) {
    flex-shrink: 0;
  }

  .stage {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 300px;
  }

  .rail :global(.apply) {
    min-height: 48px;
    font-size: 1rem;
  }
</style>
