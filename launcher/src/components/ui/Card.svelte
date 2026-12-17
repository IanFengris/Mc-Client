<!-- A glassy box with an optional uppercase title. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    class: className = '',
    children,
  }: { title?: string; class?: string; children: Snippet } = $props();
</script>

<div class="card-ui {className}">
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

  h2 {
    text-transform: uppercase;
    letter-spacing: 0.14em;
    font-size: 0.85rem;
    font-weight: 800;
  }
</style>
