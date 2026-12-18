<!-- The push button. `primary` is the glossy accent button with a shine sweep. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Icon, { type IconName } from './Icon.svelte';

  let {
    variant = 'default',
    icon,
    large = false,
    children,
    ...rest
  }: HTMLButtonAttributes & {
    variant?: 'default' | 'primary' | 'ghost' | 'danger';
    icon?: IconName;
    /** The big call to action, e.g. PLAY on the home page. */
    large?: boolean;
    children: Snippet;
  } = $props();
</script>

<button type="button" {...rest} class={['button-ui', variant, { large }, rest.class]}>
  {#if icon}<Icon name={icon} size={16} />{/if}
  {@render children()}
</button>

<style>
  .button-ui {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 34px;
    padding: 6px 14px;
    border: 1px solid var(--border-2);
    border-radius: 12px;
    background: var(--glass);
    color: var(--text);
    font-weight: 650;
    cursor: pointer;
    transition:
      background-color 0.15s var(--ease),
      border-color 0.15s var(--ease),
      box-shadow 0.2s var(--ease),
      transform 0.15s var(--ease),
      filter 0.15s var(--ease);
  }

  .button-ui:hover:not(:disabled) {
    background: var(--surface-2);
    border-color: color-mix(in srgb, var(--accent) 45%, var(--border-2));
  }

  .button-ui:active:not(:disabled) {
    transform: scale(0.97);
  }

  .button-ui:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .button-ui.ghost {
    background: transparent;
    border-color: transparent;
  }

  .button-ui.ghost:hover:not(:disabled) {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }

  .button-ui.danger {
    color: var(--danger);
    border-color: color-mix(in srgb, var(--danger) 55%, transparent);
  }

  .button-ui.danger:hover:not(:disabled) {
    background: var(--danger);
    border-color: var(--danger);
    color: #fff;
  }

  .button-ui.primary {
    position: relative;
    overflow: hidden;
    isolation: isolate;
    border: 0;
    color: var(--accent-text);
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    text-shadow: 0 1px 1px rgb(0 0 0 / 0.26);
    --primary-bg: linear-gradient(
      135deg,
      color-mix(in srgb, var(--accent) 70%, #fff),
      var(--accent) 50%,
      color-mix(in srgb, var(--accent) 70%, var(--s-floor))
    );
    background: var(--primary-bg);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.5),
      inset 0 -3px 0 rgb(0 0 0 / 0.22),
      0 10px 26px -12px var(--accent);
  }

  /* The light streak that sweeps across on hover. */
  .button-ui.primary::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    pointer-events: none;
    background: linear-gradient(
      110deg,
      transparent 30%,
      rgb(255 255 255 / 0.45) 50%,
      transparent 70%
    );
    transform: translateX(-120%);
    transition: transform 0.7s ease;
  }

  .button-ui.primary:hover:not(:disabled)::before {
    transform: translateX(120%);
  }

  .button-ui.primary:hover:not(:disabled) {
    /* Beats the generic hover background, which would turn the button dark. */
    background: var(--primary-bg);
    transform: translateY(-2px);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.6),
      inset 0 -3px 0 rgb(0 0 0 / 0.22),
      0 12px 28px -8px color-mix(in srgb, var(--accent) 65%, #fff);
  }

  .button-ui.primary:active:not(:disabled) {
    transform: scale(0.97);
  }

  .button-ui.large {
    min-width: 16rem;
    padding: 14px 48px;
    border-radius: 18px;
    font-size: 1.5rem;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.1em;
  }
</style>
