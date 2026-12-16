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
  return [
    { what: t('done.keptData'), where: text(record.data_folder) },
    { what: t('done.keptSettings'), where: text(record.settings_folder) },
    { what: t('done.keptLog'), where: text(record.log_folder) },
  ];
});
const adapterReady = computed(
  () =>
    ['install', 'update', 'adapter-add'].includes(finished.value.action) &&
    result.value.adapter === true,
);
</script>

<template>
  <section aria-labelledby="done-heading">
    <h2 id="done-heading">{{ summary }}</h2>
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
    <p v-if="adapterReady">
      {{ t('done.adapterSetup', { command: 'ian-mcp setup' }) }}
    </p>
    <p v-if="finished.path_changed">
      {{ t('done.newTerminal') }}
    </p>
    <div class="actions">
      <button type="button" @click="flow.load()">
        {{ t('done.back') }}
      </button>
    </div>
  </section>
</template>
