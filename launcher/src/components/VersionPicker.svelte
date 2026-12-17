<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import type { GameVersion } from '../lib/types';
  import Select from './ui/Select.svelte';
  import TextField from './ui/TextField.svelte';
  import Toggle from './ui/Toggle.svelte';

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
  <TextField
    bind:value={search}
    placeholder={t('instances.search')}
    aria-label={t('instances.search')}
  />
  <Select
    size={6}
    options={shown.map((version) => ({ value: version.id, label: version.id }))}
    bind:value={selected}
    aria-label={t('instances.version')}
  />
  <div class="flex gap-6 text-sm">
    <Toggle label={t('instances.snapshots')} bind:checked={snapshots} />
    <Toggle label={t('instances.old')} bind:checked={old} />
  </div>
</div>
