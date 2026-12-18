<!-- One inline SVG icon (24x24 line style). -->
<script lang="ts" module>
  /** SVG path data per icon name. */
  const PATHS = {
    home: 'M3 11l9-8 9 8M5 10v10h5v-6h4v6h5V10',
    boxes: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
    compass: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM16 8l-2.5 5.5L8 16l2.5-5.5z',
    shirt: 'M8 3L3 6l2 5 2-1v11h10V10l2 1 2-5-5-3a4 4 0 0 1-8 0z',
    image: 'M4 4h16v16H4zM4 17l5-5 4 4 3-3 4 4M15.5 8.5h.01',
    settings:
      'M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2',
    play: 'M7 4l13 8-13 8z',
    plus: 'M12 5v14M5 12h14',
    trash: 'M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14M10 11v6M14 11v6',
    pencil: 'M4 20l1-5L16 4l4 4L9 19zM14 6l4 4',
    folder: 'M3 6h6l2 2h10v11H3z',
    upload: 'M12 16V4M7 9l5-5 5 5M4 20h16',
    download: 'M12 4v12M7 11l5 5 5-5M4 20h16',
    refresh: 'M20 12a8 8 0 1 1-2.5-5.8M20 4v5h-5',
    check: 'M5 13l4 4L19 7',
    x: 'M6 6l12 12M18 6L6 18',
    server: 'M3 4h18v7H3zM3 13h18v7H3zM7 7.5h.01M7 16.5h.01',
    more: 'M5 12h.01M12 12h.01M19 12h.01',
    search: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM16 16l5 5',
    user: 'M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4 21a8 8 0 0 1 16 0',
    chevron: 'M6 9l6 6 6-6',
    chevronUp: 'M6 15l6-6 6 6',
    external: 'M14 4h6v6M20 4l-9 9M18 14v6H4V6h6',
    copy: 'M9 9h11v11H9zM5 15H4V4h11v1',
    rotate: 'M4 12a8 8 0 1 1 2.5 5.8M4 20v-5h5',
    file: 'M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6',
    back: 'M20 12H4M10 6l-6 6 6 6',
    discord:
      'M8 6c-2 .5-3 1-3 1-2 3-2.5 7-2 10 1.5 1 3 2 5 2l1-2c2 .7 4 .7 6 0l1 2c2 0 3.5-1 5-2 .5-3 0-7-2-10 0 0-1-.5-3-1l-.5 1a12 12 0 0 0-7 0zM9 12.5h.01M15 12.5h.01',
  } as const;

  export type IconName = keyof typeof PATHS;
</script>

<script lang="ts">
  let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={name === 'more' ? 3.5 : 2}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={PATHS[name]} />
</svg>

<style>
  svg {
    flex-shrink: 0;
  }
</style>
