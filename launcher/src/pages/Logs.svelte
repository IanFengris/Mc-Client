<script lang="ts">
  import Button from '../components/ui/Button.svelte';
  import Card from '../components/ui/Card.svelte';
  import IconButton from '../components/ui/IconButton.svelte';
  import Select from '../components/ui/Select.svelte';
  import TextField from '../components/ui/TextField.svelte';
  import Toggle from '../components/ui/Toggle.svelte';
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
      ? 'text-(--danger)'
      : value === 'WARN'
        ? 'text-amber-500'
        : '';
</script>

<section class="flex h-full flex-col gap-3 p-6">
  <div class="flex flex-wrap items-center gap-3">
    <IconButton icon="back" label={t('nav.instances')} onclick={() => (app.page = 'instances')} />
    <h1 class="mr-auto text-2xl">{t('logs.title', { name: name ?? '' })}</h1>
    <div class="w-48">
      <TextField
        type="search"
        bind:value={search}
        placeholder={t('logs.search')}
        aria-label={t('logs.search')}
      />
    </div>
    <Select
      aria-label={t('logs.level')}
      bind:value={level}
      options={[
        { value: '', label: t('logs.allLevels') },
        ...['INFO', 'WARN', 'ERROR', 'FATAL'].map((value) => ({ value, label: value })),
      ]}
    />
    <Toggle label={t('logs.follow')} bind:checked={follow} />
    <Button icon="copy" onclick={copy}>{t('logs.copy')}</Button>
  </div>
  <Card class="min-h-0 flex-1">
    <div bind:this={list} class="flex-1 overflow-auto font-mono text-xs select-text">
      {#each shown as line, index (index)}
        <div class="whitespace-pre-wrap [content-visibility:auto] {color(line.level)}">
          [{line.time}] [{line.level}] {line.text}
        </div>
      {:else}
        <p class="text-(--muted)">{t('logs.empty')}</p>
      {/each}
    </div>
  </Card>
</section>
