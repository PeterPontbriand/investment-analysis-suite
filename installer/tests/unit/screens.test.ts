import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import { appVersion } from '../../src/appVersion.ts';
import App from '../../src/App.vue';
import { createFlow, flowKey } from '../../src/flow.ts';
import { createAppI18n } from '../../src/i18n.ts';
import en from '../../src/locales/en.json';
import type { Overview } from '../../src/types.ts';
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

// The documentation button is in every panel and has its own tests, so the lists below leave it out.
// The Engine's own controls are left out in the same way.
const serviceButtons: string[] = [
  en.engine.start,
  en.engine.stop,
  en.engine.restart,
];
const menu: string[] = [en.nav.apps, en.nav.about];
const notDocumentation = (button: { text(): string }) =>
  button.text() !== en.documentation.open &&
  !menu.includes(button.text()) &&
  !serviceButtons.includes(button.text());

function buttonTexts(wrapper: Wrapper) {
  return wrapper
    .findAll('button')
    .filter((button) => button.attributes('disabled') === undefined)
    .filter(notDocumentation)
    .map((button) => button.text());
}

function disabledTexts(wrapper: Wrapper) {
  return wrapper
    .findAll('button')
    .filter((button) => button.attributes('disabled') !== undefined)
    .filter(notDocumentation)
    .map((button) => button.text());
}

// The buttons of one panel: 0 is the Engine panel, 1 the Desktop app panel.
function buttonsOf(wrapper: Wrapper, panel: number) {
  return wrapper
    .findAll('details.program')
    [panel]!.findAll('button')
    .filter(notDocumentation);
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
  it('show the suite icon beside the name in the side menu', async () => {
    const { wrapper } = await render(new FakeBridge());
    const heading = wrapper.get('.product');
    const icon = heading.get('img');
    expect(icon.attributes('src')).toBeTruthy();
    expect(icon.attributes('width')).toBe('40');
    expect(icon.attributes('height')).toBe('40');
    expect(heading.text()).toBe(en.app.title);
  });

  it('show the versions on the About screen and come back', async () => {
    const { wrapper } = await render(new FakeBridge());
    expect(wrapper.get('h1').text()).toBe(en.nav.apps);

    await wrapper.get('button.nav-about').trigger('click');

    expect(wrapper.get('h1').text()).toBe(en.nav.about);
    expect(wrapper.get('button.nav-about').attributes('aria-current')).toBe(
      'page',
    );
    expect(wrapper.text()).toContain(appVersion);
    expect(wrapper.text()).toContain(en.about.notInstalled);

    await wrapper.get('button.nav-apps').trigger('click');

    expect(wrapper.get('h1').text()).toBe(en.nav.apps);
    expect(wrapper.find('dl').exists()).toBe(false);
  });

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
    const part = panels[0]!.find('.part.adapter');
    expect(part.text()).toContain(en.programs.adapterName);
    expect(part.find('button').text()).toBe(en.programs.addAdapter);

    await flow.addAdapter();
    bridge.finish(
      finished({ action: 'adapter-add', result: { adapter: true } }),
    );
    await wrapper.vm.$nextTick();
    expect(wrapper.find('.part.adapter').text()).toContain(
      en.done['adapter-add'],
    );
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
      .filter(notDocumentation)
      .map((button) => button.text());
    expect(enabled).toEqual([en.programs.tryAgain]);
  });

  it('say where the data stays after a removal, and that the adapter is set up', async () => {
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
        result: {
          engine_version: '0.2.0a14',
          adapter: true,
          adapter_setup: { outcome: 'registered', detail: 'ok' },
        },
        path_changed: true,
      }),
    );
    await wrapper.vm.$nextTick();
    expect(wrapper.text()).toContain(
      'The Engine is installed (version 0.2.0a14).',
    );
    expect(wrapper.text()).toContain(en.done.adapterReady);
    expect(wrapper.text()).not.toContain('ian-mcp setup');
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
      en.confirmClose.close,
      en.confirmClose.keepOpen,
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
      'adapter-set-up',
      'claude-added',
      'claude-removed',
      'lmstudio-opened',
      'data-use-changed',
    ];
    const serviceSteps = [
      'engine-started',
      'engine-stopped',
      'login-start-changed',
    ];
    expect(Object.keys(en.steps)).toEqual([...steps, 'other', ...serviceSteps]);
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
      'The Suite Manager could not update itself to version 0.2.0. It is still version 0.1.0.',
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
      'You are using version 0.1.0 of the Suite Manager.',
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

