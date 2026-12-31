<script setup lang="ts">
/* global window -- the browser window; src/ configures no browser globals */
import { inject, onMounted, onUnmounted, ref } from 'vue';
import { flowKey } from './flow.ts';
import { useMessages } from './i18n.ts';
import AboutScreen from './components/AboutScreen.vue';
import ListProblem from './components/ListProblem.vue';
import InstallerUpdateScreen from './components/InstallerUpdateScreen.vue';
import ProgramsScreen from './components/ProgramsScreen.vue';
import suiteIcon from './assets/suite-icon.png';

const flow = inject(flowKey)!;

const { t } = useMessages();

// The screen that the side menu shows.
const page = ref<'apps' | 'about'>('apps');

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
  <div class="shell">
    <header class="sidebar">
      <p class="product">
        <img class="app-icon" :src="suiteIcon" alt="" width="40" height="40" />
        {{ t('app.title') }}
      </p>
      <nav :aria-label="t('nav.label')">
        <ul>
          <li>
            <button
              type="button"
              class="nav-apps"
              :aria-current="page === 'apps' ? 'page' : undefined"
              @click="page = 'apps'"
            >
              {{ t('nav.apps') }}
            </button>
          </li>
          <li>
            <button
              type="button"
              class="nav-about"
              :aria-current="page === 'about' ? 'page' : undefined"
              @click="page = 'about'"
            >
              {{ t('nav.about') }}
            </button>
          </li>
        </ul>
      </nav>
    </header>
    <main>
      <h1 id="page-heading">
        {{ page === 'about' ? t('nav.about') : t('nav.apps') }}
      </h1>
      <AboutScreen v-if="page === 'about'" />
      <!-- Hidden, not removed, so that an open panel stays open. -->
      <div v-show="page === 'apps'" class="apps-screen">
        <p v-if="flow.state.screen === 'loading'" role="status">
          {{ t('loading') }}
        </p>
        <template v-else-if="flow.state.screen === 'programs'">
          <InstallerUpdateScreen v-if="flow.installerUpdateShown.value" />
          <ProgramsScreen v-else />
        </template>
        <ListProblem v-else />
      </div>
    </main>
  </div>
</template>
