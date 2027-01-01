<script setup lang="ts">
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import { appVersion } from '../appVersion.ts';
import suiteIcon from '../assets/suite-icon.png';

const flow = inject(flowKey)!;
const { t } = useMessages();
// Null until the list of apps was read; the Suite Manager's own version does not need it.
const overview = computed(() => flow.state.overview);
const engine = computed(
  () => overview.value?.installed?.version ?? t('about.notInstalled'),
);
const desktop = computed(
  () => overview.value?.desktop.installed?.version ?? t('about.notInstalled'),
);
</script>

<template>
  <section class="program" aria-labelledby="about-manager-heading">
    <div class="about-title">
      <img class="app-icon" :src="suiteIcon" alt="" width="64" height="64" />
      <h2 id="about-manager-heading">{{ t('app.title') }}</h2>
    </div>
    <p>{{ t('about.intro') }}</p>
    <dl>
      <dt>{{ t('about.version') }}</dt>
      <dd>{{ appVersion }}</dd>
      <dt>{{ t('about.license') }}</dt>
      <dd>{{ t('about.licenseName') }}</dd>
    </dl>
  </section>
  <section v-if="overview" class="program" aria-labelledby="about-apps-heading">
    <h2 id="about-apps-heading">{{ t('about.appsHeading') }}</h2>
    <dl>
      <dt>{{ t('programs.engineName') }}</dt>
      <dd>{{ engine }}</dd>
      <dt>{{ t('programs.desktopName') }}</dt>
      <dd>{{ desktop }}</dd>
    </dl>
  </section>
</template>
