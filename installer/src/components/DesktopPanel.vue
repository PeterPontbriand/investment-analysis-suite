<script setup lang="ts">
// The desktop app's row: install, update and remove it. Every button stays visible and is disabled when it cannot work.
import { computed, inject, ref, useId, watch } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import ActionStatus from './ActionStatus.vue';

const flow = inject(flowKey)!;
const { t } = useMessages();
const state = flow.state;
const desktop = computed(() => state.overview!.desktop);
const engineInstalled = computed(() => state.overview!.installed !== null);
const listed = computed(() => desktop.value.newest !== null);
const installed = computed(() => desktop.value.installed);
const blocked = flow.running;

// What stops an install or an update, in words; empty when nothing does.
const reason = computed(() => {
  if (!listed.value) return '';
  if (!desktop.value.available) return t('programs.desktopNotAvailable');
  if (!engineInstalled.value) return t('programs.desktopNeedsEngineAny');
  if (!desktop.value.engine_ok)
    return t('programs.desktopNeedsEngine', {
      version: desktop.value.minimum_engine ?? '',
    });
  return '';
});
const canChange = computed(() => listed.value && reason.value === '');

const working = computed(
  () =>
    blocked.value &&
    ['app_install', 'app_update', 'app_remove', 'remove_all'].includes(
      state.action?.kind ?? '',
    ),
);
const stateText = computed(() => {
  if (working.value) return t('programs.stateWorking');
  if (!installed.value) return t('programs.stateNotInstalled');
  if (desktop.value.installed_is === 'older') return t('programs.stateUpdate');
  if (desktop.value.installed_is === 'same') return t('programs.stateUpToDate');
  return t('programs.stateInstalled');
});
const stateClass = computed(() =>
  working.value
    ? 'working'
    : installed.value && desktop.value.installed_is === 'older'
      ? 'attention'
      : '',
);
const versions = computed(() => {
  const latest = desktop.value.newest;
  const have = installed.value?.version;
  if (have && latest)
    return t('programs.versions', { installed: have, latest });
  if (have) return t('programs.versionsOnly', { installed: have });
  return latest ? t('programs.versionsNew', { latest }) : '';
});

// Open starts the app. It stays visible and is disabled while there is nothing to open.
const openNote = ref('');
const openHelp = useId();
async function openApp(): Promise<void> {
  openNote.value = '';
  try {
    if ((await flow.openDesktop()) === 'already_running')
      openNote.value = t('programs.openAlready');
  } catch {
    openNote.value = t('programs.openFailed');
  }
}

// The panel starts open when it needs attention. While the Engine is missing, only the Engine panel is open.
const open = ref(
  engineInstalled.value &&
    (installed.value === null ||
      desktop.value.installed_is === 'older' ||
      state.phase !== 'idle'),
);
watch(
  () => state.phase,
  (phase) => {
    if (phase !== 'idle' && state.action?.kind.startsWith('app_'))
      open.value = true;
  },
);
const panel = ref<{ open: boolean } | null>(null);
const onToggle = () => {
  open.value = panel.value?.open ?? open.value;
};
</script>

<template>
  <div class="program-frame">
    <!-- Beside the panel's title row, not inside it: a button in a summary cannot be reached well. -->
    <span
      class="open-app"
      :title="installed ? undefined : t('programs.openNotInstalled')"
    >
      <button
        type="button"
        class="open-desktop"
        :disabled="!installed || blocked"
        :aria-describedby="installed ? undefined : openHelp"
        @click="openApp"
      >
        {{ t('programs.open') }}
      </button>
    </span>
    <span v-if="!installed" :id="openHelp" class="visually-hidden">{{
      t('programs.openNotInstalled')
    }}</span>
    <details ref="panel" class="program" :open="open" @toggle="onToggle">
      <summary>
        <h3 id="desktop-name">{{ t('programs.desktopName') }}</h3>
        <span class="state" :class="stateClass">{{ stateText }}</span>
      </summary>

      <ActionStatus part="desktop" />
      <p v-if="openNote" class="notice" role="status">{{ openNote }}</p>

      <p>{{ t('programs.desktopAbout') }}</p>
      <p v-if="reason" class="notice">{{ reason }}</p>
      <p v-if="desktop.installed_is === 'newer'">
        {{ t('programs.desktopIsNewer') }}
      </p>
      <p class="note">{{ t('programs.desktopOpen') }}</p>

      <div class="row">
        <p v-if="versions" class="versions">{{ versions }}</p>
        <div class="actions">
          <template v-if="!state.confirmingRemoveDesktop">
            <button
              v-if="!installed"
              type="button"
              :disabled="blocked || !canChange"
              @click="flow.installDesktop()"
            >
              {{ t('programs.installDesktop') }}
            </button>
            <template v-else>
              <button
                type="button"
                :disabled="
                  blocked || !canChange || desktop.installed_is !== 'older'
                "
                @click="flow.updateDesktop()"
              >
                {{ t('programs.updateDesktop') }}
              </button>
              <button
                type="button"
                class="secondary"
                :disabled="blocked"
                @click="flow.askRemoveDesktop()"
              >
                {{ t('programs.removeDesktop') }}
              </button>
            </template>
          </template>
        </div>
      </div>
      <div
        v-if="state.confirmingRemoveDesktop"
        class="confirm"
        role="alertdialog"
        aria-labelledby="confirm-desktop-question"
      >
        <p id="confirm-desktop-question">
          <strong>{{ t('confirmRemoveDesktop.question') }}</strong>
        </p>
        <p>{{ t('confirmRemoveDesktop.kept') }}</p>
        <div class="actions">
          <button type="button" @click="flow.removeDesktop()">
            {{ t('confirmRemoveDesktop.remove') }}
          </button>
          <button type="button" class="secondary" @click="flow.keepDesktop()">
            {{ t('confirmRemoveDesktop.keep') }}
          </button>
        </div>
      </div>
    </details>
  </div>
</template>
