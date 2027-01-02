// What the window shows and does: one action at a time, its steps, and how it ended.
import { computed, reactive, type InjectionKey } from 'vue';
import type { Bridge } from './bridge.ts';
import type {
  Action,
  CareRequest,
  DataState,
  DataUseMode,
  Finished,
  Overview,
  Problem,
  ServiceState,
} from './types.ts';

// The page: the list is read, shown, or could not be read.
export type Screen = 'loading' | 'programs' | 'problem';

// The action inside the Engine panel: none, running, stopped by a refresh, or ended.
export type Phase = 'idle' | 'working' | 'busy' | 'done' | 'problem';

export type FlowState = {
  screen: Screen;
  overview: Overview | null;
  // Why the list of apps could not be read (screen 'problem').
  listProblem: Problem | null;
  phase: Phase;
  // The action that runs or ran last.
  action: Action | null;
  // The names of the steps the action finished, in order.
  steps: string[];
  // True while the update waits for a refresh to end; only then can it be cancelled.
  waiting: boolean;
  finished: Finished | null;
  // Why the action failed to start or ended without success (phase 'problem').
  problem: Problem | null;
  confirmingRemove: boolean;
  confirmingRemoveDesktop: boolean;
  // The data-use mode that the person is asked to confirm, or null.
  confirmingDataUse: DataUseMode | null;
  // True when the person chose to keep the old suite installer for this session.
  suiteLater: boolean;
  // True when the desktop action that runs is an update, not an install.
  updatingApp: boolean;
  // True while the window asks whether to close although an action runs.
  confirmingClose: boolean;
  details: string | null;
  // Whether the Engine runs; null while unknown or when no Engine is installed.
  service: ServiceState | null;
  // True when the Engine is installed and its state could not be read.
  serviceUnread: boolean;
  choices: { loginStart: boolean };
  // The saved data; null while unknown or when no Engine is installed.
  data: DataState | null;
  // True when the Engine is installed and the state of its data could not be read.
  dataUnread: boolean;
  // Why the update of the saved data did not finish.
  dataProblem: Problem | null;
  updatingData: boolean;
  // True once an update of the saved data finished.
  dataUpdated: boolean;
  // True while a change of the Engine's data runs, which no other action may run beside.
  caring: boolean;
};

export type Flow = ReturnType<typeof createFlow>;

export const flowKey: InjectionKey<Flow> = Symbol('flow');

export function asProblem(error: unknown): Problem {
  if (
    typeof error === 'object' &&
    error !== null &&
    'reason' in error &&
    typeof (error as Problem).reason === 'string'
  )
    return error as Problem;
  return { reason: 'unexpected', detail: String(error) };
}

