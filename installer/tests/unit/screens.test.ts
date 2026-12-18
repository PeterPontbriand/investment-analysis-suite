import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import App from '../../src/App.vue';
import { createFlow, flowKey } from '../../src/flow.ts';
import { createAppI18n } from '../../src/i18n.ts';
import en from '../../src/locales/en.json';
import { FakeBridge, finished, overview } from './fake-bridge.ts';

async function render(bridge: FakeBridge) {
  const flow = createFlow(bridge);
  const wrapper = mount(App, {
    global: { plugins: [createAppI18n()], provide: { [flowKey]: flow } },
  });
  await flow.ready;
  await flow.load();
  await wrapper.vm.$nextTick();
  return { wrapper, flow };
}

type Wrapper = Awaited<ReturnType<typeof render>>['wrapper'];

function buttonTexts(wrapper: Wrapper) {
  return wrapper
    .findAll('button')
    .filter((button) => button.attributes('disabled') === undefined)
    .map((button) => button.text());
}

function disabledTexts(wrapper: Wrapper) {
  return wrapper
    .findAll('button')
    .filter((button) => button.attributes('disabled') !== undefined)
    .map((button) => button.text());
}

// The buttons of one panel: 0 is the Engine panel, 1 the Desktop app panel.
function buttonsOf(wrapper: Wrapper, panel: number) {
  return wrapper.findAll('details.program')[panel]!.findAll('button');
}

function buttons(wrapper: Wrapper, panel = 0) {
  return buttonsOf(wrapper, panel)
    .filter((button) => button.attributes('disabled') === undefined)
    .map((button) => button.text());
}

function disabled(wrapper: Wrapper, panel = 0) {
  return buttonsOf(wrapper, panel)
    .filter((button) => button.attributes('disabled') !== undefined)
    .map((button) => button.text());
}

