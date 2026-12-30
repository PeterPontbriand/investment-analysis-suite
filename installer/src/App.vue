<script setup lang="ts">
/* global window -- the browser window; src/ configures no browser globals */
import { inject, onMounted, onUnmounted } from 'vue';
import { flowKey } from './flow.ts';
import { useMessages } from './i18n.ts';
import ListProblem from './components/ListProblem.vue';
import InstallerUpdateScreen from './components/InstallerUpdateScreen.vue';
import ProgramsScreen from './components/ProgramsScreen.vue';
import suiteIcon from './assets/suite-icon.png';

const flow = inject(flowKey)!;

const { t } = useMessages();

// Another app may have started or stopped the Engine while this window was in the background.
const onFocus = () => {
  if (flow.state.screen === 'programs' && !flow.running.value)
    void flow.refreshService();
};
onUnmounted(() => window.removeEventListener('focus', onFocus));

onMounted(async () => {
  window.addEventListener('focus', onFocus);
  await flow.ready;
  await flow.load();
});
</script>

<template>
  <main>
    <h1 class="app-heading">
      <img class="app-icon" :src="suiteIcon" alt="" width="40" height="40" />
      {{ t('app.title') }}
    </h1>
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
