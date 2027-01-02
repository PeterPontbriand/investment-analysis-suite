<script setup lang="ts">
import { computed, inject, ref, watch } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import ActionStatus from './ActionStatus.vue';
import AdapterConnect from './AdapterConnect.vue';
import DataUpdate from './DataUpdate.vue';
import DesktopPanel from './DesktopPanel.vue';
import EngineControls from './EngineControls.vue';
import EngineFacts from './EngineFacts.vue';

const flow = inject(flowKey)!;
const { t } = useMessages();
const state = flow.state;
const overview = computed(() => state.overview!);
const installed = computed(() => overview.value.installed);
const listed = computed(() => overview.value.newest !== null);
const current = computed(
  () =>
    overview.value.installed_is === 'same' ||
    overview.value.installed_is === 'newer',
);
// While an action runs or waits for an answer, no other action can start.
const running = flow.running;
const desktopInstalled = computed(
  () => overview.value.desktop.installed !== null,
);

// The kind of the action that runs now, or an empty text when none runs.
const runningKind = computed(() =>
  running.value ? (state.action?.kind ?? '') : '',
);
const engineWorking = computed(() =>
  [
    'install',
    'update',
    'remove',
    'remove_all',
    'service_start',
    'service_stop',
    'service_restart',
    'login_start',
  ].includes(runningKind.value),
);
const adapterWorking = computed(() =>
  [
    'adapter_add',
    'adapter_remove',
    'adapter_setup',
    'claude_desktop_add',
    'lm_studio_add',
    'data_use',
  ].includes(runningKind.value),
);

// The short state in the panel's title row.
const engineState = computed(() => {
  if (engineWorking.value) return t('programs.stateWorking');
  if (!installed.value) return t('programs.stateNotInstalled');
  if (overview.value.installed_is === 'older') return t('programs.stateUpdate');
  if (overview.value.installed_is === 'same')
    return t('programs.stateUpToDate');
  return t('programs.stateInstalled');
});
const engineStateClass = computed(() =>
  engineWorking.value
    ? 'working'
    : overview.value.installed_is === 'older' && installed.value
      ? 'attention'
      : '',
);
const adapterState = computed(() =>
  adapterWorking.value
    ? t('programs.stateWorking')
    : installed.value?.adapter
      ? t('programs.stateInstalled')
      : t('programs.stateNotInstalled'),
);

// The versions line: what is installed and the latest version in the list.
const versions = computed(() => {
  const latest = overview.value.newest;
  const have = installed.value?.version;
  if (have && latest)
    return t('programs.versions', { installed: have, latest });
  if (have) return t('programs.versionsOnly', { installed: have });
  return latest ? t('programs.versionsNew', { latest }) : '';
});

// A panel starts open when it needs attention.
const needsAttention = computed(
  () =>
    !installed.value ||
    overview.value.installed_is === 'older' ||
    state.phase !== 'idle',
);
const engineOpen = ref(needsAttention.value);
watch(
  () => state.phase,
  (phase) => {
    // Only an action of the Engine or its adapter opens this panel; the desktop app has its own panel.
    const kind = state.action?.kind ?? '';
    const other = kind.startsWith('app_') || kind === 'self_update';
    if (phase !== 'idle' && !other) engineOpen.value = true;
  },
);
// Data that needs its update needs attention too.
watch(
  () => state.data?.upgrade_needed,
  (needed) => {
    if (needed) engineOpen.value = true;
  },
);
// A stopped Engine needs attention too; its state arrives after the panel is drawn.
watch(
  () => state.service?.running,
  (isRunning) => {
    if (isRunning === false) engineOpen.value = true;
  },
);
// The panel element; its open attribute changes when the person opens or closes it.
const enginePanel = ref<{ open: boolean } | null>(null);
const onToggle = () => {
  engineOpen.value = enginePanel.value?.open ?? engineOpen.value;
};
</script>

