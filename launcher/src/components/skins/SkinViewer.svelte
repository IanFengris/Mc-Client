<!-- The turning, walking 3D player. Drag to rotate. -->
<script lang="ts">
  import { SkinViewer, WalkingAnimation } from 'skinview3d';
  import { onMount } from 'svelte';
  import { t } from '../../lib/i18n.svelte';
  import type { SkinVariant } from '../../lib/types';
  import { face, modelOf } from './render';

  let {
    image,
    variant,
    cape = null,
    width = 220,
    height = 300,
  }: {
    image: string;
    variant: SkinVariant;
    cape?: string | null;
    width?: number;
    height?: number;
  } = $props();

  let canvas: HTMLCanvasElement;
  let viewer = $state.raw<SkinViewer>();
  let failed = $state(false);

  onMount(() => {
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    try {
      const created = new SkinViewer({ canvas, width, height });
      if (!still) {
        created.animation = new WalkingAnimation();
        created.animation.speed = 0.5;
      }
      created.autoRotate = !still;
      created.autoRotateSpeed = 0.5;
      created.controls.enableZoom = false;
      created.controls.addEventListener('start', () => (created.autoRotate = false));
      created.controls.addEventListener('end', () => (created.autoRotate = !still));
      viewer = created;
    } catch {
      failed = true;
    }
    return () => {
      viewer?.dispose();
      // dispose() keeps the WebGL context, and the browser only allows a few.
      viewer?.renderer.forceContextLoss();
    };
  });

  $effect(() => {
    viewer?.loadSkin(image, { model: modelOf(variant) }).catch(() => (failed = true));
  });

  $effect(() => {
    if (!cape) viewer?.loadCape(null);
    // A broken cape only means no cape on the preview.
    else viewer?.loadCape(cape).catch(() => viewer?.loadCape(null));
  });
</script>

<canvas bind:this={canvas} hidden={failed} aria-label={t('skins.preview')}></canvas>
{#if failed}
  {#await face(image) then picture}
    <img src={picture} alt={t('skins.preview')} {width} />
  {/await}
{/if}

<style>
  canvas {
    cursor: grab;
    touch-action: none;
  }
</style>
