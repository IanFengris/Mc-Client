<!-- A row of tabs. Arrow keys move between them; the page shows the content for `selected`. -->
<script lang="ts">
  let {
    tabs,
    selected = $bindable(),
    label,
  }: { tabs: { id: string; label: string }[]; selected?: string; label: string } = $props();

  function move(event: KeyboardEvent) {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const at = tabs.findIndex((tab) => tab.id === selected);
    const next = (at + step + tabs.length) % tabs.length;
    selected = tabs[next].id;
    (event.currentTarget as HTMLElement).parentElement?.querySelectorAll('button')[next].focus();
  }
</script>

<div role="tablist" aria-label={label}>
  {#each tabs as tab (tab.id)}
    <button
      type="button"
      role="tab"
      aria-selected={selected === tab.id}
      tabindex={selected === tab.id ? 0 : -1}
      onclick={() => (selected = tab.id)}
      onkeydown={move}
    >
      {tab.label}
    </button>
  {/each}
</div>

<style>
  div {
    display: inline-flex;
    gap: 4px;
    padding: 4px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--glass);
  }

  button {
    padding: 5px 14px;
    border-radius: 10px;
    color: var(--muted);
    font-weight: 650;
    cursor: pointer;
  }

  button:hover {
    color: var(--text);
  }

  button[aria-selected='true'] {
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--text);
  }
</style>
