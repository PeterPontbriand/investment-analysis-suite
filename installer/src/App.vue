<script setup lang="ts">
/* global window -- the browser window; src/ configures no browser globals */
import { inject, onMounted, onUnmounted, ref } from 'vue';
import { flowKey } from './flow.ts';
import { useMessages } from './i18n.ts';
import ConfirmDialog from './components/ConfirmDialog.vue';
import AboutScreen from './components/AboutScreen.vue';
import HelpScreen from './components/HelpScreen.vue';
import SettingsScreen from './components/SettingsScreen.vue';
import TitleLockup from './components/TitleLockup.vue';
import ListProblem from './components/ListProblem.vue';
import InstallerUpdateScreen from './components/InstallerUpdateScreen.vue';
import ProgramsScreen from './components/ProgramsScreen.vue';

const flow = inject(flowKey)!;

const { t } = useMessages();

// The screen that the side menu shows.
type Page = 'apps' | 'help' | 'settings' | 'about';
const page = ref<Page>('apps');
// The screens below the menu's main item, in the order of the menu.
const lower = ['help', 'settings', 'about'] as const;

// Another app may have started or stopped the Engine while this window was in the background.
const onFocus = () => {
  if (flow.state.screen === 'programs' && !flow.running.value) {
    void flow.refreshService();
    void flow.refreshData();
  }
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
      <TitleLockup />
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
        </ul>
        <ul class="lower">
          <li v-for="item in lower" :key="item">
            <button
              type="button"
              :class="`nav-${item}`"
              :aria-current="page === item ? 'page' : undefined"
              @click="page = item"
            >
              {{ t(`nav.${item}`) }}
            </button>
          </li>
        </ul>
      </nav>
    </header>
    <main>
      <h1 id="page-heading">{{ t(`nav.${page}`) }}</h1>
      <!-- The question of a change of the Engine's data, which no panel of the Apps screen shows. -->
      <ConfirmDialog
        v-if="flow.state.confirmingClose && flow.state.caring"
        :question="t('confirmClose.care')"
        :action="t('confirmClose.close')"
        @confirm="flow.closeAnyway()"
        @cancel="flow.keepOpen()"
      />
      <AboutScreen v-if="page === 'about'" />
      <HelpScreen v-else-if="page === 'help'" />
      <SettingsScreen v-else-if="page === 'settings'" />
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
