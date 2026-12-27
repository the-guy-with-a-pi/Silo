import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

export interface Config {
  version: string;
  debugMode: boolean;
  setupComplete: boolean;
  modelDirectory: string;
  localApiEnabled: boolean;
  agentToolsEnabled: boolean;
  airllmEnabled: boolean;
  autoTuneEnabled: boolean;
  infiniteContextEnabled: boolean;
}

export function getConfig(): Promise<Config> {
  return invoke<Config>('fetch_config');
}

export function saveConfig(config: Config): Promise<Config> {
  return invoke<Config>('save_config', { config });
}

export async function chooseModelDirectory(): Promise<string | null> {
  return open({ directory: true, multiple: false, title: 'Choose your model folder' });
}
