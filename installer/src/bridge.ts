// The one place that talks to the Rust side. Tests give the flow a fake bridge.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  Action,
  CareRequest,
  DocumentationOpened,
  Finished,
  Opened,
  Overview,
  Progress,
  ServiceState,
} from './types.ts';

export type Bridge = {
  overview(): Promise<Overview>;
  // Whether the Engine runs and starts at sign-in; null when no Engine is installed.
  engineService(): Promise<ServiceState | null>;
  start(action: Action): Promise<void>;
  cancelWait(): Promise<boolean>;
  logText(): Promise<string>;
  // The lines that another AI app needs, as JSON text.
  adapterLines(): Promise<string>;
  onProgress(handler: (progress: Progress) => void): Promise<() => void>;
  onFinished(handler: (finished: Finished) => void): Promise<() => void>;
  // The person tried to close the window while an action runs.
  onCloseRequested(handler: () => void): Promise<() => void>;
  closeAnyway(): Promise<void>;
  // Opens the documentation website in the person's browser.
  openDocumentation(): Promise<DocumentationOpened>;
  openApp(app: 'desktop'): Promise<Opened>;
  // The Engine's settings and data. The answer's shape follows the request's kind.
  care(request: CareRequest): Promise<unknown>;
  logFolder(): Promise<string>;
  openLogFolder(): Promise<boolean>;
  engineLogFolder(): Promise<string>;
  openEngineLogFolder(): Promise<boolean>;
};

export const tauriBridge: Bridge = {
  overview: () => invoke<Overview>('overview'),
  engineService: () => invoke<ServiceState | null>('engine_service'),
  start: (action) => invoke<void>('start_action', { action }),
  cancelWait: () => invoke<boolean>('cancel_wait'),
  logText: () => invoke<string>('log_text'),
  adapterLines: () => invoke<string>('adapter_lines'),
  onProgress: (handler) =>
    listen<Progress>('progress', (event) => handler(event.payload)),
  onFinished: (handler) =>
    listen<Finished>('finished', (event) => handler(event.payload)),
  onCloseRequested: (handler) => listen('close-requested', () => handler()),
  closeAnyway: () => invoke<void>('close_anyway'),
  openDocumentation: () => invoke<DocumentationOpened>('open_documentation'),
  openApp: (app) => invoke<Opened>('open_app', { app }),
  care: (request) => invoke<unknown>('engine_care', { request }),
  logFolder: () => invoke<string>('log_folder'),
  openLogFolder: () => invoke<boolean>('open_log_folder'),
  engineLogFolder: () => invoke<string>('engine_log_folder'),
  openEngineLogFolder: () => invoke<boolean>('open_engine_log_folder'),
};
