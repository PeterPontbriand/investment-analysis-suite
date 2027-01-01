<script setup lang="ts">
import { computed } from 'vue';
import { useMessages } from '../i18n.ts';
import type { Problem } from '../types.ts';

// Why a request to the Engine did not work, in plain words, with what the Engine said below.
const props = defineProps<{ problem: Problem | null }>();
const { t, has, dynamic } = useMessages();
const text = computed(() => {
  const reason = props.problem?.reason ?? '';
  if (reason === 'busy') return t('data.busy');
  return has(`problem.${reason}`)
    ? dynamic(`problem.${reason}`)
    : t('problem.unexpected');
});
</script>

<template>
  <div v-if="problem" class="status trouble" role="alert">
    <p>{{ text }}</p>
    <details v-if="problem.detail && problem.reason !== 'busy'">
      <summary>{{ t('problem.showDetails') }}</summary>
      <pre>{{ problem.detail }}</pre>
    </details>
  </div>
</template>
