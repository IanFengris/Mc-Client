# components/browse

Parts of the Browse page (`pages/Browse.svelte`), which owns the state and does the searching.

- `Filters.svelte`: search field, sort, category chips, the "only compatible" switch and, when it
  is off, the Minecraft version and loader choice. Edits the `filters` object it is bound to.
- `ResultCard.svelte`: one search result with its Website and Install buttons. Install is disabled
  when the result cannot run on the selected instance (the backend refuses it anyway).

The sort stays `null` (automatic: downloads while the search is empty, relevance once the user types)
until the user picks one.
