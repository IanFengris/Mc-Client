<!-- A square button that shows only an icon. `label` is read aloud and shown as a tooltip. -->
<script lang="ts">
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Icon, { type IconName } from './Icon.svelte';

  let { icon, label, ...rest }: HTMLButtonAttributes & { icon: IconName; label: string } = $props();
</script>

<button
  type="button"
  title={label}
  {...rest}
  aria-label={label}
  class={['icon-button', rest.class]}
>
  <Icon name={icon} />
</button>

<style>
  .icon-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 34px;
    height: 34px;
    border-radius: 10px;
    color: var(--muted);
    cursor: pointer;
    transition:
      background-color 0.15s var(--ease),
      color 0.15s var(--ease);
  }

  .icon-button:hover:not(:disabled) {
    background: color-mix(in srgb, var(--accent) 14%, transparent);
    color: var(--text);
  }

  .icon-button:disabled {
    opacity: 0.55;
    cursor: default;
  }
</style>