export function createFlow(bridge: Bridge) {
  const state = reactive<FlowState>({
    screen: 'loading',
    overview: null,
    listProblem: null,
    phase: 'idle',
    action: null,
    steps: [],
    waiting: false,
    finished: null,
    problem: null,
    confirmingRemove: false,
    confirmingRemoveDesktop: false,
    confirmingDataUse: null,
    suiteLater: false,
    updatingApp: false,
    confirmingClose: false,
    details: null,
    service: null,
    serviceUnread: false,
    choices: { loginStart: true },
    data: null,
    dataUnread: false,
    dataProblem: null,
    updatingData: false,
    dataUpdated: false,
    caring: false,
  });

  // While an action runs or waits for an answer, no other action can start.
  const running = computed(
    () => state.phase === 'working' || state.phase === 'busy' || state.caring,
  );
  // The installer update screen shows first when a newer installer is listed, until the person chooses Later or the
  // installer is updated (it restarts then).
  const installerUpdateShown = computed(
    () =>
      (state.overview?.suite.update_available ?? false) && !state.suiteLater,
  );
  // The person chose Later: the apps screen offers a link back to the update screen.
  const installerWaiting = computed(
    () => (state.overview?.suite.update_available ?? false) && state.suiteLater,
  );
  const desktopInstalled = () => state.overview?.desktop.installed != null;

  // An update keeps the adapter when it is installed; the adapter is added or removed in its own part.
  const adapterInstalled = () => state.overview?.installed?.adapter ?? false;

  // Reads whether the Engine runs. Only the newest read counts, so a slow older one cannot overwrite it.
  let serviceReads = 0;
  async function refreshService(): Promise<void> {
    const read = ++serviceReads;
    if (!state.overview?.installed) {
      state.service = null;
      state.serviceUnread = false;
      return;
    }
    try {
      const service = await bridge.engineService();
      if (read !== serviceReads) return;
      state.service = service;
      state.serviceUnread = false;
    } catch {
      if (read !== serviceReads) return;
      state.service = null;
      state.serviceUnread = true;
    }
  }

  // Reads whether the saved data needs its one-time update. Only the newest read counts.
  let dataReads = 0;
  async function refreshData(): Promise<void> {
    const read = ++dataReads;
    if (!state.overview?.installed) {
      state.data = null;
      state.dataUnread = false;
      return;
    }
    try {
      const data = (await bridge.care({ kind: 'database' })) as DataState;
      if (read !== dataReads) return;
      state.data = data;
      state.dataUnread = false;
    } catch {
      if (read !== dataReads) return;
      state.data = null;
      state.dataUnread = true;
    }
  }

  // Reads the list again. The panels stay on the page while it runs, except on the first read.
  async function load(): Promise<void> {
    if (state.overview === null) state.screen = 'loading';
    state.listProblem = null;
    state.confirmingRemove = false;
    state.confirmingRemoveDesktop = false;
    state.confirmingDataUse = null;
    try {
      state.overview = await bridge.overview();
      state.screen = 'programs';
    } catch (error) {
      state.listProblem = asProblem(error);
      state.screen = 'problem';
      return;
    }
    await Promise.all([refreshService(), refreshData()]);
  }

  async function start(action: Action): Promise<void> {
    state.action = action;
    state.steps = [];
    state.waiting = false;
    state.finished = null;
    state.problem = null;
    state.details = null;
    state.dataProblem = null;
    state.dataUpdated = false;
    state.confirmingRemove = false;
    state.confirmingRemoveDesktop = false;
    state.confirmingDataUse = null;
    state.phase = 'working';
    try {
      await bridge.start(action);
    } catch (error) {
      state.problem = asProblem(error);
      state.phase = 'problem';
    }
  }

  function onFinished(finished: Finished): void {
    state.confirmingClose = false;
    state.finished = finished;
    state.waiting = false;
    const reason = finished.problem?.reason;
    if (finished.ok) state.phase = 'done';
    else if (reason === 'busy') state.phase = 'busy';
    else if (reason === 'cancelled') state.phase = 'idle';
    else {
      state.problem = finished.problem;
      state.phase = 'problem';
    }
    // The suite installer restarts after its update; the other actions may have changed what is installed.
    if (!(finished.ok && finished.action === 'self-update')) void load();
  }

  const ready = Promise.all([
    bridge.onProgress((progress) => {
      state.steps.push(progress.step);
      state.waiting = progress.step === 'waiting';
    }),
    bridge.onFinished(onFinished),
    bridge.onCloseRequested(() => {
      state.confirmingClose = true;
    }),
  ]);

  // Changes the Engine's data or settings. Nothing else can start while it runs.
  async function change(request: CareRequest): Promise<unknown> {
    state.caring = true;
    try {
      return await bridge.care(request);
    } finally {
      // A restore can leave the data needing its update again, and an erase leaves none to update.
      if (
        ['restore_backup', 'erase', 'upgrade_database'].includes(request.kind)
      )
        await refreshData();
      state.caring = false;
      state.confirmingClose = false;
    }
  }

  async function updateData(): Promise<void> {
    state.dataProblem = null;
    state.dataUpdated = false;
    state.updatingData = true;
    try {
      await change({ kind: 'upgrade_database' });
      state.dataUpdated = true;
    } catch (error) {
      state.dataProblem = asProblem(error);
    } finally {
      state.updatingData = false;
    }
  }

  return {
    state,
    ready,
    running,
    installerUpdateShown,
    installerWaiting,
    load,
    refreshService,
    refreshData,
    updateData,
    startEngine: () => start({ kind: 'service_start' }),
    stopEngine: () => start({ kind: 'service_stop', force: false }),
    restartEngine: () => start({ kind: 'service_restart', force: false }),
    // The person confirmed: stop or restart although a refresh runs or waits.
    forceEngine: () =>
      start({
        kind:
          state.action?.kind === 'service_restart'
            ? 'service_restart'
            : 'service_stop',
        force: true,
      }),
    setLoginStart: (enabled: boolean) =>
      start({ kind: 'login_start', enabled }),
    install: () =>
      start({
        kind: 'install',
        adapter: false,
        login_start: state.choices.loginStart,
      }),
    update: () =>
      start({
        kind: 'update',
        adapter: adapterInstalled(),
        wait: false,
      }),
    addAdapter: () => start({ kind: 'adapter_add' }),
    removeAdapter: () => start({ kind: 'adapter_remove' }),
    setUpAdapter: () => start({ kind: 'adapter_setup' }),
    addClaudeDesktop: () => start({ kind: 'claude_desktop_add' }),
    addLmStudio: () => start({ kind: 'lm_studio_add' }),
    // The person asks to change the data-use mode; the panel shows what the mode means first.
    askDataUse: (mode: DataUseMode) => {
      state.confirmingDataUse = mode;
    },
    keepDataUse: () => {
      state.confirmingDataUse = null;
    },
    changeDataUse: () => {
      const mode = state.confirmingDataUse;
      return mode === null
        ? Promise.resolve()
        : start({ kind: 'data_use', mode });
    },
    adapterLines: () => bridge.adapterLines(),
    askRemove: () => {
      state.confirmingRemove = true;
    },
    keepEngine: () => {
      state.confirmingRemove = false;
    },
    // The desktop app needs the Engine, so removing the Engine removes the desktop app first.
    remove: () =>
      start({
        kind: desktopInstalled() ? 'remove_all' : 'remove',
        force: false,
      }),
    // After a refresh stopped the action: the update waits, the removal stops the refresh.
    waitForRefresh: () =>
      start({
        kind: 'update',
        adapter: adapterInstalled(),
        wait: true,
      }),
    stopRefreshAndRemove: () =>
      start({
        kind: state.action?.kind === 'remove_all' ? 'remove_all' : 'remove',
        force: true,
      }),
    installDesktop: () => {
      state.updatingApp = false;
      return start({ kind: 'app_install', app: 'desktop' });
    },
    updateDesktop: () => {
      state.updatingApp = true;
      return start({ kind: 'app_install', app: 'desktop' });
    },
    askRemoveDesktop: () => {
      state.confirmingRemoveDesktop = true;
    },
    keepDesktop: () => {
      state.confirmingRemoveDesktop = false;
    },
    removeDesktop: () => start({ kind: 'app_remove', app: 'desktop' }),
    updateSuite: () => start({ kind: 'self_update' }),
    // The link on the apps screen: shows the installer update screen again.
    showInstallerUpdate: () => {
      state.suiteLater = false;
      state.phase = 'idle';
    },
    suiteLaterChosen: () => {
      state.suiteLater = true;
    },
    // Leaves the action for later; the panel shows its buttons again.
    later: () => {
      state.phase = 'idle';
    },
    // Runs the failed action again.
    tryAgain: async () => {
      if (state.action) await start(state.action);
    },
    keepOpen: () => {
      state.confirmingClose = false;
    },
    closeAnyway: async () => {
      await bridge.closeAnyway();
    },
    cancelWait: async () => {
      await bridge.cancelWait();
    },
    // Opens the documentation website; returns the address to show when the browser did not open, or null.
    openDocumentation: async (): Promise<string | null> => {
      const result = await bridge.openDocumentation();
      return result.opened ? null : result.url;
    },
    // Reads from the Engine, which may run beside another action.
    read: (request: CareRequest) => bridge.care(request),
    change,
    openDesktop: () => bridge.openApp('desktop'),
    logFolder: () => bridge.logFolder(),
    engineLogFolder: () => bridge.engineLogFolder(),
    openEngineLogFolder: () => bridge.openEngineLogFolder(),
    openLogFolder: () => bridge.openLogFolder(),
    showDetails: async () => {
      state.details = await bridge.logText();
    },
  };
}
