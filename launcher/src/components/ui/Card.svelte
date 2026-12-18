<!-- A glassy box with an optional uppercase title. `row` lays the content out in a line with less
     padding (list entries), `lift` makes it rise on hover. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';

  let {
    title,
    row = false,
    lift = false,
    class: className = '',
    children,
    ...rest
  }: HTMLAttributes<HTMLDivElement> & {
    title?: string;
    row?: boolean;
    lift?: boolean;
    class?: string;
    children: Snippet;
  } = $props();
</script>

<div {...rest} class={['card-ui', { row, lift }, className]}>
  {#if title}<h2>{title}</h2>{/if}
  {@render children()}
</div>

<style>
  .card-ui {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    padding: 1.25rem;
    border: 1px solid var(--border);
    border-radius: 18px;
    background: var(--list-bg);
    backdrop-filter: blur(8px);
  }

  .row {
    flex-direction: row;
    align-items: center;
    padding: 0.75rem;
  }

  .lift {
    transition:
      transform 0.2s var(--ease),
      border-color 0.2s var(--ease),
      box-shadow 0.2s var(--ease);
  }

  .lift:hover {
    transform: translateY(-3px);
    border-color: color-mix(in srgb, var(--accent) 45%, var(--border-2));
    box-shadow: var(--shadow);
  }

  h2 {
    text-transform: uppercase;
    letter-spacing: 0.14em;
    font-size: 0.85rem;
    font-weight: 800;
  }
</style>
