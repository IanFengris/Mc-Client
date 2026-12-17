/** Shared helpers for browsing and managing content. */
import * as api from './api';
import type { ContentKind, ContentSource, Instance } from './types';

export const KINDS: ContentKind[] = ['mod', 'resourcepack', 'shader', 'datapack'];

/** Modrinth slugs of well-known performance mods per loader. */
const OPTIMIZATION: Record<string, string[]> = {
  fabric: [
    'sodium',
    'lithium',
    'ferrite-core',
    'modernfix',
    'immediatelyfast',
    'entityculling',
    'dynamic-fps',
  ],
  quilt: [
    'sodium',
    'lithium',
    'ferrite-core',
    'modernfix',
    'immediatelyfast',
    'entityculling',
    'dynamic-fps',
  ],
  forge: ['ferrite-core', 'modernfix', 'entityculling', 'embeddium'],
};

export const hasOptimization = (instance: Instance) => instance.loader.type in OPTIMIZATION;

/** Installs every preset mod that exists for this instance. Returns the ones that don't. */
export async function installOptimization(instance: Instance): Promise<string[]> {
  const skipped: string[] = [];
  for (const slug of OPTIMIZATION[instance.loader.type] ?? []) {
    try {
      await api.installContent(instance.id, 'modrinth' as ContentSource, 'mod', slug, null);
    } catch {
      skipped.push(slug);
    }
  }
  return skipped;
}
