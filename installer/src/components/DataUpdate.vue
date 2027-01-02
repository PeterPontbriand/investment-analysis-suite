<script setup lang="ts">
// The one-time update of the saved data after an Engine update, or where to do it when the data is on an Engine host.
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';

const flow = inject(flowKey)!;
const { t } = useMessages();
const state = flow.state;
const blocked = computed(() => flow.running.value || state.confirmingRemove);
</script>

<template>
  <div
    v-if="state.data?.upgrade_needed"
    class="status data-update"
    role="region"
    aria-labelledby="data-update-heading"
  >
    <p id="data-update-heading">
      <strong>{{ t('dataUpdate.title') }}</strong>
    </p>
    <p>{{ t('dataUpdate.intro') }}</p>
    <p v-if="state.updatingData" role="status">
      {{ t('dataUpdate.running') }}
    </p>
    <div v-if="state.dataProblem" role="alert">
      <p>
        {{
          t(
            state.dataProblem.reason === 'busy'
              ? 'dataUpdate.busy'
              : 'dataUpdate.failed',
          )
        }}
      </p>
      <pre v-if="state.dataProblem.reason !== 'busy'" class="details">{{
        state.dataProblem.detail
      }}</pre>
    </div>
    <div class="actions">
      <button
        type="button"
        class="update-data"
        :disabled="blocked"
        @click="flow.updateData()"
      >
        {{ t('dataUpdate.button') }}
      </button>
    </div>
  </div>
  <p v-else-if="state.dataUpdated" class="data-updated" role="status">
    {{ t('dataUpdate.done') }}
  </p>
  <p v-else-if="state.data?.host" class="notice data-host">
    {{ t('dataUpdate.host', { name: state.data.host }) }}
  </p>
  <div v-else-if="state.dataUnread" class="row data-unread">
    <p>{{ t('dataUpdate.unread') }}</p>
    <div class="actions">
      <button
        type="button"
        class="secondary"
        :disabled="blocked"
        @click="flow.refreshData()"
      >
        {{ t('dataUpdate.checkAgain') }}
      </button>
    </div>
  </div>
</template>
