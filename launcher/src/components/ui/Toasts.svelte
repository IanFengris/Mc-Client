<!-- Shows the messages of toast.svelte.ts. Mounted once, in App.svelte. -->
<script lang="ts">
  import { toasts } from './toast.svelte';
</script>

<div class="stack" aria-live="polite">
  {#each toasts as entry (entry.id)}
    <div class="toast {entry.kind}" role={entry.kind === 'error' ? 'alert' : 'status'}>
      {entry.message}
    </div>
  {/each}
</div>

<style>
  .stack {
    position: fixed;
    z-index: 50;
    bottom: 16px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    width: max-content;
    max-width: calc(100vw - 24px);
    pointer-events: none;
  }

  .toast {
    padding: 10px 16px;
    border: 1px solid var(--border-2);
    border-radius: 14px;
    background: var(--modal-bg);
    box-shadow: var(--shadow);
    animation: rise 0.2s var(--ease);
  }

  .success {
    border-color: var(--accent);
  }

  .error {
    border-color: var(--danger);
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
</style>
