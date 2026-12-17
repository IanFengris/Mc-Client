<!-- What a page shows when there is nothing yet. Children are the action buttons. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon, { type IconName } from './Icon.svelte';

  let {
    icon,
    title,
    text,
    children,
  }: { icon?: IconName; title: string; text?: string; children?: Snippet } = $props();
</script>

<div>
  {#if icon}<Icon name={icon} size={40} />{/if}
  <h2>{title}</h2>
  {#if text}<p>{text}</p>{/if}
  {@render children?.()}
</div>

<style>
  div {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.75rem;
    padding: 2.5rem 1rem;
    text-align: center;
    color: var(--muted);
  }

  h2 {
    color: var(--text);
    text-transform: uppercase;
    letter-spacing: 0.14em;
    font-size: 0.85rem;
    font-weight: 800;
  }
</style>
