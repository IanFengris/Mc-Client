<script lang="ts">
  import { games } from '../lib/games.svelte';
  import { t } from '../lib/i18n.svelte';
  import { app } from '../lib/stores.svelte';

  let search = $state('');
  let level = $state('');
  let follow = $state(true);
  let list: HTMLDivElement;

  const name = $derived(app.instances.find((instance) => instance.id === games.logsFor)?.name);
  const shown = $derived(
    (games.logs[games.logsFor] ?? []).filter(
      (line) =>
        (!level || line.level === level) && line.text.toLowerCase().includes(search.toLowerCase()),
    ),
  );

  $effect(() => {
    // Reading the length makes this run again when lines arrive.
    if (follow && shown.length) list.scrollTop = list.scrollHeight;
  });

  const copy = () =>
    navigator.clipboard.writeText(
      shown.map((line) => `[${line.time}] [${line.level}] ${line.text}`).join('\n'),
    );

  const color = (value: string) =>
    value === 'ERROR' || value === 'FATAL'
      ? 'text-red-500'
      : value === 'WARN'
        ? 'text-amber-500'
        : '';
</script>

<section class="flex h-full flex-col gap-3 p-6">
  <div class="flex flex-wrap items-center gap-3">
    <button class="button" onclick={() => (app.page = 'instances')}>←</button>
    <h1 class="mr-auto text-2xl font-bold">{t('logs.title', { name: name ?? '' })}</h1>
    <input
      class="field"
      bind:value={search}
      placeholder={t('logs.search')}
      aria-label={t('logs.search')}
    />
    <select class="field" bind:value={level} aria-label={t('logs.level')}>
      <option value="">{t('logs.allLevels')}</option>
      {#each ['INFO', 'WARN', 'ERROR', 'FATAL'] as value (value)}
        <option {value}>{value}</option>
      {/each}
    </select>
    <label><input type="checkbox" bind:checked={follow} /> {t('logs.follow')}</label>
    <button class="button" onclick={copy}>{t('logs.copy')}</button>
  </div>
  <div bind:this={list} class="card flex-1 overflow-auto font-mono text-xs select-text">
    {#each shown as line, index (index)}
      <div class="whitespace-pre-wrap [content-visibility:auto] {color(line.level)}">
        [{line.time}] [{line.level}] {line.text}
      </div>
    {:else}
      <p class="text-(--muted)">{t('logs.empty')}</p>
    {/each}
  </div>
</section>
