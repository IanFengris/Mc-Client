<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import type { GameVersion } from '../lib/types';

  let { versions, selected = $bindable() }: { versions: GameVersion[]; selected: string } =
    $props();

  let search = $state('');
  let snapshots = $state(false);
  let old = $state(false);

  const shown = $derived(
    versions.filter((version) => {
      const wanted =
        version.type === 'release' ||
        (snapshots && version.type === 'snapshot') ||
        (old && version.type.startsWith('old_'));
      // The current choice stays visible, so editing never changes it by accident.
      return version.id === selected || (wanted && version.id.includes(search));
    }),
  );
</script>

<div class="flex flex-col gap-1">
  <span>{t('instances.version')}</span>
  <input
    class="field"
    bind:value={search}
    placeholder={t('instances.search')}
    aria-label={t('instances.search')}
  />
  <select class="field" size="6" bind:value={selected} aria-label={t('instances.version')}>
    {#each shown as version (version.id)}
      <option value={version.id}>{version.id}</option>
    {/each}
  </select>
  <div class="flex gap-4 text-sm">
    <label><input type="checkbox" bind:checked={snapshots} /> {t('instances.snapshots')}</label>
    <label><input type="checkbox" bind:checked={old} /> {t('instances.old')}</label>
  </div>
</div>
