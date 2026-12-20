import { describe, expect, it } from 'vitest';
import { createFlow } from '../../src/flow.ts';
import { FakeBridge, finished, overview } from './fake-bridge.ts';

async function loaded(bridge = new FakeBridge()) {
  const flow = createFlow(bridge);
  await flow.ready;
  await flow.load();
  return { flow, bridge };
}

describe('the flow', () => {
  it('installs with the chosen options and shows the steps', async () => {
    const { flow, bridge } = await loaded();
    expect(flow.state.screen).toBe('programs');

    flow.state.choices.loginStart = false;
    await flow.install();
    bridge.step('files-checked');
    bridge.step('engine-built');

    expect(bridge.started).toEqual([
      { kind: 'install', adapter: false, login_start: false },
    ]);
    expect(flow.state.phase).toBe('working');
    expect(flow.state.steps).toEqual(['files-checked', 'engine-built']);

    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
    });
    bridge.finish(finished());
    expect(flow.state.phase).toBe('done');
    await Promise.resolve();
    await Promise.resolve();
    expect(flow.state.screen).toBe('programs');
    expect(flow.state.overview?.installed?.version).toBe('0.2.0a14');
  });

  it('keeps the installed adapter when it updates', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a13', adapter: true },
      installed_is: 'older',
    });
    const { flow } = await loaded(bridge);

    await flow.update();

    expect(bridge.started).toEqual([
      { kind: 'update', adapter: true, wait: false },
    ]);
  });

  it('asks before a removal and offers to wait when a refresh runs', async () => {
    const { flow, bridge } = await loaded();
    flow.askRemove();
    expect(flow.state.confirmingRemove).toBe(true);
    flow.keepEngine();
    expect(flow.state.confirmingRemove).toBe(false);

    await flow.update();
    bridge.finish(
      finished({
        action: 'update',
        ok: false,
        problem: { reason: 'busy', detail: 'A refresh runs.' },
      }),
    );
    expect(flow.state.phase).toBe('busy');

    await flow.waitForRefresh();
    bridge.step('engine-built');
    bridge.step('waiting');
    expect(flow.state.waiting).toBe(true);
    await flow.cancelWait();
    expect(bridge.cancelled).toBe(1);
    expect(bridge.started.at(-1)).toEqual({
      kind: 'update',
      adapter: false,
      wait: true,
    });

    bridge.finish(
      finished({
        action: 'update',
        ok: false,
        problem: { reason: 'cancelled', detail: '' },
      }),
    );
    expect(flow.state.phase).toBe('idle');
  });

  it('leaves the update for later', async () => {
    const { flow, bridge } = await loaded();
    await flow.update();
    bridge.finish(
      finished({
        action: 'update',
        ok: false,
        problem: { reason: 'busy', detail: '' },
      }),
    );
    flow.later();
    expect(flow.state.phase).toBe('idle');
    expect(bridge.started).toHaveLength(1);
  });

  it('stops the refresh only when the person chooses to', async () => {
    const { flow, bridge } = await loaded();
    await flow.remove();
    bridge.finish(
      finished({
        action: 'remove',
        ok: false,
        problem: { reason: 'busy', detail: '' },
      }),
    );
    await flow.stopRefreshAndRemove();

    expect(bridge.started).toEqual([
      { kind: 'remove', force: false },
      { kind: 'remove', force: true },
    ]);
  });

  it('shows a problem with its log', async () => {
    const { flow, bridge } = await loaded();
    await flow.install();
    bridge.finish(
      finished({
        ok: false,
        problem: { reason: 'checksum_mismatch', detail: 'x' },
      }),
    );
    expect(flow.state.phase).toBe('problem');
    expect(flow.state.problem?.reason).toBe('checksum_mismatch');

    await flow.showDetails();
    expect(flow.state.details).toBe('the log');

    await flow.tryAgain();
    expect(bridge.started).toHaveLength(2);
    expect(bridge.started[1]).toEqual(bridge.started[0]);
    expect(flow.state.phase).toBe('working');
  });

  it('asks before the window closes while an action runs', async () => {
    const { flow, bridge } = await loaded();
    await flow.install();
    bridge.askToClose();
    expect(flow.state.confirmingClose).toBe(true);
    flow.keepOpen();
    expect(flow.state.confirmingClose).toBe(false);

    bridge.askToClose();
    await flow.closeAnyway();
    expect(bridge.closed).toBe(1);

    bridge.finish(finished());
    expect(flow.state.confirmingClose).toBe(false);
  });

  it('shows a problem when the overview cannot be read', async () => {
    const bridge = new FakeBridge();
    bridge.overview = async () => {
      throw { reason: 'local_files', detail: 'no' };
    };
    const { flow } = await loaded(bridge);

    expect(flow.state.screen).toBe('problem');
    expect(flow.state.listProblem).toEqual({
      reason: 'local_files',
      detail: 'no',
    });
  });

  it('starts each adapter action with its own kind', async () => {
    const { flow, bridge } = await loaded();

    await flow.setUpAdapter();
    await flow.addClaudeDesktop();
    await flow.addLmStudio();

    expect(bridge.started).toEqual([
      { kind: 'adapter_setup' },
      { kind: 'claude_desktop_add' },
      { kind: 'lm_studio_add' },
    ]);
  });

  it('changes the data-use mode only after the person confirmed it', async () => {
    const { flow, bridge } = await loaded();

    await flow.changeDataUse();
    expect(bridge.started).toEqual([]);

    flow.askDataUse('share');
    expect(flow.state.confirmingDataUse).toBe('share');
    flow.keepDataUse();
    expect(flow.state.confirmingDataUse).toBeNull();

    flow.askDataUse('withhold');
    await flow.changeDataUse();
    expect(bridge.started).toEqual([{ kind: 'data_use', mode: 'withhold' }]);
    expect(flow.state.confirmingDataUse).toBeNull();
  });

  it('forgets an unanswered data-use question when the list is read again', async () => {
    const { flow } = await loaded();

    flow.askDataUse('share');
    await flow.load();

    expect(flow.state.confirmingDataUse).toBeNull();
  });
});
