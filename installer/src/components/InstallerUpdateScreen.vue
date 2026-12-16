<script setup lang="ts">
// Shown first when a newer installer is listed. It goes away on Later, or when the update ends and the installer restarts.
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import ActionStatus from './ActionStatus.vue';

const flow = inject(flowKey)!;
const { t } = useMessages();
const suite = computed(() => flow.state.overview!.suite);
</script>

<template>
  <section aria-labelledby="installer-update-heading">
    <h2 id="installer-update-heading">{{ t('installerUpdate.heading') }}</h2>
    <ActionStatus part="suite" />
    <p>
      {{
        t('installerUpdate.text', {
          current: suite.version,
          newest: suite.newest ?? '',
        })
      }}
    </p>
    <p v-if="!suite.can_update_here" class="notice">
      {{ t('installerUpdate.cannot') }}
    </p>
    <div class="actions">
      <button
        type="button"
        :disabled="flow.running.value || !suite.can_update_here"
        @click="flow.updateSuite()"
      >
        {{ t('installerUpdate.update') }}
      </button>
      <button
        type="button"
        :disabled="flow.running.value"
        @click="flow.suiteLaterChosen()"
      >
        {{ t('installerUpdate.later') }}
      </button>
    </div>
  </section>
</template>
