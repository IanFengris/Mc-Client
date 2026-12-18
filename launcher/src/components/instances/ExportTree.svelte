<!-- Checkboxes for the folders and files of an instance. -->
<script lang="ts">
  import { SvelteSet } from 'svelte/reactivity';
  import type { ExportEntry } from '../../lib/types';
  import ExportTree from './ExportTree.svelte';

  let {
    entries,
    excluded,
    disabled = false,
  }: {
    entries: ExportEntry[];
    /** Paths that are left out; ticking and unticking changes this set. */
    excluded: SvelteSet<string>;
    /** True below an unticked folder. */
    disabled?: boolean;
  } = $props();

  const set = (path: string, ticked: boolean) =>
    ticked ? excluded.delete(path) : excluded.add(path);
</script>

<ul>
  {#each entries as entry (entry.path)}
    {@const out = disabled || excluded.has(entry.path)}
    <li>
      <label class="flex items-center gap-2 py-0.5">
        <input
          type="checkbox"
          class="accent-(--accent)"
          checked={!out}
          {disabled}
          onchange={(event) => set(entry.path, event.currentTarget.checked)}
        />
        {entry.name}{entry.dir ? '/' : ''}
      </label>
      {#if entry.children.length}
        <details class="ml-6">
          <summary class="cursor-pointer text-xs text-(--muted)">{entry.children.length}</summary>
          <ExportTree entries={entry.children} {excluded} disabled={out} />
        </details>
      {/if}
    </li>
  {/each}
</ul>
