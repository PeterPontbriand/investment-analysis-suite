// What the window shows and does: one action at a time, its steps, and how it ended.
import { reactive, type InjectionKey } from 'vue';
import type { Bridge } from './bridge.ts';
import type { Action, Finished, Overview, Problem } from './types.ts';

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
  // True while the window asks whether to close although an action runs.
  confirmingClose: boolean;
  details: string | null;
  choices: { loginStart: boolean };
};

export type Flow = ReturnType<typeof createFlow>;

export const flowKey: InjectionKey<Flow> = Symbol('flow');

function asProblem(error: unknown): Problem {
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
    confirmingClose: false,
    details: null,
    choices: { loginStart: true },
  });

  // An update keeps the adapter when it is installed; the adapter is added or removed in its own part.
  const adapterInstalled = () => state.overview?.installed?.adapter ?? false;

  // Reads the list again. The panels stay on the page while it runs, except on the first read.
  async function load(): Promise<void> {
    if (state.overview === null) state.screen = 'loading';
    state.listProblem = null;
    state.confirmingRemove = false;
    try {
      state.overview = await bridge.overview();
      state.screen = 'programs';
    } catch (error) {
      state.listProblem = asProblem(error);
      state.screen = 'problem';
    }
  }

  async function start(action: Action): Promise<void> {
    state.action = action;
    state.steps = [];
    state.waiting = false;
    state.finished = null;
    state.problem = null;
    state.details = null;
    state.confirmingRemove = false;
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
    // The action may have changed what is installed, also when it failed.
    void load();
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

  return {
    state,
    ready,
    load,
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
    askRemove: () => {
      state.confirmingRemove = true;
    },
    keepEngine: () => {
      state.confirmingRemove = false;
    },
    remove: () => start({ kind: 'remove', force: false }),
    // After a refresh stopped the action: the update waits, the removal stops the refresh.
    waitForRefresh: () =>
      start({
        kind: 'update',
        adapter: adapterInstalled(),
        wait: true,
      }),
    stopRefreshAndRemove: () => start({ kind: 'remove', force: true }),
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
    showDetails: async () => {
      state.details = await bridge.logText();
    },
  };
}