function adapterOverview(
  adapter: Partial<NonNullable<Overview['adapter']>> = {},
  change: Partial<Overview> = {},
) {
  return overview({
    installed: { version: '0.2.0a15', adapter: true },
    newest: '0.2.0a15',
    installed_is: 'same',
    platform: 'windows-x86_64',
    adapter: {
      supported: true,
      connected: true,
      problem: null,
      data_use: 'withhold',
      claude_found: true,
      claude_added: false,
      lm_studio_found: true,
      ...adapter,
    },
    ...change,
  });
}

describe('the adapter panel', () => {
  it('says the adapter is ready and offers one button for each AI app', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({}, { platform: 'windows-x86_64' });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain(en.adapterStatus.ready);
    expect(wrapper.text()).toContain(en.connect.permissions);
    expect(wrapper.text()).toContain(en.connect.otherName);
    expect(wrapper.text()).not.toContain('terminal');
    expect(buttons(wrapper)).toEqual(
      expect.arrayContaining([
        en.connect.claudeAdd,
        en.connect.lmAdd,
        en.connect.dataChange,
      ]),
    );
    expect(disabled(wrapper)).toContain(en.connect.setUpAgain);
    expect(wrapper.text()).toContain(en.connect.lmAbout);
  });

  it('shows why the adapter is not ready and keeps Set up again enabled', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({
      connected: false,
      problem: 'service_not_running',
    });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain(en.adapterStatus.service_not_running);
    expect(buttons(wrapper)).toContain(en.connect.setUpAgain);
    const again = wrapper
      .findAll('button')
      .find((button) => button.text() === en.connect.setUpAgain)!;
    await again.trigger('click');
    expect(bridge.started).toEqual([{ kind: 'adapter_setup' }]);
  });

  it('keeps every AI-app button disabled when the Engine is too old', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({
      supported: false,
      connected: false,
      problem: 'adapter_failed',
    });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain(en.adapterStatus.needsUpdate);
    expect(disabled(wrapper)).toEqual(
      expect.arrayContaining([
        en.connect.claudeAdd,
        en.connect.lmAdd,
        en.connect.dataChange,
        en.connect.setUpAgain,
      ]),
    );
  });

  it('disables an AI app that is not installed and says why', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({
      claude_found: false,
      lm_studio_found: false,
    });
    const { wrapper } = await render(bridge);

    expect(disabled(wrapper)).toEqual(
      expect.arrayContaining([en.connect.claudeAdd, en.connect.lmAdd]),
    );
    expect(wrapper.text()).toContain(en.connect.claudeNotFound);
    expect(wrapper.text()).toContain(en.connect.lmNotFound);
  });

  it('shows no Claude Desktop row on Linux', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({}, { platform: 'linux-x86_64' });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).not.toContain(en.connect.claudeAdd);
    expect(wrapper.text()).toContain(en.connect.lmAdd);
  });

  it('starts the action of the button that is pressed', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview();
    const { wrapper } = await render(bridge);
    const press = async (label: string) =>
      wrapper
        .findAll('button')
        .find((button) => button.text() === label)!
        .trigger('click');

    await press(en.connect.claudeAdd);
    expect(bridge.started.at(-1)).toEqual({ kind: 'claude_desktop_add' });
    bridge.finish(finished({ action: 'claude-add', result: null }));
    await wrapper.vm.$nextTick();
    await press(en.connect.lmAdd);
    expect(bridge.started.at(-1)).toEqual({ kind: 'lm_studio_add' });
  });

  it('keeps every button disabled while an action runs', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({ connected: false, problem: 'x' });
    const { wrapper, flow } = await render(bridge);
    await flow.addLmStudio();
    await wrapper.vm.$nextTick();

    expect(disabled(wrapper)).toEqual(
      expect.arrayContaining([
        en.connect.claudeAdd,
        en.connect.lmAdd,
        en.connect.dataChange,
        en.connect.setUpAgain,
      ]),
    );
  });

  it('asks before it changes what AI apps can read, and only then changes it', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview();
    const { wrapper } = await render(bridge);
    const press = async (label: string) =>
      wrapper
        .findAll('button')
        .find((button) => button.text() === label)!
        .trigger('click');

    await press(en.connect.dataChange);
    expect(bridge.started).toEqual([]);
    expect(wrapper.find('[role="alertdialog"]').text()).toContain(
      en.connect.dataShare,
    );
    await press(en.connect.dataCancel);
    expect(wrapper.find('[role="alertdialog"]').exists()).toBe(false);

    await press(en.connect.dataChange);
    await press(en.connect.dataToShare);
    expect(bridge.started).toEqual([{ kind: 'data_use', mode: 'share' }]);
  });

  it('offers the withhold mode when AI apps get all data', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({ data_use: 'share' });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).toContain(en.connect.dataShare);
    await wrapper
      .findAll('button')
      .find((button) => button.text() === en.connect.dataChange)!
      .trigger('click');
    expect(buttons(wrapper)).toContain(en.connect.dataToWithhold);
  });

  it('shows the lines for other AI apps only when the row is opened', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview();
    bridge.lines = '{"mcpServers": {"a": {}}}';
    const { wrapper } = await render(bridge);
    const row = wrapper.find('details.other');
    expect(wrapper.find('.lines').text()).toBe('');

    (row.element as HTMLDetailsElement).open = true;
    await row.trigger('toggle');
    await new Promise((resolve) => setTimeout(resolve));

    expect(wrapper.find('.lines').text()).toBe('{"mcpServers": {"a": {}}}');
    expect(wrapper.text()).toContain(en.connect.otherAbout);
  });

  it('says when the lines are not available', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview();
    bridge.linesFail = true;
    const { wrapper } = await render(bridge);
    const row = wrapper.find('details.other');

    (row.element as HTMLDetailsElement).open = true;
    await row.trigger('toggle');
    await new Promise((resolve) => setTimeout(resolve));

    expect(wrapper.text()).toContain(en.connect.linesProblem);
  });

  it('tells the person to restart Claude Desktop, and how on Windows', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({}, { platform: 'windows-x86_64' });
    const { wrapper, flow } = await render(bridge);
    await flow.addClaudeDesktop();
    bridge.finish(finished({ action: 'claude-add', result: null }));
    await wrapper.vm.$nextTick();

    expect(wrapper.text()).toContain(en.done['claude-add']);
    expect(wrapper.text()).toContain(en.done.claudeRestart);
    expect(wrapper.text()).toContain(en.done.claudeRestartWindows);
  });

  it('does not explain the Windows quit on a Mac', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({}, { platform: 'macos-aarch64' });
    const { wrapper, flow } = await render(bridge);
    await flow.addClaudeDesktop();
    bridge.finish(finished({ action: 'claude-add', result: null }));
    await wrapper.vm.$nextTick();

    expect(wrapper.text()).toContain(en.done.claudeRestart);
    expect(wrapper.text()).not.toContain(en.done.claudeRestartWindows);
  });

  it('tells the person to restart the AI app after a data-use change', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview();
    const { wrapper, flow } = await render(bridge);
    flow.askDataUse('share');
    await flow.changeDataUse();
    bridge.finish(
      finished({ action: 'data-use', result: { data_use: 'share' } }),
    );
    await wrapper.vm.$nextTick();

    expect(wrapper.text()).toContain(en.done.dataUseRestart);
    expect(wrapper.text()).toContain(
      en.done['data-use'].replace('{mode}', en.done.dataUseShare),
    );
  });

  it('says in plain words why a setup after an install did not finish', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview();
    const { wrapper, flow } = await render(bridge);
    await flow.addAdapter();
    bridge.finish(
      finished({
        action: 'adapter-add',
        result: {
          adapter: true,
          adapter_setup: { outcome: 'service_not_running', detail: 'no' },
        },
      }),
    );
    await wrapper.vm.$nextTick();

    expect(wrapper.text()).toContain(en.done.adapterNotReady);
    expect(wrapper.text()).toContain(en.adapterOutcome.service_not_running);
  });

  it('says in plain words why a setup that the person asked for failed', async () => {
    const bridge = new FakeBridge();
    bridge.next = adapterOverview({ connected: false, problem: 'x' });
    const { wrapper, flow } = await render(bridge);
    await flow.setUpAdapter();
    bridge.finish(
      finished({
        action: 'adapter-setup',
        ok: false,
        problem: {
          reason: 'adapter_setup_failed',
          detail: 'no_credential: nothing',
        },
      }),
    );
    await wrapper.vm.$nextTick();

    expect(wrapper.text()).toContain(en.adapterOutcome.no_credential);
  });

  it('has no adapter part for an Engine without the adapter', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a15', adapter: false },
      installed_is: 'same',
      newest: '0.2.0a15',
    });
    const { wrapper } = await render(bridge);

    expect(wrapper.text()).not.toContain(en.connect.heading);
  });
});

