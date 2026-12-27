import { invoke } from '@tauri-apps/api/core';

export interface Config {
  version: string;
  debug_mode: boolean;
}

function getConfig(): Promise<Config> {
  return invoke<Config>('fetch_config');
}

export { getConfig };
