/** One typed function per backend command. */
import { invoke } from '@tauri-apps/api/core';
import type { AccountList, DeviceCode, Settings, SystemInfo } from './types';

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
