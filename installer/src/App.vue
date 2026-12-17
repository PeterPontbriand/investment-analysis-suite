<script setup lang="ts">
import { inject, onMounted } from 'vue';
import { flowKey } from './flow.ts';
import { useMessages } from './i18n.ts';
import ListProblem from './components/ListProblem.vue';
import InstallerUpdateScreen from './components/InstallerUpdateScreen.vue';
import ProgramsScreen from './components/ProgramsScreen.vue';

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
    <template v-else-if="flow.state.screen === 'programs'">
      <InstallerUpdateScreen v-if="flow.installerUpdateShown.value" />
      <ProgramsScreen v-else />
    </template>
    <ListProblem v-else />
  </main>
</template>
