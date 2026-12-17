<!-- "Match style" swatch plus a custom accent colour. -->
<script lang="ts">
  import { t } from '../../lib/i18n.svelte';

  let { accent, onchange }: { accent: string | null; onchange: (accent: string | null) => void } =
    $props();

  /** Where the colour input starts while no custom colour is set. */
  const START_COLOR = '#7c5cfe';
</script>

<div class="row">
  <span>{t('settings.accent')}</span>
  <button type="button" aria-pressed={accent === null} onclick={() => onchange(null)}>
    <span class="swatch" aria-hidden="true"></span>
    {t('settings.accentMatch')}
  </button>
  <label class={{ selected: accent !== null }}>
    <input
      type="color"
      value={accent ?? START_COLOR}
      onchange={(event) => onchange(event.currentTarget.value)}
    />
    {t('settings.accentCustom')}
  </label>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .row > span {
    margin-right: auto;
  }

  button,
  label {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 4px 12px 4px 6px;
    border: 1px solid var(--border-2);
    border-radius: 12px;
    background: var(--glass);
    cursor: pointer;
  }

  button[aria-pressed='true'],
  .selected {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px color-mix(in srgb, var(--accent) 40%, transparent);
  }

  .swatch,
  input {
    width: 24px;
    height: 24px;
    border-radius: 50%;
  }

  .swatch {
    background: var(--style-accent);
  }

  input {
    padding: 0;
    cursor: pointer;
  }

  input::-webkit-color-swatch-wrapper {
    padding: 0;
  }

  input::-webkit-color-swatch {
    border: 0;
    border-radius: 50%;
  }
</style>
