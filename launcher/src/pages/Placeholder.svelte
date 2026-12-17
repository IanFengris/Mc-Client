<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { app } from '../lib/stores.svelte';
</script>

<section class="p-6">
  <h1 class="mb-4 text-2xl font-bold">{t(`nav.${app.page}`)}</h1>
  <p class="text-(--muted)">{t('page.comingSoon')}</p>
</section>
