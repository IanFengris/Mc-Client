<!-- A text input (text, number, search…); with `rows` a multi-line one. With `label` it shows the
     label on top. A `type="number"` field gives a number, or null when empty. -->
<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  let {
    value = $bindable(''),
    label,
    rows,
    wrap,
    onchange,
    ...rest
  }: Omit<HTMLInputAttributes, 'value' | 'onchange'> & {
    value?: string | number | null;
    label?: string;
    rows?: number;
    wrap?: 'soft' | 'off';
    /** Runs when the user leaves the field or presses Enter. */
    onchange?: (value: string) => void;
  } = $props();

  const changed = (event: Event & { currentTarget: HTMLInputElement | HTMLTextAreaElement }) =>
    onchange?.(event.currentTarget.value);
</script>

{#snippet control()}
  {#if rows}
    <textarea
      {rows}
      {wrap}
      placeholder={rest.placeholder}
      aria-label={rest['aria-label']}
      bind:value
      onchange={changed}></textarea>
  {:else if rest.type === 'number'}
    <!-- Its own element: only a fixed type="number" lets Svelte keep the value a number. -->
    <input {...rest} type="number" bind:value onchange={changed} />
  {:else}
    <input
      type="text"
      {...rest}
      {value}
      oninput={(event) => (value = event.currentTarget.value)}
      onchange={changed}
    />
  {/if}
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

  input,
  textarea {
    width: 100%;
    min-height: 34px;
    padding: 6px 12px;
    border: 1px solid var(--border-2);
    border-radius: 12px;
    background: var(--glass);
    color: var(--text);
  }

  textarea {
    font-family: ui-monospace, Consolas, monospace;
    font-size: 0.75rem;
  }

  input:focus,
  textarea:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 25%, transparent);
  }
</style>
