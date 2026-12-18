<!-- A right-click menu. Call `show(event)`. The native popover closes it on outside click and Esc. -->
<script lang="ts" module>
  import type { IconName } from './Icon.svelte';

  export interface MenuItem {
    label: string;
    icon?: IconName;
    danger?: boolean;
    disabled?: boolean;
    onclick: () => void;
  }
</script>

<script lang="ts">
  import { tick } from 'svelte';
  import Icon from './Icon.svelte';

  let { items }: { items: MenuItem[] } = $props();

  let menu: HTMLDivElement;

  const enabled = () => [...menu.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];

  /** Opens the menu at the cursor, kept inside the window. */
  export async function show(event: MouseEvent) {
    event.preventDefault();
    // A "click" from the keyboard has no position, so the menu opens below the button.
    const keyboard = event.clientX === 0 && event.clientY === 0;
    const anchor = keyboard ? (event.currentTarget as HTMLElement).getBoundingClientRect() : null;
    menu.showPopover();
    await tick();
    const left = Math.min(anchor?.left ?? event.clientX, window.innerWidth - menu.offsetWidth - 8);
    const top = Math.min(
      anchor?.bottom ?? event.clientY,
      window.innerHeight - menu.offsetHeight - 8,
    );
    menu.style.left = `${Math.max(left, 8)}px`;
    menu.style.top = `${Math.max(top, 8)}px`;
    enabled()[0]?.focus();
  }

  function move(event: KeyboardEvent) {
    const step = { ArrowUp: -1, ArrowDown: 1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const buttons = enabled();
    const at = buttons.indexOf(document.activeElement as HTMLButtonElement);
    buttons[(at + step + buttons.length) % buttons.length]?.focus();
  }

  function pick(item: MenuItem) {
    menu.hidePopover();
    item.onclick();
  }
</script>

<div bind:this={menu} popover="auto" role="menu" tabindex="-1" onkeydown={move}>
  {#each items as item (item.label)}
    <button
      type="button"
      role="menuitem"
      class={{ danger: item.danger }}
      disabled={item.disabled}
      onclick={() => pick(item)}
    >
      {#if item.icon}<Icon name={item.icon} size={16} />{/if}
      {item.label}
    </button>
  {/each}
</div>

<style>
  [popover] {
    position: fixed;
    inset: auto;
    margin: 0;
    min-width: 11rem;
    padding: 6px;
    border: 1px solid var(--border-2);
    border-radius: 16px;
    background: var(--modal-bg);
    color: var(--text);
    box-shadow: var(--shadow);
  }

  button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 10px;
    border-radius: 9px;
    text-align: left;
    cursor: pointer;
  }

  button:hover:not(:disabled),
  button:focus-visible {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    outline: none;
  }

  button:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .danger {
    color: var(--danger);
  }
</style>
