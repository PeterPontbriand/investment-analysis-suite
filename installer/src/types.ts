// The shapes that the Rust side sends; see src-tauri/src/lib.rs and actions.rs.

export type Problem = { reason: string; detail: string };

export type InstalledEngine = { version: string; adapter: boolean };

export type InstalledApp = { version: string };

export type DesktopOverview = {
  installed: InstalledApp | null;
  newest: string | null;
  installed_is: 'older' | 'same' | 'newer' | null;
  // The catalogue lists a desktop package for this computer.
  available: boolean;
  minimum_engine: string | null;
  // The installed Engine is at least minimum_engine.
  engine_ok: boolean;
};

export type SuiteOverview = {
  // The running version of the suite installer.
  version: string;
  newest: string | null;
  update_available: boolean;
  // This copy can replace itself where it runs.
  can_update_here: boolean;
  // A self-update ran before this start, and this copy is not the version it should have installed.
  update_failed: boolean;
};

export type Overview = {
  platform: string;
  runtime_folder: string;
  installed: InstalledEngine | null;
  newest: string | null;
  adapter_available: boolean;
  installed_is: 'older' | 'same' | 'newer' | null;
  desktop: DesktopOverview;
  suite: SuiteOverview;
  problem: Problem | null;
};

export type Action =
  | { kind: 'install'; adapter: boolean; login_start: boolean }
  | { kind: 'update'; adapter: boolean; wait: boolean }
  | { kind: 'adapter_add' }
  | { kind: 'adapter_remove' }
  | { kind: 'remove'; force: boolean }
  | { kind: 'remove_all'; force: boolean }
  | { kind: 'app_install'; app: 'desktop' }
  | { kind: 'app_remove'; app: 'desktop' }
  | { kind: 'self_update' };

export type Progress = { step: string; fields: unknown };

export type Finished = {
  action:
    | 'install'
    | 'update'
    | 'adapter-add'
    | 'adapter-remove'
    | 'remove'
    | 'remove-all'
    | 'app-install'
    | 'app-remove'
    | 'self-update';
  ok: boolean;
  problem: Problem | null;
  result: Record<string, unknown> | null;
  path_changed: boolean;
  log: string;
};
