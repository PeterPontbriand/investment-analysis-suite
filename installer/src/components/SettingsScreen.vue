<script setup lang="ts">
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import AppearanceSettings from './AppearanceSettings.vue';
import ClientSettings from './ClientSettings.vue';
import DataSettings from './DataSettings.vue';
import IdentitySettings from './IdentitySettings.vue';
import StartupSettings from './StartupSettings.vue';

// The Suite Manager's own appearance, then the settings of the installed Engine.
const flow = inject(flowKey)!;
const { t } = useMessages();
const installed = computed(() => !!flow.state.overview?.installed);
</script>

<template>
  <AppearanceSettings />
  <template v-if="installed">
    <StartupSettings />
    <IdentitySettings />
    <DataSettings />
    <ClientSettings />
  </template>
  <p v-else-if="flow.state.overview">{{ t('settings.needEngine') }}</p>
</template>
