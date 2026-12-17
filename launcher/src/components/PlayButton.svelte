<script lang="ts">
  import { games, isActive, play, stop } from '../lib/games.svelte';
  import { t } from '../lib/i18n.svelte';
  import type { Instance } from '../lib/types';

  let { instance, large = false }: { instance: Instance; large?: boolean } = $props();

  const active = $derived(isActive(instance.id));
  const status = $derived(games.status[instance.id]);
</script>

<div class="flex flex-col items-center gap-1">
  <button
    class="cursor-pointer rounded-xl font-bold disabled:opacity-50 {large
      ? 'px-16 py-4 text-2xl'
      : 'px-4 py-1.5'} {active ? 'bg-red-600 text-white' : 'bg-(--accent) text-(--accent-text)'}"
    disabled={instance.kind === 'rust'}
    onclick={() => (active ? stop(instance.id) : play(instance.id))}
  >
    {t(active ? 'game.stop' : 'home.play')}
  </button>
  {#if instance.kind === 'rust'}
    <span class="text-xs text-(--muted)">{t('game.rustSoon')}</span>
  {:else if active && status.state === 'preparing'}
    <span class="text-xs" role="status">
      {t(`game.stage.${status.stage || 'account'}`)}
      {#if status.total > 0}{status.done}/{status.total}{/if}
    </span>
  {/if}
</div>
