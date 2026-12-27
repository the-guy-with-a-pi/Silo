import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

export interface Config {
  version: string;
  debugMode: boolean;
  setupComplete: boolean;
  modelDirectory: string;
  serverPath: string;
  runtimeOverride: boolean;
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
  canLoad: boolean;
  unsupportedReason: string | null;
}

export interface EngineStatus {
  running: boolean;
  ready: boolean;
  message: string | null;
  deviceWarning: string | null;
  engine: string;
  backend: string | null;
  device: string | null;
  model: string | null;
  autoFit: boolean;
  tokensPerSecond: number | null;
  promptTokens: number | null;
  completionTokens: number | null;
  hasResponse: boolean;
}

export interface HostTelemetry {
  gpuMemoryUsedBytes: number | null;
  systemMemoryTotalBytes: number | null;
  systemMemoryFreeBytes: number | null;
  gpuTemperatureCelsius: number | null;
  source: string;
  note: string | null;
}

export interface ChatResult {
  content: string;
  durationMs: number;
  promptTokens: number | null;
  completionTokens: number | null;
  tokensPerSecond: number | null;
}

export interface ChatMessage {
  role: 'user' | 'assistant';
  content: string;
}

export interface HubModel {
  id: string;
  downloads: number;
  likes: number;
}

export interface HubFile {
  path: string;
  sizeBytes: number;
  quantization: string;
  sha256: string | null;
}

export interface DownloadProgress {
  fileName: string;
  downloadedBytes: number;
  totalBytes: number;
  active: boolean;
  complete: boolean;
  message: string | null;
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

export function startEngine(serverPath: string, modelPath: string, autoFit: boolean): Promise<void> {
  return invoke<void>('start_engine', { serverPath, modelPath, autoFit });
}

export function stopEngine(): Promise<void> {
  return invoke<void>('stop_engine');
}

export function getEngineStatus(): Promise<EngineStatus> {
  return invoke<EngineStatus>('engine_status');
}

export function sendChat(messages: ChatMessage[]): Promise<ChatResult> {
  return invoke<ChatResult>('send_chat', { messages });
}

export function getHostTelemetry(): Promise<HostTelemetry> {
  return invoke<HostTelemetry>('host_telemetry');
}

export function searchHubModels(query: string): Promise<HubModel[]> {
  return invoke<HubModel[]>('search_hub_models', { query });
}

export function getHubFiles(repoId: string): Promise<HubFile[]> {
  return invoke<HubFile[]>('get_hub_files', { repoId });
}

export function downloadHubModel(repoId: string, filePath: string, modelDirectory: string): Promise<string> {
  return invoke<string>('download_hub_model', { repoId, filePath, modelDirectory });
}

export function getDownloadProgress(): Promise<DownloadProgress | null> {
  return invoke<DownloadProgress | null>('get_download_progress');
}
