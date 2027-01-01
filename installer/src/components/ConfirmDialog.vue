<script setup lang="ts">
/* global HTMLElement -- DOM types; src/ configures no browser globals */
import { onMounted, ref, useId } from 'vue';
import { useMessages } from '../i18n.ts';

// A question over the page before a change. Cancel has the focus when it opens.
defineProps<{ question: string; action: string; blocked?: boolean }>();
const emit = defineEmits<{ confirm: []; cancel: [] }>();
const { t } = useMessages();
const heading = useId();
const cancel = ref<HTMLElement | null>(null);
onMounted(() => cancel.value?.focus());
</script>

<template>
  <div class="backdrop" @keydown.esc="emit('cancel')">
    <div
      class="dialog"
      role="alertdialog"
      aria-modal="true"
      :aria-labelledby="heading"
    >
      <p :id="heading">
        <strong>{{ question }}</strong>
      </p>
      <slot />
      <div class="actions">
        <button
          type="button"
          class="danger confirm-action"
          :disabled="blocked"
          @click="emit('confirm')"
        >
          {{ action }}
        </button>
        <button
          ref="cancel"
          type="button"
          class="secondary confirm-cancel"
          @click="emit('cancel')"
        >
          {{ t('dialog.cancel') }}
        </button>
      </div>
    </div>
  </div>
</template>