describe('the documentation button', () => {
  function documentationButtons(wrapper: Wrapper) {
    return wrapper
      .findAll('button')
      .filter((button) => button.text() === en.documentation.open);
  }

  it('is in the Engine panel and the Desktop app panel and opens the website', async () => {
    const bridge = new FakeBridge();
    const { wrapper } = await render(bridge);
    const engine = wrapper.findAll('details.program')[0]!;
    const desktop = wrapper.findAll('details.program')[1]!;
    expect(
      engine
        .findAll('button')
        .some((button) => button.text() === en.documentation.open),
    ).toBe(true);
    expect(
      desktop
        .findAll('button')
        .some((button) => button.text() === en.documentation.open),
    ).toBe(true);

    await documentationButtons(wrapper)[0]!.trigger('click');
    await wrapper.vm.$nextTick();

    expect(bridge.documentationOpened).toBe(1);
    expect(wrapper.text()).not.toContain('https://example.test/docs/');
  });

  it('shows the address when the browser does not open', async () => {
    const bridge = new FakeBridge();
    bridge.documentationRefused = true;
    const { wrapper } = await render(bridge);

    await documentationButtons(wrapper)[0]!.trigger('click');
    await new Promise((resolve) => setTimeout(resolve));
    await wrapper.vm.$nextTick();

    expect(wrapper.text()).toContain(
      en.documentation.notOpened.replace(
        '{address}',
        'https://example.test/docs/',
      ),
    );
  });

  it('shows once more after an install finishes, and not after a removal', async () => {
    const bridge = new FakeBridge();
    const { wrapper, flow } = await render(bridge);
    const before = documentationButtons(wrapper).length;

    await flow.install();
    bridge.finish(finished({ action: 'install' }));
    await wrapper.vm.$nextTick();
    expect(documentationButtons(wrapper).length).toBe(before + 1);

    bridge.finish(finished({ action: 'remove' }));
    await wrapper.vm.$nextTick();
    expect(documentationButtons(wrapper).length).toBe(before);
  });
});

