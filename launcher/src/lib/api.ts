/** One typed function per backend command. */
import { invoke } from '@tauri-apps/api/core';
import type {
  AccountList,
  Cape,
  Category,
  CurrentSkin,
  Skin,
  SkinDraft,
  SkinVariant,
  ContentItem,
  ContentKind,
  ContentSource,
  ContentUpdate,
  SearchHit,
  DeviceCode,
  GameVersion,
  HorizonStatus,
  Instance,
  InstanceSetup,
  ExportEntry,
  ExportFormat,
  Imported,
  Loader,
  LoaderVersion,
  Options,
  Screenshot,
  Server,
  ServerStatus,
  Settings,
  SystemInfo,
} from './types';

export const getSettings = () => invoke<Settings>('get_settings');
export const saveSettings = (settings: Settings) => invoke<void>('save_settings', { settings });
export const getSystemInfo = () => invoke<SystemInfo>('get_system_info');

export const discordAvailable = () => invoke<boolean>('discord_available');
/** Version of a newer release, or null. */
export const checkForUpdate = () => invoke<string | null>('update_check');
export const installUpdate = () => invoke<void>('update_install');

export const listAccounts = () => invoke<AccountList>('accounts_list');
export const addOfflineAccount = (name: string) =>
  invoke<AccountList>('account_add_offline', { name });
export const selectAccount = (id: string) => invoke<AccountList>('account_select', { id });
export const removeAccount = (id: string) => invoke<AccountList>('account_remove', { id });
export const microsoftLoginAvailable = () => invoke<boolean>('microsoft_login_available');
export const startMicrosoftLogin = () => invoke<DeviceCode>('account_login_start');
export const cancelMicrosoftLogin = () => invoke<void>('account_login_cancel');

export const gameVersions = () => invoke<GameVersion[]>('game_versions');
export const loaderVersions = (loader: Loader['type'], mcVersion: string) =>
  invoke<LoaderVersion[]>('loader_versions', { loader, mcVersion });
export const listInstances = () => invoke<Instance[]>('instances_list');
export const createInstance = (setup: InstanceSetup) =>
  invoke<Instance>('instance_create', { setup });
export const updateInstance = (id: string, setup: InstanceSetup) =>
  invoke<Instance>('instance_update', { id, setup });
export const duplicateInstance = (id: string, name: string) =>
  invoke<Instance>('instance_duplicate', { id, name });
export const deleteInstance = (id: string) => invoke<void>('instance_delete', { id });
export const openInstanceFolder = (id: string) => invoke<void>('instance_open_folder', { id });

export const launchInstance = (id: string, joinServer?: string) =>
  invoke<{ shared_account: boolean }>('instance_launch', { id, joinServer });
export const stopInstance = (id: string) => invoke<void>('instance_stop', { id });
export const previewCommand = (id: string) => invoke<string[]>('launch_command_preview', { id });
export const clientModAvailable = (mcVersion: string) =>
  invoke<boolean>('client_mod_available', { mcVersion });
export const setOptions = (id: string, options: Options) =>
  invoke<Instance>('instance_set_options', { id, options });

export const curseforgeAvailable = () => invoke<boolean>('curseforge_available');
export const searchContent = (
  instanceId: string,
  source: ContentSource,
  kind: ContentKind,
  query: string,
  category: string | null,
  offset: number,
) => invoke<SearchHit[]>('content_search', { instanceId, source, kind, query, category, offset });
export const contentCategories = (source: ContentSource, kind: ContentKind) =>
  invoke<Category[]>('content_categories', { source, kind });
export const installContent = (
  instanceId: string,
  source: ContentSource,
  kind: ContentKind,
  projectId: string,
  world: string | null,
) => invoke<string[]>('content_install', { instanceId, source, kind, projectId, world });
export const updateContent = (instanceId: string, kind: ContentKind, update: ContentUpdate) =>
  invoke<void>('content_update', {
    instanceId,
    kind,
    source: update.source,
    projectId: update.project_id,
    fileName: update.file_name,
  });
