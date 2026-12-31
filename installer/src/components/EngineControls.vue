<script setup lang="ts">
// Whether the Engine runs, and the controls for it. Every button stays visible and is disabled when it cannot work.
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';

const flow = inject(flowKey)!;
const { t } = useMessages();
const state = flow.state;
const service = computed(() => state.service);
const blocked = computed(
  () => flow.running.value || state.confirmingRemove || service.value === null,
);
const statusText = computed(() => {
  if (state.serviceUnread) return t('engine.unread');
  if (service.value === null) return t('engine.checking');
  return service.value.running ? t('engine.running') : t('engine.stopped');
});
const toggleLoginStart = (event: unknown) =>
  flow.setLoginStart(
    (event as { target: { checked: boolean } }).target.checked,
  );
</script>

<template>
  <section class="part service-controls" aria-labelledby="service-heading">
    <div class="row">
      <div class="part-title">
        <h4 id="service-heading">{{ t('engine.heading') }}</h4>
        <span
          class="state"
          :class="{ attention: service?.running === false }"
          role="status"
          >{{ statusText }}</span
        >
      </div>
      <div class="actions">
        <button
          v-if="state.serviceUnread"
          type="button"
          class="secondary"
          :disabled="flow.running.value"
          @click="flow.refreshService()"
        >
          {{ t('engine.checkAgain') }}
        </button>
        <button
          type="button"
          :disabled="blocked || service?.running !== false"
          @click="flow.startEngine()"
        >
          {{ t('engine.start') }}
        </button>
        <button
          type="button"
          class="secondary"
          :disabled="blocked || !service?.running"
          @click="flow.stopEngine()"
        >
          {{ t('engine.stop') }}
        </button>
        <button
          type="button"
          class="secondary"
          :disabled="blocked || !service?.running"
          @click="flow.restartEngine()"
        >
          {{ t('engine.restart') }}
        </button>
      </div>
    </div>
    <label class="choice">
      <input
        type="checkbox"
        :checked="service?.login_start ?? false"
        :disabled="blocked"
        @change="toggleLoginStart"
      />
      {{ t('programs.loginStart') }}
    </label>
  </section>
</template>
