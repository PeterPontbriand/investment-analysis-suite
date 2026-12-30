<script setup lang="ts">
// The running or last action, shown inside the panel of the app it changes.
import { computed, inject, nextTick, ref, watch } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages, type MessageKey } from '../i18n.ts';
import DocumentationLink from './DocumentationLink.vue';

// Where this block stands: the Engine's own actions show under the Engine, the adapter's under the adapter.
const props = defineProps<{
  part: 'engine' | 'adapter' | 'desktop' | 'suite';
}>();

const flow = inject(flowKey)!;
const { t, has, dynamic } = useMessages();
const state = flow.state;
// The close question may be below the visible part of the window.
const closeQuestion = ref<{ scrollIntoView?: () => void } | null>(null);
watch(
  () => state.confirmingClose,
  async (asking) => {
    if (!asking) return;
    await nextTick();
    closeQuestion.value?.scrollIntoView?.();
  },
);
// Which panel an action belongs to.
function partOf(kind: string): 'engine' | 'adapter' | 'desktop' | 'suite' {
  if (
    [
      'adapter_add',
      'adapter_remove',
      'adapter_setup',
      'claude_desktop_add',
      'lm_studio_add',
      'data_use',
    ].includes(kind)
  )
    return 'adapter';
  if (kind === 'app_install' || kind === 'app_remove') return 'desktop';
  if (kind === 'self_update') return 'suite';
  return 'engine';
}
const here = computed(() => {
  const kind = state.action?.kind;
  return kind !== undefined && partOf(kind) === props.part;
});
const text = (value: unknown) => (typeof value === 'string' ? value : '');

const heading = computed(() =>
  state.action?.kind === 'app_install' && state.updatingApp
    ? t('working.app_update')
    : t(`working.${state.action?.kind ?? 'install'}` as MessageKey),
);
const stepText = (step: string) =>
  has(`steps.${step}`) ? dynamic(`steps.${step}`) : t('steps.other');
// Starting and stopping the Engine takes seconds, not minutes.
const quick = computed(() =>
  ['service_start', 'service_stop', 'service_restart', 'login_start'].includes(
    state.action?.kind ?? '',
  ),
);
// Stopping or restarting while a refresh runs or waits: the question to ask, or null for another action.
const busyService = computed(() => {
  if (state.action?.kind === 'service_stop') return 'stopBusy';
  if (state.action?.kind === 'service_restart') return 'restartBusy';
  return null;
});
const removing = computed(
  () => state.action?.kind === 'remove' || state.action?.kind === 'remove_all',
);

const finished = computed(() => state.finished);
const result = computed(() => finished.value?.result ?? {});
const summary = computed(() =>
  finished.value?.action === 'login-start'
    ? t(
        result.value.login_start === true
          ? 'done.loginStartOn'
          : 'done.loginStartOff',
      )
    : finished.value
      ? t(`done.${finished.value.action}` as MessageKey, {
          version: text(result.value.engine_version ?? result.value.version),
          mode: t(
            result.value.data_use === 'share'
              ? 'done.dataUseShare'
              : 'done.dataUseWithhold',
          ),
        })
      : '',
);
const kept = computed(() => {
  const folders = result.value.kept;
  if (typeof folders !== 'object' || folders === null) return null;
  const record = folders as Record<string, unknown>;
  return [
    { what: t('done.keptData'), where: text(record.data_folder) },
    { what: t('done.keptSettings'), where: text(record.settings_folder) },
    { what: t('done.keptLog'), where: text(record.log_folder) },
  ];
});
// What the setup that follows an install or an update did: it reports an outcome, and only the outcomes
// `registered` and `already_set_up` are a success.
const setupOutcome = computed(() => {
  const setup = result.value.adapter_setup;
  if (typeof setup !== 'object' || setup === null) return null;
  return text((setup as Record<string, unknown>).outcome);
});
const setupReady = computed(
  () =>
    setupOutcome.value === 'registered' ||
    setupOutcome.value === 'already_set_up',
);
const setupNotReady = computed(() =>
  setupOutcome.value === null || setupReady.value
    ? ''
    : outcomeText(setupOutcome.value),
);
function outcomeText(outcome: string): string {
  return has(`adapterOutcome.${outcome}`)
    ? dynamic(`adapterOutcome.${outcome}`)
    : t('adapterOutcome.other');
}
const onWindows = computed(() =>
  (state.overview?.platform ?? '').startsWith('windows'),
);

const problem = computed(
  () => state.problem ?? { reason: 'unexpected', detail: '' },
);
const problemText = computed(() => {
  const { reason, detail } = problem.value;
  if (reason === 'script_failed')
    return t('problem.scriptFailed', { message: detail });
  // The detail of a failed setup starts with the outcome that the adapter reported.
  if (reason === 'adapter_setup_failed')
    return outcomeText(detail.split(':')[0] ?? '');
  return has(`problem.${reason}`)
    ? dynamic(`problem.${reason}`)
    : t('problem.unexpected');
});
</script>

