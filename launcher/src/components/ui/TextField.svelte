<!-- A one-line input (text, number, search…). With `label` it shows the label on top. -->
<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  let {
    value = $bindable(''),
    label,
    onchange,
    ...rest
  }: Omit<HTMLInputAttributes, 'value' | 'onchange'> & {
    value?: string | number;
    label?: string;
    /** Runs when the user leaves the field or presses Enter. */
    onchange?: (value: string) => void;
  } = $props();
</script>

{#snippet control()}
  <input
    type="text"
    {...rest}
    {value}
    oninput={(event) => (value = event.currentTarget.value)}
    onchange={(event) => onchange?.(event.currentTarget.value)}
  />
{/snippet}

{#if label}
  <label>
    <span>{label}</span>
    {@render control()}
  </label>
{:else}
  {@render control()}
{/if}

<style>
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  input {
    width: 100%;
    min-height: 34px;
    padding: 6px 12px;
    border: 1px solid var(--border-2);
    border-radius: 12px;
    background: var(--glass);
    color: var(--text);
  }

  input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 25%, transparent);
  }
</style>
