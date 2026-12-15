<script setup lang="ts">
import { inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';

const flow = inject(flowKey)!;
const { t } = useMessages();
const removing = flow.state.action?.kind === 'remove';
</script>

<template>
  <section aria-labelledby="busy-heading">
    <h2 id="busy-heading">{{ t('busy.heading') }}</h2>
    <p>{{ removing ? t('busy.remove') : t('busy.update') }}</p>
    <div class="actions">
      <button
        v-if="removing"
        type="button"
        class="danger"
        @click="flow.stopRefreshAndRemove()"
      >
        {{ t('busy.stopAndRemove') }}
      </button>
      <button
        v-else
        type="button"
        class="primary"
        @click="flow.waitForRefresh()"
      >
        {{ t('busy.wait') }}
      </button>
      <button type="button" @click="flow.load()">
        {{ t('busy.later') }}
      </button>
    </div>
  </section>
</template>
