import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

export interface Config {
  version: string;
  debugMode: boolean;
  setupComplete: boolean;
  modelDirectory: string;
  serverPath: string;
  selectedModelPath: string;
  localApiEnabled: boolean;
  agentToolsEnabled: boolean;
  airllmEnabled: boolean;
  autoTuneEnabled: boolean;
  infiniteContextEnabled: boolean;
}

export interface LocalModel {
  name: string;
  path: string;
  sizeBytes: number;
}

export interface EngineStatus {
  running: boolean;
  ready: boolean;
  message: string | null;
}

export interface ChatMessage {
  role: 'user' | 'assistant';
  content: string;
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

export async function chooseServerBinary(): Promise<string | null> {
  return open({ multiple: false, title: 'Select llama-server executable' });
}

export function listModels(directory: string): Promise<LocalModel[]> {
  return invoke<LocalModel[]>('list_models', { directory });
}

export function startEngine(serverPath: string, modelPath: string): Promise<void> {
  return invoke<void>('start_engine', { serverPath, modelPath });
}

export function stopEngine(): Promise<void> {
  return invoke<void>('stop_engine');
}

export function getEngineStatus(): Promise<EngineStatus> {
  return invoke<EngineStatus>('engine_status');
}

export function sendChat(messages: ChatMessage[]): Promise<string> {
  return invoke<string>('send_chat', { messages });
}
