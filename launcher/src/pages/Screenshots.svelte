<!-- All screenshots as a masonry grid, filtered by instance. Click one to see it large. -->
<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core';
  import Lightbox from '../components/screenshots/Lightbox.svelte';
  import EmptyState from '../components/ui/EmptyState.svelte';
  import Select from '../components/ui/Select.svelte';
  import Spinner from '../components/ui/Spinner.svelte';
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { screenshotFilter } from '../lib/screenshots.svelte';
  import { app, showError } from '../lib/stores.svelte';
  import type { Screenshot } from '../lib/types';

  /** `null` while loading. */
  let screenshots = $state<Screenshot[] | null>(null);
  let index = $state(-1);

  const options = $derived([
    { value: '', label: t('screenshots.allInstances') },
    ...app.instances
      .filter((instance) => instance.kind === 'java')
      .map((instance) => ({ value: instance.id, label: instance.name })),
  ]);

  // A deleted instance must not stay selected.
  $effect(() => {
    const id = screenshotFilter.instanceId;
    if (id && !app.instances.some((instance) => instance.id === id)) {
      screenshotFilter.instanceId = '';
    }
  });

  $effect(() => {
    let outdated = false;
    screenshots = null;
    index = -1;
    api
      .listScreenshots(screenshotFilter.instanceId || null)
      .then((found) => {
        if (!outdated) screenshots = found;
      })
      .catch((error) => {
        if (outdated) return;
        screenshots = [];
        showError(error);
      });
    return () => (outdated = true);
  });

  function remove(deleted: Screenshot) {
    screenshots = screenshots?.filter((other) => other.path !== deleted.path) ?? null;
    index = Math.min(index, (screenshots?.length ?? 0) - 1);
  }
</script>

<section class="p-6">
  <div class="mb-4 flex items-center justify-between gap-4">
    <h1 class="text-2xl font-bold">{t('nav.screenshots')}</h1>
    <Select aria-label={t('nav.instances')} {options} bind:value={screenshotFilter.instanceId} />
  </div>

  {#if !screenshots}
    <div class="flex justify-center p-10"><Spinner /></div>
  {:else if screenshots.length === 0}
    <EmptyState icon="image" title={t('screenshots.empty')} text={t('screenshots.emptyHint')} />
  {:else}
    <!-- shortcut: full-size pictures as thumbnails; make small copies if big galleries lag. -->
    <ul class="columns-[16rem] gap-4">
      {#each screenshots as screenshot, at (screenshot.path)}
        <li class="mb-4 break-inside-avoid">
          <button
            type="button"
            class="block w-full cursor-pointer overflow-hidden rounded-2xl border border-(--border) transition hover:-translate-y-0.5 hover:border-(--accent)"
            onclick={() => (index = at)}
          >
            <img
              class="h-auto w-full"
              src={convertFileSrc(screenshot.path)}
              width={screenshot.width}
              height={screenshot.height}
              loading="lazy"
              alt={t('screenshots.alt', {
                name: screenshot.instance_name,
                date: new Date(screenshot.created).toLocaleString(),
              })}
            />
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

{#if screenshots}
  <Lightbox {screenshots} bind:index ondelete={remove} />
{/if}