describe('the screens', () => {
  it('offer the install, and no adapter, when no engine is installed', async () => {
    const { wrapper } = await render(new FakeBridge());

    expect(wrapper.text()).toContain(en.programs.suiteAbout);
    expect(wrapper.find('details.program').attributes('open')).toBeDefined();
    expect(wrapper.find('summary').text()).toContain(
      en.programs.stateNotInstalled,
    );
    expect(wrapper.text()).toContain(en.programs.engineAboutNew);
    expect(wrapper.text()).toContain(en.programs.stateNotInstalled);
    expect(wrapper.text()).toContain(en.programs.loginStart);
    expect(wrapper.text()).not.toContain(en.programs.adapterName);
    expect(wrapper.findAll('input[type=checkbox]')).toHaveLength(1);
    expect(buttons(wrapper)).toEqual([en.programs.install]);
  });

  it('offer the update and the removal when a newer engine is listed', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a13', adapter: false },
      installed_is: 'older',
    });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain('Installed 0.2.0a13 · Latest 0.2.0a14');
    expect(wrapper.text()).toContain(en.programs.adapterNeedsUpdate);
    expect(buttons(wrapper)).toEqual([en.programs.update, en.programs.remove]);
    expect(disabled(wrapper)).toEqual([en.programs.addAdapter]);
    expect(wrapper.find('.badge').text()).toBe(en.programs.adapterOptional);
    expect(wrapper.find('summary .state').text()).toBe(en.programs.stateUpdate);
  });

  it('keep Update visible and disabled when the engine is up to date', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
    });
    const { wrapper } = await render(bridge);

    expect(disabled(wrapper)).toEqual([en.programs.update]);
  });

  it('offer to add the adapter when the engine is up to date', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
    });
    const { wrapper, flow } = await render(bridge);

    expect(wrapper.text()).toContain(en.programs.engineAbout);
    expect(wrapper.text()).toContain(en.programs.stateUpToDate);
    expect(buttons(wrapper)).toEqual([
      en.programs.remove,
      en.programs.addAdapter,
    ]);
    const panels = wrapper.findAll('details.program');
    expect(panels).toHaveLength(2);
    const part = panels[0]!.find('.part');
    expect(part.text()).toContain(en.programs.adapterName);
    expect(part.find('button').text()).toBe(en.programs.addAdapter);

    await flow.addAdapter();
    bridge.finish(
      finished({ action: 'adapter-add', result: { adapter: true } }),
    );
    await wrapper.vm.$nextTick();
    expect(wrapper.find('.part').text()).toContain(en.done['adapter-add']);
    expect(wrapper.findAll('.status')).toHaveLength(1);
  });

  it('offer nothing but a new try when the list is not available', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: true },
      newest: null,
      problem: { reason: 'catalogue_unreachable', detail: '' },
    });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain(en.programs.noList);
    const enabled = wrapper
      .findAll('button')
      .filter((button) => button.attributes('disabled') === undefined)
      .map((button) => button.text());
    expect(enabled).toEqual([en.programs.tryAgain]);
  });

  it('say where the data stays after a removal, and how to set up the adapter', async () => {
    const bridge = new FakeBridge();
    const { wrapper, flow } = await render(bridge);
    await flow.remove();
    bridge.finish(
      finished({
        action: 'remove',
        result: {
          kept: {
            settings_folder: '/c',
            data_folder: '/d',
            log_folder: '/l',
          },
        },
      }),
    );
    await wrapper.vm.$nextTick();
    expect(wrapper.text()).toContain(en.done.kept);
    const rows = wrapper
      .findAll('.folders tbody tr')
      .map((row) => row.findAll('th, td').map((cell) => cell.text()));
    expect(rows).toEqual([
      [en.done.keptData, '/d'],
      [en.done.keptSettings, '/c'],
      [en.done.keptLog, '/l'],
    ]);
    expect(wrapper.text()).toContain(en.done.keptReuse);

    await flow.install();
    bridge.finish(
      finished({
        result: { engine_version: '0.2.0a14', adapter: true },
        path_changed: true,
      }),
    );
    await wrapper.vm.$nextTick();
    expect(wrapper.text()).toContain(
      'The Engine is installed (version 0.2.0a14).',
    );
    expect(wrapper.text()).toContain('run ian-mcp setup in a terminal window');
    expect(wrapper.text()).toContain(
      "To use the Engine's commands in a terminal, open a new terminal window.",
    );
  });

  it('show the engine line when the script fails', async () => {
    const bridge = new FakeBridge();
    const { wrapper, flow } = await render(bridge);
    await flow.install();
    bridge.finish(
      finished({
        ok: false,
        problem: { reason: 'script_failed', detail: 'No engine is installed.' },
      }),
    );
    await wrapper.vm.$nextTick();

    expect(wrapper.text()).toContain(
      'The Engine reports: No engine is installed.',
    );
    expect(wrapper.text()).toContain('/logs/1-install.log');
  });

  it('show the steps inside the panel and disable every other action while they run', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a13', adapter: false },
      installed_is: 'older',
    });
    const { wrapper, flow } = await render(bridge);
    expect(wrapper.find('summary').text()).toContain('Update available');

    await flow.update();
    bridge.step('files-checked');
    await wrapper.vm.$nextTick();
    const panel = wrapper.find('details.program');
    expect(panel.text()).toContain(en.working.update);
    expect(panel.text()).toContain(en.steps['files-checked']);
    expect(buttons(wrapper)).toEqual([]);
    expect(disabled(wrapper)).toEqual([
      en.programs.update,
      en.programs.remove,
      en.programs.addAdapter,
    ]);

    bridge.askToClose();
    await wrapper.vm.$nextTick();
    expect(panel.text()).toContain(en.confirmClose.engine);
    expect(buttons(wrapper)).toEqual([
      en.confirmClose.keepOpen,
      en.confirmClose.close,
    ]);
    flow.keepOpen();

    bridge.step('waiting');
    await wrapper.vm.$nextTick();
    expect(buttons(wrapper)).toEqual([en.working.cancelWait]);

    bridge.finish(
      finished({
        action: 'update',
        ok: false,
        problem: { reason: 'busy', detail: '' },
      }),
    );
    await wrapper.vm.$nextTick();
    expect(buttons(wrapper)).toEqual([en.busy.wait, en.busy.later]);

    await flow.later();
    await wrapper.vm.$nextTick();
    expect(buttons(wrapper)).toEqual([en.programs.update, en.programs.remove]);
  });

  it('name every step the Rust side reports', async () => {
    const steps = [
      'files-checked',
      'engine-built',
      'adapter-built',
      'stop-service',
      'waiting',
      'switched',
      'service-running',
      'adapter-added',
      'adapter-removed',
      'uninstalled',
      'remove-leftovers',
      'app-installed',
      'app-removed',
      'suite-replaced',
    ];
    expect(Object.keys(en.steps)).toEqual([...steps, 'other']);
  });

  it('keep the desktop buttons visible and disabled until the Engine is ready', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview();
    const { wrapper } = await render(bridge);

    expect(disabled(wrapper, 1)).toEqual([en.programs.installDesktop]);
    expect(buttons(wrapper, 1)).toEqual([]);
    expect(wrapper.text()).toContain(en.programs.desktopNeedsEngineAny);
  });

  it('say which Engine version the desktop app needs', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a13', adapter: false },
      installed_is: 'older',
    });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain('needs Engine 0.2.0a14 or newer');
    expect(disabled(wrapper, 1)).toEqual([en.programs.installDesktop]);
  });

  it('install the desktop app when the Engine is ready', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
      desktop: { ...overview().desktop, engine_ok: true },
    });
    const { wrapper } = await render(bridge);

    expect(buttons(wrapper, 1)).toEqual([en.programs.installDesktop]);
    await buttonsOf(wrapper, 1)[0]!.trigger('click');

    expect(bridge.started).toEqual([{ kind: 'app_install', app: 'desktop' }]);
    expect(wrapper.text()).toContain(en.working.app_install);
  });

  it('update and remove the desktop app, and ask before the removal', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
      desktop: {
        ...overview().desktop,
        installed: { version: '0.0.9' },
        installed_is: 'older',
        engine_ok: true,
      },
    });
    const { wrapper } = await render(bridge);

    expect(buttons(wrapper, 1)).toEqual([
      en.programs.updateDesktop,
      en.programs.removeDesktop,
    ]);
    await buttonsOf(wrapper, 1)[1]!.trigger('click');
    expect(wrapper.text()).toContain(en.confirmRemoveDesktop.question);
    expect(buttons(wrapper, 1)).toEqual([
      en.confirmRemoveDesktop.remove,
      en.confirmRemoveDesktop.keep,
    ]);
    await buttonsOf(wrapper, 1)[0]!.trigger('click');

    expect(bridge.started).toEqual([{ kind: 'app_remove', app: 'desktop' }]);
  });

  it('warn that removing the Engine removes the desktop app too, and then remove both', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
      desktop: {
        ...overview().desktop,
        installed: { version: '0.1.0' },
        installed_is: 'same',
        engine_ok: true,
      },
    });
    const { wrapper } = await render(bridge);

    await buttonsOf(wrapper, 0)
      .find((button) => button.text() === en.programs.remove)!
      .trigger('click');
    expect(wrapper.text()).toContain(en.confirmRemoveAll.question);
    expect(wrapper.text()).toContain(en.confirmRemoveAll.reason);
    expect(buttons(wrapper)).toContain(en.confirmRemoveAll.remove);
    await buttonsOf(wrapper, 0)
      .find((button) => button.text() === en.confirmRemoveAll.remove)!
      .trigger('click');

    expect(bridge.started).toEqual([{ kind: 'remove_all', force: false }]);
  });

  const newer = {
    version: '0.1.0',
    newest: '0.2.0',
    update_available: true,
    can_update_here: true,
    update_failed: false,
  };

  it('say that the installer was not updated, and offer no second update', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      suite: { ...newer, update_available: false, update_failed: true },
    });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain(
      'The installer was not updated. It is still version 0.1.0, and the list offers version 0.2.0.',
    );
    expect(wrapper.text()).not.toContain(en.installerUpdate.heading);
    expect(wrapper.find('button.installer-update').exists()).toBe(false);
  });

  it('show the installer update screen first, with no app panels', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({ suite: newer });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain(en.installerUpdate.heading);
    expect(wrapper.text()).toContain(
      'You are using version 0.1.0 of the installer.',
    );
    expect(wrapper.findAll('details.program')).toHaveLength(0);
    expect(buttonTexts(wrapper)).toEqual([
      en.installerUpdate.update,
      en.installerUpdate.later,
    ]);
  });

  it('show the apps with a link back after Later, and show the update screen again from the link', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({ suite: newer });
    const { wrapper, flow } = await render(bridge);

    await wrapper
      .findAll('button')
      .find((button) => button.text() === en.installerUpdate.later)!
      .trigger('click');
    await wrapper.vm.$nextTick();

    expect(wrapper.findAll('details.program')).toHaveLength(2);
    expect(wrapper.text()).toContain(en.programs.installerWaiting);
    await wrapper.find('button.installer-update').trigger('click');
    await wrapper.vm.$nextTick();

    expect(wrapper.text()).toContain(en.installerUpdate.heading);
    expect(flow.state.suiteLater).toBe(false);
  });

  it('show no installer line when no update is listed', async () => {
    const { wrapper } = await render(new FakeBridge());

    expect(wrapper.text()).not.toContain(en.programs.installerWaiting);
    expect(wrapper.find('button.installer-update').exists()).toBe(false);
  });

  it('update the installer from its screen', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({ suite: newer });
    const { wrapper } = await render(bridge);

    await wrapper
      .findAll('button')
      .find((button) => button.text() === en.installerUpdate.update)!
      .trigger('click');

    expect(bridge.started).toEqual([{ kind: 'self_update' }]);
    expect(wrapper.text()).toContain(en.working.self_update);
  });

  it('keep Update now disabled where the installer cannot replace itself, and Later enabled', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({ suite: { ...newer, can_update_here: false } });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain(en.installerUpdate.cannot);
    expect(disabledTexts(wrapper)).toEqual([en.installerUpdate.update]);
    expect(buttonTexts(wrapper)).toEqual([en.installerUpdate.later]);
  });

  it('keep the Engine panel closed while the desktop app changes', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
      desktop: {
        ...overview().desktop,
        installed: { version: '0.1.0' },
        installed_is: 'same',
        engine_ok: true,
      },
    });
    const { wrapper, flow } = await render(bridge);
    const engine = wrapper.findAll('details.program')[0]!;
    (engine.element as HTMLDetailsElement).open = false;
    await engine.trigger('toggle');

    await flow.removeDesktop();
    await wrapper.vm.$nextTick();
    bridge.finish(finished({ action: 'app-remove', result: {} }));
    await wrapper.vm.$nextTick();

    expect((engine.element as HTMLDetailsElement).open).toBe(false);
  });

  it('open only the Engine panel while the Engine is not installed', async () => {
    const { wrapper } = await render(new FakeBridge());
    const panels = wrapper.findAll('details.program');

    expect(panels[0]!.attributes('open')).toBeDefined();
    expect(panels[1]!.attributes('open')).toBeUndefined();
    expect(wrapper.text()).toContain(en.programs.engineAboutNew);
    expect(wrapper.text()).not.toContain('Start with the Engine');
  });
});
