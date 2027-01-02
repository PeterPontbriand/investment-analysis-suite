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

export type DataUseMode = 'share' | 'withhold';

// What the screen knows about the MCP Adapter; see src-tauri/src/adapter.rs.
export type AdapterOverview = {
  // False when the Engine is too old for the adapter's --json commands.
  supported: boolean;
  connected: boolean;
  // The adapter's failure code, such as service_not_running, or null.
  problem: string | null;
  data_use: DataUseMode | null;
  claude_found: boolean;
  claude_added: boolean;
  lm_studio_found: boolean;
};

// The Engine's background service; see src-tauri/src/service.rs.
export type ServiceState = {
  running: boolean;
  login_start: boolean;
  // The API versions that the running service serves; empty when it does not run.
  api_versions: string[];
  // What the running service reports; null when it does not run or did not answer.
  engine: EngineFacts | null;
};

export type EngineFacts = {
  started_at: string | null;
  refresh_running: boolean;
  refreshes_waiting: number;
  next_scheduled_run: string | null;
  latest_error: {
    reason_code: string;
    occurred_at: string;
    request_id: string;
  } | null;
};

export type Identity = { name: string | null; email: string | null };

// The saved data: whether it needs its one-time update, and the Engine host that holds it instead.
export type DataState = { upgrade_needed: boolean; host: string | null };

export type Backup = {
  id: string;
  created_at: string;
  kind: 'manual' | 'before_upgrade' | 'before_restore';
  size_bytes: number;
};

export type Scope = 'read' | 'analyze' | 'edit' | 'admin' | 'engine_admin';

export type Client = {
  client_id: string;
  name: string;
  created_at: string;
  scopes: Scope[];
};

// What the Settings and Help screens ask of the installed Engine; see src-tauri/src/care.rs.
export type CareRequest =
  | { kind: 'database' }
  | { kind: 'upgrade_database' }
  | { kind: 'identity' }
  | { kind: 'save_identity'; name: string; email: string }
  | { kind: 'backups' }
  | { kind: 'make_backup' }
  | { kind: 'restore_backup'; id: string }
  | { kind: 'delete_backup'; id: string }
  | { kind: 'erase'; delete_backups: boolean }
  | { kind: 'clients' }
  | { kind: 'set_scopes'; client_id: string; scopes: Scope[] }
  | { kind: 'remove_client'; client_id: string }
  | { kind: 'diagnostics' };

export type Opened = 'started' | 'already_running';

export type Overview = {
  platform: string;
  runtime_folder: string;
  installed: InstalledEngine | null;
  newest: string | null;
  adapter_available: boolean;
  installed_is: 'older' | 'same' | 'newer' | null;
  // Present when the adapter is installed.
  adapter: AdapterOverview | null;
  desktop: DesktopOverview;
  suite: SuiteOverview;
  problem: Problem | null;
};

export type Action =
  | { kind: 'install'; adapter: boolean; login_start: boolean }
  | { kind: 'update'; adapter: boolean; wait: boolean }
  | { kind: 'adapter_add' }
  | { kind: 'adapter_remove' }
  | { kind: 'adapter_setup' }
  | { kind: 'claude_desktop_add' }
  | { kind: 'lm_studio_add' }
  | { kind: 'data_use'; mode: DataUseMode }
  | { kind: 'remove'; force: boolean }
  | { kind: 'remove_all'; force: boolean }
  | { kind: 'app_install'; app: 'desktop' }
  | { kind: 'app_remove'; app: 'desktop' }
  | { kind: 'self_update' }
  | { kind: 'service_start' }
  | { kind: 'service_stop'; force: boolean }
  | { kind: 'service_restart'; force: boolean }
  | { kind: 'login_start'; enabled: boolean };

export type Progress = { step: string; fields: unknown };

export type Finished = {
  action:
    | 'install'
    | 'update'
    | 'adapter-add'
    | 'adapter-remove'
    | 'adapter-setup'
    | 'claude-add'
    | 'lmstudio-add'
    | 'data-use'
    | 'remove'
    | 'remove-all'
    | 'app-install'
    | 'app-remove'
    | 'self-update'
    | 'service-start'
    | 'service-stop'
    | 'service-restart'
    | 'login-start';
  ok: boolean;
  problem: Problem | null;
  result: Record<string, unknown> | null;
  path_changed: boolean;
  log: string;
};

// What happened when the installer tried to open the documentation website.
export type DocumentationOpened = {
  // False when the system refused to open the address.
  opened: boolean;
  // The address of the website, for the person to open by hand when it did not open.
  url: string;
};
