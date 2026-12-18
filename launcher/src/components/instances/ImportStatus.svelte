<!-- Progress of the running import. -->
<script lang="ts">
  import { t } from '../../lib/i18n.svelte';
  import Card from '../ui/Card.svelte';
  import { importing } from './import.svelte';
</script>

{#if importing.progress}
  {@const { stage, done, total } = importing.progress}
  <div class="mb-4" role="status">
    <Card row>
      <span>{t(`import.stage.${stage}`)}</span>
      <progress
        class="flex-1 accent-(--accent)"
        aria-label={t(`import.stage.${stage}`)}
        max={total || undefined}
        value={total ? done : undefined}
      ></progress>
      {#if total}<span class="text-sm text-(--muted)">{done} / {total}</span>{/if}
    </Card>
  </div>
{/if}
