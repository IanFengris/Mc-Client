/** One typed function per backend command. */
import { invoke } from '@tauri-apps/api/core';
import type {
  AccountList,
  DeviceCode,
  GameVersion,
  Instance,
  InstanceSetup,
  Loader,
  LoaderVersion,
  Options,
  Settings,
  SystemInfo,
} from './types';

export const getSettings = () => invoke<Settings>('get_settings');
export const saveSettings = (settings: Settings) => invoke<void>('save_settings', { settings });
export const getSystemInfo = () => invoke<SystemInfo>('get_system_info');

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

export const launchInstance = (id: string) =>
  invoke<{ shared_account: boolean }>('instance_launch', { id });
export const stopInstance = (id: string) => invoke<void>('instance_stop', { id });
export const previewCommand = (id: string) => invoke<string[]>('launch_command_preview', { id });
export const setOptions = (id: string, options: Options) =>
  invoke<Instance>('instance_set_options', { id, options });
