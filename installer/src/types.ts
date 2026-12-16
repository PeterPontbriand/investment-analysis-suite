// The shapes that the Rust side sends; see src-tauri/src/lib.rs and actions.rs.

export type Problem = { reason: string; detail: string };

export type InstalledEngine = { version: string; adapter: boolean };

export type Overview = {
  platform: string;
  runtime_folder: string;
  installed: InstalledEngine | null;
  newest: string | null;
  adapter_available: boolean;
  installed_is: 'older' | 'same' | 'newer' | null;
  problem: Problem | null;
};

export type Action =
  | { kind: 'install'; adapter: boolean; login_start: boolean }
  | { kind: 'update'; adapter: boolean; wait: boolean }
  | { kind: 'adapter_add' }
  | { kind: 'adapter_remove' }
  | { kind: 'remove'; force: boolean };

export type Progress = { step: string; fields: unknown };

export type Finished = {
  action: 'install' | 'update' | 'adapter-add' | 'adapter-remove' | 'remove';
  ok: boolean;
  problem: Problem | null;
  result: Record<string, unknown> | null;
  path_changed: boolean;
  log: string;
};
