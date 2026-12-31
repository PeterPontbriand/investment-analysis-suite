<script setup lang="ts">
// The adapter's panel part that connects AI apps: its state, one row for each AI app, and what AI apps may read.
import { computed, inject, ref } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import type { DataUseMode } from '../types.ts';

const flow = inject(flowKey)!;
const { t, has, dynamic } = useMessages();
const state = flow.state;
const running = flow.running;
const adapter = computed(() => state.overview!.adapter!);
// Claude Desktop exists for Windows and macOS only.
const hasClaude = computed(
  () => !(state.overview?.platform ?? '').startsWith('linux'),
);

const statusText = computed(() => {
  if (adapter.value.connected) return t('adapterStatus.ready');
  if (!adapter.value.supported) return t('adapterStatus.needsUpdate');
  const code = adapter.value.problem ?? '';
  return has(`adapterStatus.${code}`)
    ? dynamic(`adapterStatus.${code}`)
    : t('adapterStatus.other');
});

// The mode now kept, and the one that the Change button asks about.
const mode = computed<DataUseMode>(() => adapter.value.data_use ?? 'withhold');
const otherMode = computed<DataUseMode>(() =>
  mode.value === 'share' ? 'withhold' : 'share',
);
const modeText = (value: DataUseMode) =>
  t(value === 'share' ? 'connect.dataShare' : 'connect.dataWithhold');

const blocked = computed(() => running.value || !adapter.value.supported);

// The lines for other AI apps are read when the person opens the row, because reading them runs the setup.
const lines = ref('');
const linesProblem = ref(false);
const copied = ref(false);
async function openOther(event: { target: unknown }): Promise<void> {
  if (!(event.target as { open?: boolean }).open || lines.value) return;
  try {
    lines.value = await flow.adapterLines();
    linesProblem.value = false;
  } catch {
    linesProblem.value = true;
  }
}
async function copy(): Promise<void> {
  try {
    await globalThis.navigator.clipboard.writeText(lines.value);
    copied.value = true;
  } catch {
    copied.value = false;
  }
}
</script>

<template>
  <div class="connect">
    <div class="section">
      <div class="row">
        <p
          class="adapter-status"
          :class="{ trouble: !adapter.connected }"
          role="status"
        >
          {{ statusText }}
        </p>
        <div class="actions">
          <button
            type="button"
            class="secondary"
            :disabled="running || adapter.connected || !adapter.supported"
            @click="flow.setUpAdapter()"
          >
            {{ t('connect.setUpAgain') }}
          </button>
        </div>
      </div>
      <p>{{ t('connect.permissions') }}</p>
    </div>

    <div class="section">
      <h5>{{ t('connect.heading') }}</h5>
      <div v-if="hasClaude" class="row host">
        <div>
          <h6>{{ t('connect.claudeName') }}</h6>
          <p v-if="!adapter.claude_found" class="hint">
            {{ t('connect.claudeNotFound') }}
          </p>
          <p v-else-if="adapter.claude_added" class="hint">
            {{ t('connect.claudeAdded') }}
          </p>
        </div>
        <div class="actions">
          <button
            type="button"
            :disabled="blocked || !adapter.claude_found"
            @click="flow.addClaudeDesktop()"
          >
            {{ t('connect.claudeAdd') }}
          </button>
        </div>
      </div>
      <div class="row host">
        <div>
          <h6>{{ t('connect.lmName') }}</h6>
          <p class="hint">
            {{
              adapter.lm_studio_found
                ? t('connect.lmAbout')
                : t('connect.lmNotFound')
            }}
          </p>
        </div>
        <div class="actions">
          <button
            type="button"
            :disabled="blocked || !adapter.lm_studio_found"
            @click="flow.addLmStudio()"
          >
            {{ t('connect.lmAdd') }}
          </button>
        </div>
      </div>
      <details class="host other" @toggle="openOther">
        <summary>{{ t('connect.otherName') }}</summary>
        <p>{{ t('connect.otherAbout') }}</p>
        <p v-if="linesProblem" class="hint">{{ t('connect.linesProblem') }}</p>
        <template v-else>
          <pre class="lines">{{ lines }}</pre>
          <div class="actions">
            <button
              type="button"
              class="secondary"
              :disabled="!lines"
              @click="copy()"
            >
              {{ copied ? t('connect.copied') : t('connect.copy') }}
            </button>
          </div>
        </template>
      </details>
    </div>

    <div class="section">
      <h5>{{ t('connect.dataHeading') }}</h5>
      <div class="row">
        <p>{{ modeText(mode) }}</p>
        <div v-if="!state.confirmingDataUse" class="actions">
          <button
            type="button"
            class="secondary"
            :disabled="blocked"
            @click="flow.askDataUse(otherMode)"
          >
            {{ t('connect.dataChange') }}
          </button>
        </div>
      </div>
      <div
        v-if="state.confirmingDataUse"
        class="confirm"
        role="alertdialog"
        aria-labelledby="data-use-question"
      >
        <p id="data-use-question">
          <strong>{{ modeText(state.confirmingDataUse) }}</strong>
        </p>
        <div class="actions">
          <button type="button" @click="flow.changeDataUse()">
            {{
              t(
                state.confirmingDataUse === 'share'
                  ? 'connect.dataToShare'
                  : 'connect.dataToWithhold',
              )
            }}
          </button>
          <button type="button" class="secondary" @click="flow.keepDataUse()">
            {{ t('connect.dataCancel') }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
