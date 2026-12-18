<!-- A dropdown (a list with `size`). With `label` it shows the label on the left, otherwise pass
     `aria-label`. -->
<script lang="ts">
  import type { HTMLSelectAttributes } from 'svelte/elements';

  let {
    value = $bindable(''),
    options,
    label,
    onchange,
    ...rest
  }: Omit<HTMLSelectAttributes, 'value' | 'onchange'> & {
    value?: string;
    options: { value: string; label: string; disabled?: boolean }[];
    label?: string;
    onchange?: (value: string) => void;
  } = $props();
</script>

{#snippet control()}
  <select {...rest} bind:value onchange={() => onchange?.(value)}>
    {#each options as option (option.value)}
      <option value={option.value} disabled={option.disabled}>{option.label}</option>
    {/each}
  </select>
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
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
  }

  select {
    min-height: 34px;
    min-width: 9rem;
    padding: 6px 12px;
    border: 1px solid var(--border-2);
    border-radius: 12px;
    background: var(--glass);
    color: var(--text);
    cursor: pointer;
  }

  select:hover {
    border-color: color-mix(in srgb, var(--accent) 55%, var(--border-2));
  }

  option {
    background: var(--surface);
    color: var(--text);
  }

  /* With `size` it is an always-open list. */
  select[size] {
    appearance: auto;
    padding: 4px;
    background: var(--surface);
  }

  select[size] option {
    padding: 4px 8px;
  }

  /* Edge (the Windows webview) can also style the opened list. Others keep the system list. */
  @supports (appearance: base-select) {
    select,
    select::picker(select) {
      appearance: base-select;
    }

    select::picker(select) {
      margin-top: 6px;
      padding: 6px;
      min-width: anchor-size(width);
      border: 1px solid var(--border-2);
      border-radius: 14px;
      background: var(--modal-bg);
      color: var(--text);
      box-shadow: var(--shadow);
    }

    select::picker-icon {
      color: var(--muted);
      margin-left: auto;
    }

    option {
      display: flex;
      align-items: center;
      gap: 8px;
      padding: 8px 12px;
      border-radius: 9px;
      background: transparent;
      cursor: pointer;
    }

    option:hover,
    option:focus-visible {
      background: color-mix(in srgb, var(--accent) 16%, transparent);
      outline: none;
    }

    option:checked {
      background: color-mix(in srgb, var(--accent) 26%, transparent);
      font-weight: 750;
    }

    option::checkmark {
      order: 1;
      margin-left: auto;
      color: var(--accent);
    }
  }
</style>
