<!-- A small label such as a loader name or a count. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
</script>

<span>{@render children()}</span>

<style>
  span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    border-radius: 8px;
    background: color-mix(in srgb, var(--hi) 12%, transparent);
    color: var(--hi);
    font-size: 0.75rem;
    font-weight: 700;
  }
</style>
