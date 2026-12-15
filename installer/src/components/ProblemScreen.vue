<script setup lang="ts">
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';

const flow = inject(flowKey)!;
const { t, has, dynamic } = useMessages();
const state = flow.state;
const problem = computed(
  () => state.problem ?? { reason: 'unexpected', detail: '' },
);
const message = computed(() => {
  const { reason, detail } = problem.value;
  if (reason === 'script_failed')
    return t('problem.scriptFailed', { message: detail });
  return has(`problem.${reason}`)
    ? dynamic(`problem.${reason}`)
    : t('problem.unexpected');
});
</script>

<template>
  <section aria-labelledby="problem-heading">
    <h2 id="problem-heading">{{ t('problem.heading') }}</h2>
    <p role="alert">{{ message }}</p>
    <p v-if="state.finished?.log" class="folder">
      {{ t('problem.logFile', { path: state.finished.log }) }}
    </p>
    <div class="actions">
      <button type="button" class="primary" @click="flow.load()">
        {{ t('problem.tryAgain') }}
      </button>
      <button
        v-if="state.finished?.log && state.details === null"
        type="button"
        @click="flow.showDetails()"
      >
        {{ t('problem.showDetails') }}
      </button>
    </div>
    <pre v-if="state.details !== null" class="details">{{
      state.details || problem.detail
    }}</pre>
  </section>
</template>
