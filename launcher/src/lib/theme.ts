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

/** Sets `data-theme`, the palette variables and a custom accent on `:root`. */
export function applyTheme({ theme, style, accent }: Look) {
  const root = document.documentElement;
  root.dataset.theme = theme;
  for (const [name, value] of paletteVars(style)) root.style.setProperty(name, value);
  // Without a custom accent, theme.css takes the palette's accent.
  if (accent) root.style.setProperty('--accent', accent);
  else root.style.removeProperty('--accent');
}
