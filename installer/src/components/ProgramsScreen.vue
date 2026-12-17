<script setup lang="ts">
import { computed, inject, ref, watch } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import ActionStatus from './ActionStatus.vue';
import DesktopPanel from './DesktopPanel.vue';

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

// The short state in the panel's title row.
const engineState = computed(() => {
  const engine = installed.value;
  if (!engine) return t('programs.stateNotInstalled');
  if (overview.value.installed_is === 'older')
    return t('programs.stateUpdate', { version: engine.version });
  if (overview.value.installed_is === 'same')
    return t('programs.stateUpToDate', { version: engine.version });
  return t('programs.stateInstalled', { version: engine.version });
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
// The panel element; its open attribute changes when the person opens or closes it.
const enginePanel = ref<{ open: boolean } | null>(null);
const onToggle = () => {
  engineOpen.value = enginePanel.value?.open ?? engineOpen.value;
};
</script>

<template>
  <section aria-labelledby="programs-heading">
    <p>{{ t('programs.suiteAbout') }}</p>
    <p v-if="flow.installerWaiting.value" class="installer-waiting">
      {{ t('programs.installerWaiting') }}
      <button
        type="button"
        class="installer-update"
        :disabled="running"
        @click="flow.showInstallerUpdate()"
      >
        {{ t('programs.installerLink') }}
      </button>
    </p>
    <h2 id="programs-heading">{{ t('programs.heading') }}</h2>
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
        <span class="state">{{ engineState }}</span>
      </summary>

      <ActionStatus part="engine" />

      <p>
        {{ t(installed ? 'programs.engineAbout' : 'programs.engineAboutNew') }}
      </p>
      <p>
        <span v-if="installed">{{
          t('programs.installed', { version: installed.version })
        }}</span>
        <span v-else>{{ t('programs.notInstalled') }}</span>
        <span v-if="overview.newest" class="newest">{{
          t('programs.newest', { version: overview.newest })
        }}</span>
      </p>

      <template v-if="!installed && listed">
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
      </template>

      <template v-else-if="installed && listed">
        <p v-if="overview.installed_is === 'same'">
          {{ t('programs.upToDate') }}
        </p>
        <p v-else-if="overview.installed_is === 'newer'">
          {{ t('programs.installedIsNewer') }}
        </p>
        <div v-if="!state.confirmingRemove" class="actions">
          <button
            v-if="overview.installed_is === 'older'"
            type="button"
            :disabled="running"
            @click="flow.update()"
          >
            {{ t('programs.update') }}
          </button>
          <button type="button" :disabled="running" @click="flow.askRemove()">
            {{ t('programs.remove') }}
          </button>
        </div>
        <div
          v-else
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
            <button type="button" @click="flow.keepEngine()">
              {{ t('confirmRemove.keep') }}
            </button>
          </div>
        </div>
      </template>
      <p class="folder">
        {{ t('programs.folder', { folder: overview.runtime_folder }) }}
      </p>
      <section
        v-if="installed && (overview.adapter_available || installed.adapter)"
        class="part"
        aria-labelledby="adapter-name"
      >
        <h4 id="adapter-name">{{ t('programs.adapterName') }}</h4>
        <ActionStatus part="adapter" />
        <p>{{ t('programs.adapterAbout') }}</p>
        <p>{{ t('programs.adapterUsers') }}</p>
        <p>
          {{
            installed.adapter
              ? t('programs.adapterInstalled')
              : t('programs.adapterNotInstalled')
          }}
        </p>
        <p v-if="!installed.adapter && listed && !current">
          {{ t('programs.adapterNeedsUpdate') }}
        </p>
        <div v-if="listed" class="actions">
          <button
            v-if="installed.adapter"
            type="button"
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
      </section>
    </details>

    <DesktopPanel />
  </section>
</template>
