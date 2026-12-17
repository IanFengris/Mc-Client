<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { backgroundStyle } from '../lib/stores.svelte';
</script>

<section class="flex h-full flex-col items-center justify-center gap-4" style={backgroundStyle()}>
  <p class="card">{t('home.noInstance')}</p>
  <button
    class="rounded-xl bg-(--accent) px-16 py-4 text-2xl font-bold text-white disabled:opacity-50"
    disabled
  >
    {t('home.play')}
  </button>
</section>
