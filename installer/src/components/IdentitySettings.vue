<script setup lang="ts">
import { inject, onMounted, ref } from 'vue';
import { useRequest } from '../care.ts';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';
import type { Identity } from '../types.ts';
import CareProblem from './CareProblem.vue';

// The name and email that the Engine sends to the SEC.
const flow = inject(flowKey)!;
const { t } = useMessages();
const name = ref('');
const email = ref('');
const loaded = ref(false);
const saved = ref(false);
const missing = ref(false);
const reading = useRequest();
const saving = useRequest();

async function load(): Promise<void> {
  await reading.run(async () => {
    const identity = (await flow.read({ kind: 'identity' })) as Identity;
    name.value = identity.name ?? '';
    email.value = identity.email ?? '';
    loaded.value = true;
  });
}
onMounted(load);

async function save(): Promise<void> {
  saved.value = false;
  missing.value = name.value.trim() === '' || !email.value.includes('@');
  if (missing.value) return;
  saved.value = await saving.run(() =>
    flow.change({
      kind: 'save_identity',
      name: name.value.trim(),
      email: email.value.trim(),
    }),
  );
}
</script>

<template>
  <section class="program identity" aria-labelledby="identity-heading">
    <h2 id="identity-heading">{{ t('identity.heading') }}</h2>
    <p>{{ t('identity.intro') }}</p>
    <CareProblem :problem="reading.problem.value" />
    <p v-if="!loaded && reading.pending.value" role="status">
      {{ t('settings.loading') }}
    </p>
    <button v-else-if="!loaded" type="button" class="secondary" @click="load()">
      {{ t('programs.tryAgain') }}
    </button>
    <form v-else @submit.prevent="save()">
      <label class="field">
        {{ t('identity.name') }}
        <input v-model="name" type="text" autocomplete="name" />
      </label>
      <label class="field">
        {{ t('identity.email') }}
        <input v-model="email" type="email" autocomplete="email" />
      </label>
      <p v-if="missing" class="notice" role="alert">
        {{ t('identity.required') }}
      </p>
      <CareProblem :problem="saving.problem.value" />
      <div class="actions">
        <span v-if="saved" role="status">{{ t('identity.saved') }}</span>
        <button type="submit" :disabled="flow.running.value">
          {{ t('identity.save') }}
        </button>
      </div>
    </form>
  </section>
</template>
