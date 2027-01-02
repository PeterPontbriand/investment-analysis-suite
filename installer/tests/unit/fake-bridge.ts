import type { Bridge } from '../../src/bridge.ts';
import type {
  Action,
  CareRequest,
  DocumentationOpened,
  Finished,
  Opened,
  Overview,
  Progress,
  ServiceState,
} from '../../src/types.ts';

export function overview(change: Partial<Overview> = {}): Overview {
  return {
    platform: 'linux-x86_64',
    runtime_folder: '/home/a/.local/share/investment-analysis-engine-runtime',
    installed: null,
    newest: '0.2.0a14',
    adapter_available: true,
    installed_is: null,
    adapter: null,
    desktop: {
      installed: null,
      newest: '0.1.0',
      installed_is: null,
      available: true,
      minimum_engine: '0.2.0a14',
      engine_ok: false,
    },
    suite: {
      version: '0.1.0',
      newest: '0.1.0',
      update_available: false,
      can_update_here: true,
      update_failed: false,
    },
    problem: null,
    ...change,
  };
}

export function finished(change: Partial<Finished> = {}): Finished {
  return {
    action: 'install',
    ok: true,
    problem: null,
    result: { engine_version: '0.2.0a14', adapter: false },
    path_changed: false,
    log: '/logs/1-install.log',
    ...change,
  };
}

export class FakeBridge implements Bridge {
  started: Action[] = [];
  cancelled = 0;
  closed = 0;
  next: Overview = overview();
  private progress: ((progress: Progress) => void) | null = null;
  private done: ((finished: Finished) => void) | null = null;
  private closing: (() => void) | null = null;

  overview = async () => this.next;
  service: ServiceState | null = {
    running: true,
    login_start: true,
    api_versions: ['v1'],
    engine: null,
  };
  serviceFails = false;
  engineService = async () => {
    if (this.serviceFails) throw new Error('no status');
    return this.service;
  };
  start = async (action: Action) => {
    this.started.push(action);
  };
  cancelWait = async () => {
    this.cancelled += 1;
    return true;
  };
  logText = async () => 'the log';
  lines = '{\n  "mcpServers": {}\n}';
  linesFail = false;
  adapterLines = async () => {
    if (this.linesFail) throw new Error('no lines');
    return this.lines;
  };
  onProgress = async (handler: (progress: Progress) => void) => {
    this.progress = handler;
    return () => {};
  };
  onFinished = async (handler: (finished: Finished) => void) => {
    this.done = handler;
    return () => {};
  };

  onCloseRequested = async (handler: () => void) => {
    this.closing = handler;
    return () => {};
  };
  closeAnyway = async () => {
    this.closed += 1;
  };
  documentationOpened = 0;
  documentationRefused = false;
  openDocumentation = async (): Promise<DocumentationOpened> => {
    this.documentationOpened += 1;
    return {
      opened: !this.documentationRefused,
      url: 'https://example.test/docs/',
    };
  };

  opened: Opened = 'started';
  openFails = false;
  appsOpened = 0;
  openApp = async (): Promise<Opened> => {
    this.appsOpened += 1;
    if (this.openFails) throw new Error('no start');
    return this.opened;
  };
  cared: CareRequest[] = [];
  // What the Engine answers, by the kind of the request; a Problem in `careFails` is thrown instead.
  answers: Partial<Record<CareRequest['kind'], unknown>> = {
    database: { upgrade_needed: false, host: null },
    identity: { name: null, email: null },
    backups: [],
    clients: [],
    diagnostics: '/logs/diagnostics-1.json',
  };
  careFails: Partial<
    Record<CareRequest['kind'], { reason: string; detail: string }>
  > = {};
  care = async (request: CareRequest): Promise<unknown> => {
    this.cared.push(request);
    const problem = this.careFails[request.kind];
    if (problem) throw problem;
    return this.answers[request.kind] ?? null;
  };
  logFolder = async () => '/logs';
  engineLogFolder = async () => '/engine-logs';
  engineLogFoldersOpened = 0;
  openEngineLogFolder = async () => {
    this.engineLogFoldersOpened += 1;
    return true;
  };
  logFoldersOpened = 0;
  openLogFolder = async () => {
    this.logFoldersOpened += 1;
    return true;
  };

  askToClose(): void {
    this.closing?.();
  }

  step(step: string): void {
    this.progress?.({ step, fields: null });
  }

  finish(result: Finished): void {
    this.done?.(result);
  }
}
