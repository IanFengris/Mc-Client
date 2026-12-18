/** Which screenshots the Screenshots page shows. */
import { app } from './stores.svelte';

/** An empty `instanceId` means all instances. */
export const screenshotFilter = $state({ instanceId: '' });

/** Opens the Screenshots page filtered to one instance. */
export function openScreenshots(instanceId: string) {
  screenshotFilter.instanceId = instanceId;
  app.page = 'screenshots';
}
