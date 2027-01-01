<script setup lang="ts">
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import ActionStatus from './ActionStatus.vue';

// Whether the Engine starts when the person signs in.
const flow = inject(flowKey)!;
const { t } = useMessages();
const state = flow.state;
const blocked = computed(() => flow.running.value || state.service === null);
const toggle = (event: unknown) =>
  flow.setLoginStart(
    (event as { target: { checked: boolean } }).target.checked,
  );
</script>

<template>
  <section class="program" aria-labelledby="startup-heading">
    <h2 id="startup-heading">{{ t('startup.heading') }}</h2>
    <ActionStatus v-if="state.action?.kind === 'login_start'" part="engine" />
    <label class="choice">
      <input
        type="checkbox"
        class="login-start"
        :checked="state.service?.login_start ?? false"
        :disabled="blocked"
        @change="toggle"
      />
      {{ t('programs.loginStart') }}
    </label>
    <p v-if="state.serviceUnread" class="notice">
      {{ t('engine.unread') }}
      <button type="button" class="secondary" @click="flow.refreshService()">
        {{ t('engine.checkAgain') }}
      </button>
    </p>
  </section>
</template>
