<script setup lang="ts">
import { computed, inject, onMounted, ref } from 'vue';
import { useRequest } from '../care.ts';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import CareProblem from './CareProblem.vue';
import DocumentationLink from './DocumentationLink.vue';

const flow = inject(flowKey)!;
const { t } = useMessages();
const installed = computed(() => !!flow.state.overview?.installed);
const folder = ref('');
const folderFailed = ref(false);
const report = ref('');
const engineFolder = ref('');
const engineFolderFailed = ref(false);
const making = useRequest();

onMounted(async () => {
  folder.value = await flow.logFolder().catch(() => '');
  engineFolder.value = await flow.engineLogFolder().catch(() => '');
});

async function make(): Promise<void> {
  report.value = '';
  await making.run(async () => {
    report.value = (await flow.change({ kind: 'diagnostics' })) as string;
  });
}

async function show(): Promise<void> {
  folderFailed.value = !(await flow.openLogFolder().catch(() => false));
}

async function showEngine(): Promise<void> {
  engineFolderFailed.value = !(await flow
    .openEngineLogFolder()
    .catch(() => false));
}
</script>

<template>
  <section class="program" aria-labelledby="documentation-heading">
    <h2 id="documentation-heading">{{ t('help.documentationHeading') }}</h2>
    <p>{{ t('help.documentationText') }}</p>
    <DocumentationLink />
  </section>
  <section v-if="installed" class="program" aria-labelledby="report-heading">
    <h2 id="report-heading">{{ t('help.reportHeading') }}</h2>
    <p>{{ t('help.reportText') }}</p>
    <template v-if="report">
      <p class="path" role="status">{{ t('help.saved', { path: report }) }}</p>
      <div class="actions">
        <button type="button" class="secondary show-report" @click="show()">
          {{ t('help.showFolder') }}
        </button>
      </div>
    </template>
    <CareProblem :problem="making.problem.value" />
    <div class="actions">
      <button
        type="button"
        class="make-report"
        :disabled="flow.running.value"
        @click="make()"
      >
        {{ making.pending.value ? t('help.making') : t('help.makeReport') }}
      </button>
    </div>
  </section>
  <section class="program" aria-labelledby="logs-heading">
    <h2 id="logs-heading">{{ t('help.logsHeading') }}</h2>
    <p v-if="folder" class="path">{{ t('help.logsText', { path: folder }) }}</p>
    <p v-if="folderFailed" class="notice" role="alert">
      {{ t('help.folderFailed') }}
    </p>
    <div class="actions">
      <button type="button" class="secondary show-folder" @click="show()">
        {{ t('help.showFolder') }}
      </button>
    </div>
    <template v-if="installed && engineFolder">
      <p class="path">{{ t('help.engineLogsText', { path: engineFolder }) }}</p>
      <p v-if="engineFolderFailed" class="notice" role="alert">
        {{ t('help.folderFailed') }}
      </p>
      <div class="actions">
        <button
          type="button"
          class="secondary show-engine-folder"
          @click="showEngine()"
        >
          {{ t('help.showEngineFolder') }}
        </button>
      </div>
    </template>
  </section>
</template>

<style scoped>
.path {
  overflow-wrap: anywhere;
  user-select: text;
}
</style>