<template>
  <section aria-labelledby="page-heading">
    <p>{{ t('programs.suiteAbout') }}</p>
    <p v-if="overview.suite.update_failed" class="notice" role="alert">
      {{
        t('programs.installerNotUpdated', {
          current: overview.suite.version,
          newest: overview.suite.newest ?? '',
        })
      }}
    </p>
    <div v-if="flow.installerWaiting.value" class="banner">
      <p>{{ t('programs.installerWaiting') }}</p>
      <button
        type="button"
        class="installer-update"
        :disabled="running"
        @click="flow.showInstallerUpdate()"
      >
        {{ t('programs.installerLink') }}
      </button>
    </div>
    <p v-if="!listed" class="notice" role="alert">
      {{ t('programs.noList') }}
      <button type="button" :disabled="running" @click="flow.load()">
        {{ t('programs.tryAgain') }}
      </button>
    </p>

    <details
      ref="enginePanel"
      class="program"
      :open="engineOpen"
      @toggle="onToggle"
    >
      <summary>
        <h3 id="engine-name">{{ t('programs.engineName') }}</h3>
        <span class="state" :class="engineStateClass">{{ engineState }}</span>
        <span v-if="state.data?.upgrade_needed" class="state attention">{{
          t('dataUpdate.state')
        }}</span>
        <span
          v-if="installed && state.service"
          class="state service"
          :class="{ attention: !state.service.running }"
          >{{
            state.service.running ? t('engine.running') : t('engine.stopped')
          }}</span
        >
      </summary>

      <ActionStatus part="engine" />
      <DataUpdate v-if="installed" />

      <p>
        {{ t(installed ? 'programs.engineAbout' : 'programs.engineAboutNew') }}
      </p>
      <div class="row">
        <p v-if="versions" class="versions">{{ versions }}</p>
        <div class="actions">
          <template v-if="installed && listed && !state.confirmingRemove">
            <button
              type="button"
              :disabled="running || overview.installed_is !== 'older'"
              @click="flow.update()"
            >
              {{ t('programs.update') }}
            </button>
            <button
              type="button"
              class="secondary"
              :disabled="running"
              @click="flow.askRemove()"
            >
              {{ t('programs.remove') }}
            </button>
          </template>
        </div>
      </div>
      <p v-if="installed && listed && overview.installed_is === 'newer'">
        {{ t('programs.installedIsNewer') }}
      </p>
      <div
        v-if="installed && listed && state.confirmingRemove"
        class="confirm"
        role="alertdialog"
        aria-labelledby="confirm-question"
      >
        <template v-if="desktopInstalled">
          <p id="confirm-question">
            <strong>{{ t('confirmRemoveAll.question') }}</strong>
          </p>
          <p>{{ t('confirmRemoveAll.reason') }}</p>
          <p>{{ t('confirmRemoveAll.kept') }}</p>
        </template>
        <template v-else>
          <p id="confirm-question">
            <strong>{{ t('confirmRemove.question') }}</strong>
          </p>
          <p>{{ t('confirmRemove.kept') }}</p>
        </template>
        <div class="actions">
          <button type="button" @click="flow.remove()">
            {{
              desktopInstalled
                ? t('confirmRemoveAll.remove')
                : t('confirmRemove.remove')
            }}
          </button>
          <button type="button" class="secondary" @click="flow.keepEngine()">
            {{ t('confirmRemove.keep') }}
          </button>
        </div>
      </div>
      <p class="folder">
        {{ t('programs.folder', { folder: overview.runtime_folder }) }}
      </p>
      <div v-if="!installed && listed" class="row">
        <label class="choice">
          <input
            v-model="state.choices.loginStart"
            type="checkbox"
            :disabled="running"
          />
          {{ t('programs.loginStart') }}
        </label>
        <div class="actions">
          <button type="button" :disabled="running" @click="flow.install()">
            {{ t('programs.install') }}
          </button>
        </div>
      </div>

      <EngineControls v-if="installed" />
      <EngineFacts v-if="installed" />

      <section
        v-if="installed && (overview.adapter_available || installed.adapter)"
        class="part adapter"
        aria-labelledby="adapter-name"
      >
        <div class="row">
          <div class="part-title">
            <h4 id="adapter-name">{{ t('programs.adapterName') }}</h4>
            <span class="badge">{{ t('programs.adapterOptional') }}</span>
            <span class="state" :class="{ working: adapterWorking }">{{
              adapterState
            }}</span>
          </div>
          <div v-if="listed" class="actions">
            <button
              v-if="installed.adapter"
              type="button"
              class="secondary"
              :disabled="running || state.confirmingRemove"
              @click="flow.removeAdapter()"
            >
              {{ t('programs.removeAdapter') }}
            </button>
            <button
              v-else
              type="button"
              :disabled="running || state.confirmingRemove || !current"
              @click="flow.addAdapter()"
            >
              {{ t('programs.addAdapter') }}
            </button>
          </div>
        </div>
        <ActionStatus part="adapter" />
        <p>{{ t('programs.adapterAbout') }}</p>
        <p v-if="!installed.adapter && listed && !current">
          {{ t('programs.adapterNeedsUpdate') }}
        </p>
        <AdapterConnect v-if="installed.adapter && overview.adapter" />
      </section>
    </details>

    <DesktopPanel />
  </section>
</template>
