<script setup lang="ts">
import { computed, inject, onMounted, ref } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import { appVersion } from '../appVersion.ts';
import suiteIcon from '../assets/suite-icon.png';

const flow = inject(flowKey)!;
const { t } = useMessages();
// Null until the list of apps was read; the Suite Manager's own version does not need it.
const overview = computed(() => flow.state.overview);
const installed = computed(() => overview.value?.installed ?? null);
const apiVersions = computed(() => flow.state.service?.api_versions ?? []);
// Null until the Engine answered, or when it could not be asked.
const identity = ref<boolean | null>(null);

onMounted(async () => {
  if (!installed.value) return;
  void flow.refreshService();
  try {
    const user = (await flow.read({ kind: 'identity' })) as {
      name: string | null;
      email: string | null;
    };
    identity.value = !!user.name && !!user.email;
  } catch {
    identity.value = null;
  }
});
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
  <section
    v-if="overview"
    class="program"
    aria-labelledby="about-engine-heading"
  >
    <h2 id="about-engine-heading">{{ t('about.engineHeading') }}</h2>
    <p v-if="!installed">{{ t('about.notInstalled') }}</p>
    <dl v-else>
      <dt>{{ t('about.version') }}</dt>
      <dd>{{ installed.version }}</dd>
      <dt>{{ t('about.apiVersions') }}</dt>
      <dd>
        {{
          apiVersions.length
            ? apiVersions.join(', ')
            : t('about.engineNotRunning')
        }}
      </dd>
      <template v-if="identity !== null">
        <dt>{{ t('about.secIdentity') }}</dt>
        <dd>
          {{ t(identity ? 'about.configured' : 'about.notConfigured') }}
        </dd>
      </template>
    </dl>
  </section>
</template>
