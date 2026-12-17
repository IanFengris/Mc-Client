<!-- A turning ring shown while something loads. -->
<script lang="ts">
  import { t } from '../../lib/i18n.svelte';

  let { size = 24, label = t('ui.loading') }: { size?: number; label?: string } = $props();
</script>

<span role="status" aria-label={label} style="width: {size}px; height: {size}px"></span>

<style>
  span {
    display: inline-block;
    flex-shrink: 0;
    border: 3px solid color-mix(in srgb, var(--accent) 25%, transparent);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
