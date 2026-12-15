<script setup lang="ts">
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages, type MessageKey } from '../i18n.ts';

const flow = inject(flowKey)!;
const { t } = useMessages();
const finished = computed(() => flow.state.finished!);
const result = computed(() => finished.value.result ?? {});
const text = (value: unknown) => (typeof value === 'string' ? value : '');

const summary = computed(() =>
  t(`done.${finished.value.action}` as MessageKey, {
    version: text(result.value.engine_version),
  }),
);
const kept = computed(() => {
  const folders = result.value.kept;
  if (typeof folders !== 'object' || folders === null) return null;
  const record = folders as Record<string, unknown>;
  return t('done.kept', {
    settings: text(record.settings_folder),
    data: text(record.data_folder),
    logs: text(record.log_folder),
  });
});
const adapterReady = computed(
  () =>
    ['install', 'update', 'adapter-add'].includes(finished.value.action) &&
    result.value.adapter === true,
);
</script>

<template>
  <section aria-labelledby="done-heading">
    <h2 id="done-heading">{{ t('done.heading') }}</h2>
    <p>{{ summary }}</p>
    <p v-if="kept">{{ kept }}</p>
    <p v-if="adapterReady">
      {{ t('done.adapterSetup', { command: 'ian-mcp setup' }) }}
    </p>
    <p v-if="finished.path_changed">
      {{ t('done.newTerminal', { command: 'ian' }) }}
    </p>
    <div class="actions">
      <button type="button" class="primary" @click="flow.load()">
        {{ t('done.back') }}
      </button>
    </div>
  </section>
</template>
