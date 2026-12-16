<script setup lang="ts">
// The list of apps could not be read: no app can be shown.
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';

const flow = inject(flowKey)!;
const { t, has, dynamic } = useMessages();
const message = computed(() => {
  const reason = flow.state.listProblem?.reason ?? 'unexpected';
  return has(`problem.${reason}`)
    ? dynamic(`problem.${reason}`)
    : t('problem.unexpected');
});
</script>

<template>
  <section aria-labelledby="problem-heading">
    <h2 id="problem-heading">{{ t('problem.heading') }}</h2>
    <p role="alert">{{ message }}</p>
    <div class="actions">
      <button type="button" @click="flow.load()">
        {{ t('problem.tryAgain') }}
      </button>
    </div>
  </section>
</template>
