<script setup lang="ts">
import { inject, onMounted } from 'vue';
import { flowKey } from './flow.ts';
import { useMessages } from './i18n.ts';
import BusyScreen from './components/BusyScreen.vue';
import DoneScreen from './components/DoneScreen.vue';
import ProblemScreen from './components/ProblemScreen.vue';
import ProgramsScreen from './components/ProgramsScreen.vue';
import WorkingScreen from './components/WorkingScreen.vue';

const flow = inject(flowKey)!;
const { t } = useMessages();

onMounted(async () => {
  await flow.ready;
  await flow.load();
});
</script>

<template>
  <main>
    <h1>{{ t('app.title') }}</h1>
    <p v-if="flow.state.screen === 'loading'" role="status">
      {{ t('loading') }}
    </p>
    <ProgramsScreen v-else-if="flow.state.screen === 'programs'" />
    <WorkingScreen v-else-if="flow.state.screen === 'working'" />
    <BusyScreen v-else-if="flow.state.screen === 'busy'" />
    <DoneScreen v-else-if="flow.state.screen === 'done'" />
    <ProblemScreen v-else />
  </main>
</template>