describe("the Engine's controls", () => {
  async function installed(running: boolean, loginStart = true) {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
    });
    bridge.service = { running, login_start: loginStart };
    return { bridge, ...(await render(bridge)) };
  }
  const controls = (wrapper: Wrapper) => wrapper.get('.service-controls');
  const button = (wrapper: Wrapper, name: string) =>
    controls(wrapper)
      .findAll('button')
      .find((found) => found.text() === name)!;
  const enabled = (wrapper: Wrapper) =>
    controls(wrapper)
      .findAll('button')
      .filter((found) => found.attributes('disabled') === undefined)
      .map((found) => found.text());

  it('are absent without an Engine', async () => {
    const { wrapper } = await render(new FakeBridge());

    expect(wrapper.find('.service-controls').exists()).toBe(false);
  });

  it('offer to stop and restart a running Engine', async () => {
    const { wrapper } = await installed(true);

    expect(controls(wrapper).text()).toContain(en.engine.running);
    expect(wrapper.find('summary .state.service').text()).toBe(
      en.engine.running,
    );
    expect(enabled(wrapper)).toEqual([en.engine.stop, en.engine.restart]);
  });

  it('offer to start a stopped Engine, and open its panel', async () => {
    const { wrapper } = await installed(false);

    expect(wrapper.find('details.program').attributes('open')).toBeDefined();
    expect(enabled(wrapper)).toEqual([en.engine.start]);
  });

  it('start, stop and restart the Engine without forcing', async () => {
    const stopped = await installed(false);
    await button(stopped.wrapper, en.engine.start).trigger('click');
    expect(stopped.bridge.started).toEqual([{ kind: 'service_start' }]);

    const first = await installed(true);
    await button(first.wrapper, en.engine.stop).trigger('click');
    expect(first.bridge.started).toEqual([
      { kind: 'service_stop', force: false },
    ]);

    const second = await installed(true);
    await button(second.wrapper, en.engine.restart).trigger('click');
    expect(second.bridge.started).toEqual([
      { kind: 'service_restart', force: false },
    ]);
  });

  it('show the sign-in choice and change it', async () => {
    const { bridge, wrapper } = await installed(true, false);
    const box = controls(wrapper).get('input[type=checkbox]');
    expect((box.element as unknown as { checked: boolean }).checked).toBe(
      false,
    );

    await box.setValue(true);

    expect(bridge.started).toEqual([{ kind: 'login_start', enabled: true }]);
  });

  it.each([
    ['service_stop', 'service-stop', en.stopBusy],
    ['service_restart', 'service-restart', en.restartBusy],
  ] as const)(
    'ask before %s while a refresh runs',
    async (kind, action, words) => {
      const { bridge, wrapper, flow } = await installed(true);
      await button(
        wrapper,
        kind === 'service_stop' ? en.engine.stop : en.engine.restart,
      ).trigger('click');
      bridge.finish(
        finished({
          action,
          ok: false,
          problem: { reason: 'busy', detail: '' },
          result: null,
        }),
      );
      await flushPromises();

      expect(wrapper.text()).toContain(words.question);
      expect(wrapper.text()).toContain(words.body);
      const confirm = wrapper
        .get('[role=alertdialog]')
        .findAll('button')
        .find((found) => found.text() === words.confirm)!;
      await confirm.trigger('click');
      expect(bridge.started.at(-1)).toEqual({ kind, force: true });
      expect(flow.state.phase).toBe('working');
    },
  );

  it('say when the state cannot be read, and read it again', async () => {
    const bridge = new FakeBridge();
    bridge.next = overview({
      installed: { version: '0.2.0a14', adapter: false },
      installed_is: 'same',
    });
    bridge.serviceFails = true;
    const { wrapper } = await render(bridge);
    expect(controls(wrapper).text()).toContain(en.engine.unread);
    expect(enabled(wrapper)).toEqual([en.engine.checkAgain]);

    bridge.serviceFails = false;
    await button(wrapper, en.engine.checkAgain).trigger('click');
    await flushPromises();

    expect(controls(wrapper).text()).toContain(en.engine.running);
  });

  it('read the state again when the window gets the focus', async () => {
    const { bridge, wrapper } = await installed(true);
    bridge.service = { running: false, login_start: true };

    window.dispatchEvent(new Event('focus'));
    await flushPromises();

    expect(controls(wrapper).text()).toContain(en.engine.stopped);
    wrapper.unmount();
  });
});
