/** Mirrors of the Rust structs. */
export type Theme = 'system' | 'dark' | 'light';

export interface Settings {
  language: string;
  theme: Theme;
  /** Colour palette name, see styles/palettes.json. */
  style: string;
  /** Custom accent colour; null follows the palette. */
  accent: string | null;
  background_image: string | null;
  data_dir: string | null;
  default_min_mem_mb: number;
  default_max_mem_mb: number;
  selected_instance: string | null;
  discord_rpc: boolean;
  auto_update: boolean;
}

export interface SystemInfo {
  total_memory_mb: number;
  os: string;
  data_dir: string;
}

export interface AppError {
  code: string;
  message: string;
}

export interface Account {
  id: string;
  kind: 'microsoft' | 'offline';
  name: string;
  added_at: string;
}

export interface AccountList {
  accounts: Account[];
  selected: string | null;
}

export interface DeviceCode {
  user_code: string;
  verification_uri: string;
}

export const LOADERS = [
  ['vanilla', 'Vanilla'],
  ['fabric', 'Fabric'],
  ['quilt', 'Quilt'],
  ['forge', 'Forge'],
] as const;

export interface Loader {
  type: (typeof LOADERS)[number][0];
  version: string | null;
}

export interface InstanceSetup {
  name: string;
  kind: 'java' | 'rust';
  mc_version: string;
  loader: Loader;
}

export interface Instance extends InstanceSetup {
  id: string;
  created_at: string;
  last_played: string | null;
  playtime_secs: number;
  options: Options;
}

export interface GameVersion {
  id: string;
  type: 'release' | 'snapshot' | 'old_beta' | 'old_alpha';
}

export interface LoaderVersion {
  id: string;
  label: string;
  recommended: boolean;
}

/** Short text such as "Java · 1.21.4 · Fabric". */
export function describe(instance: Instance): string {
  const kind = instance.kind === 'rust' ? 'Rust (Horizon)' : 'Java';
  const loader = LOADERS.find(([id]) => id === instance.loader.type)?.[1];
  return `${kind} · ${instance.mc_version} · ${loader}`;
}

export interface Options {
  min_mem_mb: number | null;
  max_mem_mb: number | null;
  java_path: string | null;
  jvm_args: string[];
  game_args: string[];
  command_override: string[] | null;
  wrapper: string | null;
  env: Record<string, string>;
  width: number | null;
  height: number | null;
  fullscreen: boolean;
  client_mod: boolean;
}

export interface GameStatus {
  id: string;
  state: 'preparing' | 'running' | 'stopped';
  stage: string;
  done: number;
  total: number;
  error: string | null;
  exit_code: number | null;
}

export interface LogLine {
  time: string;
  level: string;
  thread: string;
  text: string;
}

export type ContentKind = 'mod' | 'resourcepack' | 'shader' | 'datapack';

export interface SearchHit {
  project_id: string;
  title: string;
  author: string;
  description: string;
  icon_url: string | null;
  downloads: number;
  page_url: string;
  /** Whether it can run on the searched instance. */
  compatible: boolean;
}

export type Sort = 'relevance' | 'downloads' | 'follows' | 'newest' | 'updated';

/** What the Browse page asks Modrinth for (field names are the backend's). */
export interface SearchFilters {
  query: string;
  categories: string[];
  sort: Sort;
  compatible_only: boolean;
  mc_version: string | null;
  loader: string | null;
  offset: number;
}

export interface Category {
  id: string;
  name: string;
}

export interface ContentItem {
  file_name: string;
  enabled: boolean;
  title: string;
  version: string | null;
  icon_url: string | null;
}

export interface ContentUpdate {
  file_name: string;
  project_id: string;
}

export type SkinVariant = 'classic' | 'slim';

/** A library skin with its image as a data URL. */
export interface Skin {
  id: string;
  name: string;
  variant: SkinVariant;
  added_at: string;
  image: string;
}

/** A loaded skin that is not saved yet; `variant` is null when the source does not say. */
export interface SkinDraft {
  name: string;
  variant: SkinVariant | null;
  image: string;
}

export interface CurrentSkin {
  image: string;
  variant: SkinVariant;
  skin_id: string | null;
}

export interface Cape {
  id: string;
  name: string;
  image: string;
  active: boolean;
}
export type Screenshot = {
  path: string;
  file_name: string;
  instance_id: string;
  instance_name: string;
  created: string;
  width: number;
  height: number;
};

export type ExportFormat = 'zip' | 'mrpack';

export interface ExportEntry {
  path: string;
  name: string;
  dir: boolean;
  selected: boolean;
  children: ExportEntry[];
}

export interface ImportProgress {
  stage: 'reading' | 'downloading' | 'extracting';
  done: number;
  total: number;
}

export interface Imported {
  instance: Instance;
}

export interface Server {
  /** Position in servers.dat, which also counts hidden entries. */
  index: number;
  name: string;
  address: string;
  /** Base64 PNG. */
  icon: string | null;
}

export interface ServerStatus {
  motd: string;
  online: number;
  max: number;
  latency_ms: number;
  /** `data:` URL. */
  icon: string | null;
}

export interface HorizonStatus {
  /** `game` is started directly; `launcher` is Horizon's own launcher. */
  channel: 'game' | 'launcher';
  version: string | null;
}
