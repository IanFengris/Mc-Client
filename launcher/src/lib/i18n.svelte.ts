/** Tiny translation helper. English is the fallback for missing keys. */
import de from '../i18n/de.json';
import en from '../i18n/en.json';
import { app } from './stores.svelte';

export const LANGUAGES: Record<string, Record<string, string>> = { en, de };

export function t(key: string, vars: Record<string, string | number> = {}): string {
  const dictionary = LANGUAGES[app.settings?.language ?? 'en'];
  const text = dictionary?.[key] ?? LANGUAGES.en[key] ?? key;
  return text.replace(/\{(\w+)\}/g, (match, name) => String(vars[name] ?? match));
}
