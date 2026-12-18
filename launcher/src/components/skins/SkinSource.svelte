<!-- Where a new skin comes from: a text field, or a PNG dropped or chosen. -->
<script lang="ts">
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { open } from '@tauri-apps/plugin-dialog';
  import { onMount } from 'svelte';
  import { t } from '../../lib/i18n.svelte';
  import Button from '../ui/Button.svelte';
  import Icon from '../ui/Icon.svelte';
  import Spinner from '../ui/Spinner.svelte';
  import TextField from '../ui/TextField.svelte';

  let { busy, onload }: { busy: boolean; onload: (input: string) => void } = $props();

  let input = $state('');
  let hovering = $state(false);

  // The window takes file drops itself and only tells us the paths, so HTML drop events never fire.
  onMount(() => {
    const unlisten = getCurrentWebview().onDragDropEvent(({ payload }) => {
      hovering = payload.type === 'enter' || payload.type === 'over';
      if (payload.type === 'drop' && payload.paths[0]) onload(payload.paths[0]);
    });
    return () => void unlisten.then((stop) => stop());
  });

  async function choose() {
    const path = await open({ filters: [{ name: t('skins.png'), extensions: ['png'] }] });
    if (path) onload(path);
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (input.trim()) onload(input);
  }
</script>

<form class="flex items-end gap-2" onsubmit={submit}>
  <div class="flex-1">
    <TextField label={t('skins.source')} bind:value={input} />
  </div>
  <Button type="submit" disabled={busy || !input.trim()}>{t('skins.load')}</Button>
  {#if busy}<Spinner />{/if}
</form>
<p class="my-2 text-center text-(--muted)">{t('skins.or')}</p>
<button type="button" class={['drop', { hovering }]} disabled={busy} onclick={choose}>
  <Icon name="upload" size={28} />
  {t('skins.drop')}
</button>

<style>
  .drop {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 1.25rem;
    border: 2px dashed var(--border-2);
    border-radius: 16px;
    color: var(--muted);
    cursor: pointer;
  }

  .drop:hover,
  .drop.hovering {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    color: var(--text);
  }
</style>
