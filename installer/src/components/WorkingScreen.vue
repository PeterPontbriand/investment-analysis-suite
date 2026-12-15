<script setup lang="ts">
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages, type MessageKey } from '../i18n.ts';

const flow = inject(flowKey)!;
const { t, has, dynamic } = useMessages();
const state = flow.state;
const heading = computed(() =>
  t(`working.${state.action?.kind ?? 'install'}` as MessageKey),
);
const stepText = (step: string) =>
  has(`steps.${step}`) ? dynamic(`steps.${step}`) : t('steps.other');
</script>

<template>
  <section aria-labelledby="working-heading">
    <h2 id="working-heading">{{ heading }}</h2>
    <p>{{ t('working.patience') }}</p>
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
  </section>
</template>
