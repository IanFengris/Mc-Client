/** Applies the chosen theme, palette and accent to the page. */
import palettes from '../styles/palettes.json';
import type { Settings } from './types';

type PaletteName = keyof typeof palettes;

export const PALETTE_NAMES = Object.keys(palettes) as PaletteName[];
const DEFAULT_PALETTE: PaletteName = 'night';

type Look = Pick<Settings, 'theme' | 'style' | 'accent'>;

/** Look used before the settings are loaded. */
export const DEFAULT_LOOK: Look = { theme: 'system', style: DEFAULT_PALETTE, accent: null };

/** The `--s-*` CSS variables of a palette. */
export function paletteVars(name: string): [string, string][] {
  const palette = palettes[name as PaletteName] ?? palettes[DEFAULT_PALETTE];
  return Object.entries(palette).map(([key, value]) => [`--s-${key}`, value]);
}

/** White, or `ink` where white text on `background` (#rrggbb) would be below 3:1 contrast. */
function textOn(background: string, ink: string): string {
  const [red, green, blue] = [1, 3, 5].map((at) => {
    const channel = parseInt(background.slice(at, at + 2), 16) / 255;
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  const luminance = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
  return 1.05 / (luminance + 0.05) < 3 ? ink : '#ffffff';
}

/** Sets `data-theme`, the palette variables and a custom accent on `:root`. */
export function applyTheme({ theme, style, accent }: Look) {
  const root = document.documentElement;
  root.dataset.theme = theme;
  for (const [name, value] of paletteVars(style)) root.style.setProperty(name, value);
  // Text colours for both palette accents; theme.css picks the one of the active theme.
  const palette = palettes[style as PaletteName] ?? palettes[DEFAULT_PALETTE];
  root.style.setProperty('--s-accent-text', textOn(palette.accent, palette.ink));
  root.style.setProperty('--s-accent-light-text', textOn(palette['accent-light'], palette.ink));
  // Without a custom accent, theme.css takes the palette's accent.
  if (accent) {
    root.style.setProperty('--accent', accent);
    root.style.setProperty('--accent-text', textOn(accent, palette.ink));
  } else {
    root.style.removeProperty('--accent');
    root.style.removeProperty('--accent-text');
  }
}
