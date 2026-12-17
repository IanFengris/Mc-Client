/** One typed function per backend command. */
import { invoke } from '@tauri-apps/api/core';
import type { Settings, SystemInfo } from './types';

export const getSettings = () => invoke<Settings>('get_settings');
export const saveSettings = (settings: Settings) => invoke<void>('save_settings', { settings });
export const getSystemInfo = () => invoke<SystemInfo>('get_system_info');
