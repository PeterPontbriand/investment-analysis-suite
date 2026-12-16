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

function buttons(wrapper: Awaited<ReturnType<typeof render>>['wrapper']) {
  return wrapper
    .findAll('button')
    .filter((button) => button.attributes('disabled') === undefined)
    .map((button) => button.text());
}

function disabled(wrapper: Awaited<ReturnType<typeof render>>['wrapper']) {
  return wrapper
    .findAll('button')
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
    expect(wrapper.text()).toContain(en.programs.notInstalled);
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

    expect(wrapper.text()).toContain('Installed: 0.2.0a13');
    expect(wrapper.text()).toContain(en.programs.adapterNeedsUpdate);
    expect(buttons(wrapper)).toEqual([en.programs.update, en.programs.remove]);
    expect(disabled(wrapper)).toEqual([en.programs.addAdapter]);
  });

  it('offer to add the adapter when the engine is up to date', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
    });
    const { wrapper, flow } = await render(bridge);

    expect(wrapper.text()).toContain(en.programs.engineAbout);
    expect(wrapper.text()).toContain(en.programs.upToDate);
    expect(buttons(wrapper)).toEqual([
      en.programs.remove,
      en.programs.addAdapter,
    ]);
    const panels = wrapper.findAll('details.program');
    expect(panels).toHaveLength(1);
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
    expect(buttons(wrapper)).toEqual([en.programs.tryAgain]);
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
    expect(wrapper.text()).toContain(en.done.canClose);

    await flow.install();
    bridge.finish(
      finished({
        result: { engine_version: '0.2.0a14', adapter: true },
        path_changed: true,
      }),
    );
    await wrapper.vm.$nextTick();
    expect(wrapper.text()).toContain('The Engine 0.2.0a14 is installed.');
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
    expect(wrapper.find('summary').text()).toContain(
      'Installed: 0.2.0a13, update available',
    );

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
    expect(panel.text()).toContain(en.confirmClose.question);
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
    ];
    expect(Object.keys(en.steps)).toEqual([...steps, 'other']);
  });
});
