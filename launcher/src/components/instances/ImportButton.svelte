<!-- The Import button. While it is on screen, archives can also be dropped onto the window. -->
<script lang="ts">
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { open } from '@tauri-apps/plugin-dialog';
  import { onMount } from 'svelte';
  import { t } from '../../lib/i18n.svelte';
  import Button from '../ui/Button.svelte';
  import { ARCHIVES, importArchive, importing } from './import.svelte';

  const isArchive = (path: string) =>
    ARCHIVES.some((ending) => path.toLowerCase().endsWith(`.${ending}`));

  onMount(() => {
    const unlisten = getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type !== 'drop') return;
      const path = event.payload.paths.find(isArchive);
      if (path) importArchive(path);
    });
    return () => void unlisten.then((stop) => stop());
  });

  async function choose() {
    const path = await open({ filters: [{ name: t('import.filter'), extensions: ARCHIVES }] });
    if (path) await importArchive(path);
  }
</script>

<Button icon="download" disabled={importing.progress !== null} onclick={choose}>
  {t('import.button')}
</Button>
