<!-- The big play screen: pick an instance, press PLAY, or jump back into a recent one. -->
<script lang="ts">
  import HorizonInfo from '../components/HorizonInfo.svelte';
  import PlayButton from '../components/PlayButton.svelte';
  import Badge from '../components/ui/Badge.svelte';
  import Button from '../components/ui/Button.svelte';
  import Card from '../components/ui/Card.svelte';
  import EmptyState from '../components/ui/EmptyState.svelte';
  import Select from '../components/ui/Select.svelte';
  import { lastPlayed } from '../lib/format';
  import { t } from '../lib/i18n.svelte';
  import { app, backgroundStyle, updateSettings } from '../lib/stores.svelte';
  import { describe } from '../lib/types';

  const RECENT_COUNT = 4;

  const selected = $derived(
    app.instances.find((instance) => instance.id === app.settings?.selected_instance) ??
      app.instances[0],
  );
  const recent = $derived(
    app.instances
      .filter((instance) => instance.last_played)
      .sort((a, b) => Date.parse(b.last_played!) - Date.parse(a.last_played!))
      .slice(0, RECENT_COUNT),
  );
</script>

<section class="flex min-h-full flex-col gap-4 p-6" style={backgroundStyle()}>
  <div class="flex flex-1 flex-col items-center justify-center">
    {#if selected}
      <Card class="w-full max-w-xl items-center text-center">
        <h1 class="max-w-full truncate text-4xl">{selected.name}</h1>
        <p class="text-(--muted)">{describe(selected)}</p>
        <PlayButton instance={selected} large />
        {#if selected.kind === 'rust'}<HorizonInfo instance={selected} />{/if}
        <Select
          aria-label={t('nav.instances')}
          value={selected.id}
          options={app.instances.map(({ id, name }) => ({ value: id, label: name }))}
          onchange={(id) => updateSettings({ selected_instance: id })}
        />
      </Card>
    {:else}
      <Card>
        <EmptyState icon="boxes" title={t('home.noInstance')}>
          <Button variant="primary" icon="plus" onclick={() => (app.page = 'instances')}>
            {t('instances.new')}
          </Button>
        </EmptyState>
      </Card>
    {/if}
  </div>

  {#if recent.length}
    <Card title={t('home.recent')}>
      <ul class="grid grid-cols-[repeat(auto-fill,minmax(13rem,1fr))] gap-3">
        {#each recent as instance (instance.id)}
          <li>
            <Card lift class="h-full items-start">
              <Button
                variant="ghost"
                class="-ml-3.5 max-w-full"
                aria-pressed={instance.id === selected?.id}
                onclick={() => updateSettings({ selected_instance: instance.id })}
              >
                <span class="truncate">{instance.name}</span>
              </Button>
              <Badge>{describe(instance)}</Badge>
              <p class="text-xs text-(--muted)">{lastPlayed(instance)}</p>
              <PlayButton {instance} />
            </Card>
          </li>
        {/each}
      </ul>
    </Card>
  {/if}
</section>
