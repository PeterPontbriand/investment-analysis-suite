// What the screens show and do: one action at a time, its steps, and how it ended.
import { reactive, type InjectionKey } from 'vue';
import type { Bridge } from './bridge.ts';
import type { Action, Finished, Overview, Problem } from './types.ts';

export type Screen =
  'loading' | 'programs' | 'working' | 'busy' | 'done' | 'problem';

export type FlowState = {
  screen: Screen;
  overview: Overview | null;
  // The action that runs or ran last.
  action: Action | null;
  // The names of the steps the action finished, in order.
  steps: string[];
  // True while the update waits for a refresh to end; only then can it be cancelled.
  waiting: boolean;
  finished: Finished | null;
  // A failure to start an action or to read the overview.
  problem: Problem | null;
  confirmingRemove: boolean;
  details: string | null;
  choices: { adapter: boolean; loginStart: boolean; updateAdapter: boolean };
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
    action: null,
    steps: [],
    waiting: false,
    finished: null,
    problem: null,
    confirmingRemove: false,
    details: null,
    choices: { adapter: false, loginStart: true, updateAdapter: false },
  });

  async function load(): Promise<void> {
    state.screen = 'loading';
    state.problem = null;
    state.details = null;
    state.confirmingRemove = false;
    try {
      const overview = await bridge.overview();
      state.overview = overview;
      state.choices.updateAdapter = overview.installed?.adapter ?? false;
      state.screen = 'programs';
    } catch (error) {
      state.problem = asProblem(error);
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
    state.screen = 'working';
    try {
      await bridge.start(action);
    } catch (error) {
      state.problem = asProblem(error);
      state.screen = 'problem';
    }
  }

  function onFinished(finished: Finished): void {
    state.finished = finished;
    state.waiting = false;
    const reason = finished.problem?.reason;
    if (finished.ok) state.screen = 'done';
    else if (reason === 'busy') state.screen = 'busy';
    else if (reason === 'cancelled') void load();
    else {
      state.problem = finished.problem;
      state.screen = 'problem';
    }
  }

  const ready = Promise.all([
    bridge.onProgress((progress) => {
      state.steps.push(progress.step);
      state.waiting = progress.step === 'waiting';
    }),
    bridge.onFinished(onFinished),
  ]);

  return {
    state,
    ready,
    load,
    install: () =>
      start({
        kind: 'install',
        adapter: state.choices.adapter,
        login_start: state.choices.loginStart,
      }),
    update: () =>
      start({
        kind: 'update',
        adapter: state.choices.updateAdapter,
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
        adapter: state.choices.updateAdapter,
        wait: true,
      }),
    stopRefreshAndRemove: () => start({ kind: 'remove', force: true }),
    cancelWait: async () => {
      await bridge.cancelWait();
    },
    showDetails: async () => {
      state.details = await bridge.logText();
    },
  };
}
