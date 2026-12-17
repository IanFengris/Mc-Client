<script lang="ts">
  import PlayButton from '../components/PlayButton.svelte';
  import { t } from '../lib/i18n.svelte';
  import { app, backgroundStyle, updateSettings } from '../lib/stores.svelte';
  import { describe } from '../lib/types';

  const selected = $derived(
    app.instances.find((instance) => instance.id === app.settings?.selected_instance) ??
      app.instances[0],
  );
</script>

<section class="flex h-full flex-col items-center justify-center gap-4" style={backgroundStyle()}>
  {#if selected}
    <div class="card flex flex-col items-center gap-2">
      <select
        class="field text-lg"
        aria-label={t('nav.instances')}
        value={selected.id}
        onchange={(e) => updateSettings({ selected_instance: e.currentTarget.value })}
      >
        {#each app.instances as instance (instance.id)}
          <option value={instance.id}>{instance.name}</option>
        {/each}
      </select>
      <span class="text-sm text-(--muted)">{describe(selected)}</span>
    </div>
  {:else}
    <button class="card cursor-pointer" onclick={() => (app.page = 'instances')}>
      {t('home.noInstance')}
    </button>
  {/if}
  {#if selected}
    <PlayButton instance={selected} large />
  {/if}
</section>
