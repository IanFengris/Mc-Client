/** Short messages that disappear on their own. `Toasts.svelte` shows them. */

type ToastKind = 'info' | 'success' | 'error';

/** How long a toast stays. Errors stay longer so they can be read. */
const DURATION_MS = { info: 3500, success: 3500, error: 7000 };

export const toasts = $state<{ id: number; message: string; kind: ToastKind }[]>([]);

let nextId = 0;

/** Shows a message at the bottom of the window. */
export function toast(message: string, kind: ToastKind = 'info') {
  const id = nextId++;
  toasts.push({ id, message, kind });
  const remove = () => {
    const at = toasts.findIndex((entry) => entry.id === id);
    toasts.splice(at, 1);
  };
  setTimeout(remove, DURATION_MS[kind]);
}
