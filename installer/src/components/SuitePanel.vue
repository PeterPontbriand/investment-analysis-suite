<script setup lang="ts">
// The suite installer's own row: it shows only when a newer suite installer is listed.
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import ActionStatus from './ActionStatus.vue';

const flow = inject(flowKey)!;
const { t } = useMessages();
const state = flow.state;
const suite = computed(() => state.overview!.suite);
const shown = computed(
  () => suite.value.update_available || state.action?.kind === 'self_update',
);
</script>

<template>
  <details v-if="shown" class="program" open>
    <summary>
      <h3>{{ t('programs.suiteName') }}</h3>
      <span class="state">{{
        t('programs.suiteState', {
          version: suite.version,
          newest: suite.newest ?? '',
        })
      }}</span>
    </summary>

    <ActionStatus part="suite" />

    <p>{{ t('programs.suiteAboutUpdate') }}</p>
    <p v-if="!suite.can_update_here" class="notice">
      {{ t('programs.suiteCannotUpdate') }}
    </p>
    <div class="actions">
      <button
        type="button"
        :disabled="flow.running.value || !suite.can_update_here"
        @click="flow.updateSuite()"
      >
        {{ t('programs.suiteUpdate') }}
      </button>
      <button
        type="button"
        :disabled="flow.running.value || state.suiteLater"
        @click="flow.suiteLaterChosen()"
      >
        {{ t('programs.suiteLater') }}
      </button>
    </div>
  </details>
</template>
