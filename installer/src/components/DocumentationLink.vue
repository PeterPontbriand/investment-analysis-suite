<script setup lang="ts">
// A button that opens the documentation website. When the browser does not open, the address shows instead.
import { inject, ref } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';

const flow = inject(flowKey)!;
const { t } = useMessages();
const address = ref<string | null>(null);

async function open(): Promise<void> {
  address.value = await flow.openDocumentation();
}
</script>

<template>
  <div class="documentation">
    <button type="button" class="secondary" @click="open">
      {{ t('documentation.open') }}
    </button>
    <p v-if="address" class="notice" role="alert">
      {{ t('documentation.notOpened', { address }) }}
    </p>
  </div>
</template>
