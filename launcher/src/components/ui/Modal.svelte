<!-- A dialog over the page. The native <dialog> blocks the page behind it and closes on Esc. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    open = $bindable(false),
    title,
    children,
    actions,
  }: { open?: boolean; title: string; children: Snippet; actions?: Snippet } = $props();

  let dialog: HTMLDialogElement;

  $effect(() => {
    if (open && !dialog.open) dialog.showModal();
    else if (!open && dialog.open) dialog.close();
  });

  /** Wraps Tab around: the native dialog would let the focus leave the page in between. */
  function trapFocus(event: KeyboardEvent) {
    if (event.key !== 'Tab') return;
    const focusable = [
      ...dialog.querySelectorAll<HTMLElement>(
        'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]',
      ),
    ].filter((element) => element.tabIndex >= 0);
    const [first, last] = [focusable[0], focusable[focusable.length - 1]];
    if (document.activeElement !== (event.shiftKey ? first : last)) return;
    event.preventDefault();
    (event.shiftKey ? last : first)?.focus();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<dialog bind:this={dialog} aria-label={title} onclose={() => (open = false)} onkeydown={trapFocus}>
  {#if open}
    <h2>{title}</h2>
    <div class="body">{@render children()}</div>
    {#if actions}<div class="actions">{@render actions()}</div>{/if}
  {/if}
</dialog>

<style>
  dialog {
    margin: auto;
    width: min(32rem, calc(100vw - 2rem));
    max-height: 90vh;
    overflow: auto;
    padding: 1.25rem;
    border: 1px solid var(--border-2);
    border-radius: 22px;
    background: var(--modal-bg);
    color: var(--text);
    box-shadow: var(--shadow);
  }

  dialog[open] {
    animation: zoom 0.2s var(--ease);
  }

  dialog::backdrop {
    background: color-mix(in srgb, var(--s-floor) 65%, transparent);
    backdrop-filter: blur(3px);
  }

  .body {
    margin-top: 0.75rem;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
    margin-top: 1.25rem;
  }

  @keyframes zoom {
    from {
      opacity: 0;
      transform: translateY(4px) scale(0.98);
    }
  }

  h2 {
    text-transform: uppercase;
    letter-spacing: 0.14em;
    font-size: 0.85rem;
    font-weight: 800;
  }
</style>