export const listContent = (instanceId: string, kind: ContentKind) =>
  invoke<ContentItem[]>('content_list', { instanceId, kind });
export const setContentEnabled = (
  instanceId: string,
  kind: ContentKind,
  fileName: string,
  enabled: boolean,
) => invoke<void>('content_set_enabled', { instanceId, kind, fileName, enabled });
export const deleteContent = (instanceId: string, kind: ContentKind, fileName: string) =>
  invoke<void>('content_delete', { instanceId, kind, fileName });
export const addContentFiles = (instanceId: string, kind: ContentKind, files: string[]) =>
  invoke<void>('content_add_files', { instanceId, kind, files });
export const contentUpdates = (instanceId: string, kind: ContentKind) =>
  invoke<ContentUpdate[]>('content_updates', { instanceId, kind });
export const instanceWorlds = (instanceId: string) =>
  invoke<string[]>('instance_worlds', { instanceId });

export const listSkins = () => invoke<Skin[]>('skins_list');
export const loadSkin = (input: string) => invoke<SkinDraft>('skin_load', { input });
export const addSkin = (name: string, variant: SkinVariant, image: string) =>
  invoke<Skin>('skin_add', { name, variant, image });
export const updateSkin = (id: string, name: string, variant: SkinVariant) =>
  invoke<void>('skin_update', { id, name, variant });
export const deleteSkin = (id: string) => invoke<void>('skin_delete', { id });
export const currentSkin = (accountId: string) =>
  invoke<CurrentSkin | null>('skin_current', { accountId });
export const applySkin = (accountId: string, skinId: string) =>
  invoke<void>('skin_apply', { accountId, skinId });
export const resetSkin = (accountId: string) => invoke<void>('skin_reset', { accountId });
export const listCapes = (accountId: string) => invoke<Cape[]>('capes_list', { accountId });
export const selectCape = (accountId: string, capeId: string | null) =>
  invoke<void>('cape_select', { accountId, capeId });
export const listScreenshots = (instanceId: string | null) =>
  invoke<Screenshot[]>('screenshots_list', { instanceId });
/** The four actions on one screenshot. */
export const screenshotAction = (
  action: 'open' | 'reveal' | 'copy' | 'delete',
  { instance_id, file_name }: Screenshot,
) => invoke<void>(`screenshot_${action}`, { instanceId: instance_id, fileName: file_name });

export const importInstance = (path: string) => invoke<Imported>('instance_import', { path });
export const exportEntries = (id: string) =>
  invoke<ExportEntry[]>('instance_export_entries', { id });
export const exportInstance = (
  id: string,
  target: string,
  format: ExportFormat,
  excluded: string[],
  versionId: string,
) => invoke<void>('instance_export', { id, target, format, excluded, versionId });

export const listServers = (id: string) => invoke<Server[]>('servers_list', { id });
export const addServer = (id: string, name: string, address: string) =>
  invoke<void>('server_add', { id, name, address });
/** What the UI showed, so the backend notices if the file changed since. */
const expected = (server: Server) => ({
  index: server.index,
  expectedName: server.name,
  expectedAddress: server.address,
});
export const editServer = (id: string, server: Server, name: string, address: string) =>
  invoke<void>('server_edit', { id, ...expected(server), name, address });
export const deleteServer = (id: string, server: Server) =>
  invoke<void>('server_delete', { id, ...expected(server) });
export const moveServer = (id: string, server: Server, up: boolean) =>
  invoke<void>('server_move', { id, ...expected(server), up });
export const pingServer = (address: string) => invoke<ServerStatus>('server_ping', { address });
export const horizonStatus = () => invoke<HorizonStatus>('horizon_status');
export const updateHorizon = () => invoke<HorizonStatus>('horizon_update');