<template>
  <div v-if="here">
    <div
      v-if="state.confirmingClose"
      ref="closeQuestion"
      class="status trouble"
      role="alertdialog"
      aria-labelledby="close-question"
    >
      <p id="close-question">
        <strong>{{
          t(
            `confirmClose.${props.part === 'suite' ? 'installer' : props.part}` as MessageKey,
          )
        }}</strong>
      </p>
      <div class="actions">
        <button type="button" @click="flow.closeAnyway()">
          {{ t('confirmClose.close') }}
        </button>
        <button type="button" @click="flow.keepOpen()">
          {{ t('confirmClose.keepOpen') }}
        </button>
      </div>
    </div>

    <div v-if="state.phase === 'working'" class="status">
      <p>
        <strong>{{ heading }}</strong>
      </p>
      <p v-if="!quick">{{ t('working.patience') }}</p>
      <ol class="steps" aria-live="polite">
        <li v-for="(step, index) in state.steps" :key="index">
          {{ stepText(step) }}
        </li>
      </ol>
      <p v-if="!state.waiting" class="activity" role="status">
        <span class="spinner" aria-hidden="true"></span>
        {{ t('working.activity') }}
      </p>
      <div v-else class="actions">
        <button type="button" @click="flow.cancelWait()">
          {{ t('working.cancelWait') }}
        </button>
      </div>
    </div>

    <div
      v-else-if="state.phase === 'busy' && busyService"
      class="status"
      role="alertdialog"
      aria-labelledby="service-busy-question"
    >
      <p id="service-busy-question">
        <strong>{{ t(`${busyService}.question` as MessageKey) }}</strong>
      </p>
      <p>{{ t(`${busyService}.body` as MessageKey) }}</p>
      <p v-if="busyService === 'stopBusy'">{{ t('stopBusy.scheduled') }}</p>
      <div class="actions">
        <button type="button" @click="flow.forceEngine()">
          {{ t(`${busyService}.confirm` as MessageKey) }}
        </button>
        <button type="button" class="secondary" @click="flow.later()">
          {{ t(`${busyService}.keep` as MessageKey) }}
        </button>
      </div>
    </div>

    <div v-else-if="state.phase === 'busy'" class="status" role="alert">
      <p>
        <strong>{{ t('busy.heading') }}</strong>
      </p>
      <p>{{ removing ? t('busy.remove') : t('busy.update') }}</p>
      <div class="actions">
        <button
          v-if="removing"
          type="button"
          @click="flow.stopRefreshAndRemove()"
        >
          {{ t('busy.stopAndRemove') }}
        </button>
        <button v-else type="button" @click="flow.waitForRefresh()">
          {{ t('busy.wait') }}
        </button>
        <button type="button" @click="flow.later()">
          {{ t('busy.later') }}
        </button>
      </div>
    </div>

    <div v-else-if="state.phase === 'done'" class="status done" role="status">
      <p>
        <strong>{{ summary }}</strong>
      </p>
      <template v-if="kept">
        <p>{{ t('done.kept') }}</p>
        <table class="folders">
          <thead>
            <tr>
              <th scope="col">{{ t('done.keptWhat') }}</th>
              <th scope="col">{{ t('done.keptWhere') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="row in kept" :key="row.what">
              <th scope="row">{{ row.what }}</th>
              <td>
                <code>{{ row.where }}</code>
              </td>
            </tr>
          </tbody>
        </table>
        <p>{{ t('done.keptReuse') }}</p>
      </template>
      <p v-if="setupReady">{{ t('done.adapterReady') }}</p>
      <template v-if="setupNotReady">
        <p>{{ t('done.adapterNotReady') }}</p>
        <p>{{ setupNotReady }}</p>
      </template>
      <template v-if="finished?.action === 'claude-add'">
        <p>{{ t('done.claudeRestart') }}</p>
        <p v-if="onWindows">{{ t('done.claudeRestartWindows') }}</p>
      </template>
      <p v-if="finished?.action === 'lmstudio-add'">
        {{ t('done.lmstudioConfirm') }}
      </p>
      <p v-if="finished?.action === 'data-use'">
        {{ t('done.dataUseRestart') }}
      </p>
      <p v-if="finished?.path_changed">
        {{ t('done.newTerminal') }}
      </p>
      <DocumentationLink
        v-if="
          finished?.ok &&
          ['install', 'update', 'app-install'].includes(finished.action)
        "
      />
    </div>

    <div v-else-if="state.phase === 'problem'" class="status trouble">
      <p>
        <strong>{{ t('problem.heading') }}</strong>
      </p>
      <p role="alert">{{ problemText }}</p>
      <p v-if="finished?.log" class="folder">
        {{ t('problem.logFile', { path: finished.log }) }}
      </p>
      <div class="actions">
        <button type="button" @click="flow.tryAgain()">
          {{ t('problem.tryAgain') }}
        </button>
        <button
          v-if="finished?.log && state.details === null"
          type="button"
          @click="flow.showDetails()"
        >
          {{ t('problem.showDetails') }}
        </button>
      </div>
      <pre v-if="state.details !== null" class="details">{{
        state.details || problem.detail
      }}</pre>
    </div>
  </div>
</template>
