<!-- A grid of small previews, one per colour palette. -->
<script lang="ts">
  import { t } from '../../lib/i18n.svelte';
  import { PALETTE_NAMES, paletteVars } from '../../lib/theme';

  let { selected, onchange }: { selected: string; onchange: (name: string) => void } = $props();

  const style = (name: string) =>
    paletteVars(name)
      .map(([key, value]) => `${key}: ${value}`)
      .join(';');
</script>

<div class="grid" role="group" aria-label={t('settings.style')}>
  {#each PALETTE_NAMES as name (name)}
    <button type="button" aria-pressed={selected === name} onclick={() => onchange(name)}>
      <span class="preview" style={style(name)} aria-hidden="true"><i></i><i></i><b></b></span>
      {t(`palette.${name}`)}
    </button>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(96px, 1fr));
    gap: 10px;
  }

  button {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px 6px 8px;
    border: 1px solid var(--border-2);
    border-radius: 14px;
    background: var(--glass);
    font-size: 0.8rem;
    font-weight: 650;
    text-align: center;
    cursor: pointer;
    transition:
      border-color 0.15s var(--ease),
      transform 0.15s var(--ease),
      box-shadow 0.2s var(--ease);
  }

  button:hover {
    border-color: color-mix(in srgb, var(--accent) 55%, var(--border-2));
    transform: translateY(-1px);
  }

  button[aria-pressed='true'] {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px color-mix(in srgb, var(--accent) 40%, transparent);
  }

  /* A miniature of the launcher: sky, two cards and an accent button. */
  .preview {
    position: relative;
    height: 46px;
    border-radius: 9px;
    overflow: hidden;
    background: linear-gradient(var(--s-top), var(--s-deep) 70%, var(--s-floor));
  }

  i {
    position: absolute;
    top: 9px;
    bottom: 9px;
    left: 9%;
    width: 22%;
    border-radius: 5px;
    border: 1px solid color-mix(in srgb, var(--s-hi) 25%, transparent);
    background: color-mix(in srgb, var(--s-card) 90%, transparent);
  }

  i:nth-child(2) {
    left: 39%;
    bottom: 18px;
  }

  b {
    position: absolute;
    right: 8%;
    bottom: 8px;
    width: 22%;
    height: 9px;
    border-radius: 4px;
    background: linear-gradient(
      135deg,
      color-mix(in srgb, var(--s-accent) 70%, #fff),
      var(--s-accent)
    );
  }
</style>
