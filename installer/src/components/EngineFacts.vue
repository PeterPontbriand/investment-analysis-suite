<script setup lang="ts">
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { formatInstant } from '../format.ts';
import { useMessages } from '../i18n.ts';

// What the running Engine reports about itself.
const flow = inject(flowKey)!;
const { t, plural } = useMessages();
const engine = computed(() => flow.state.service?.engine ?? null);
</script>

<template>
  <dl v-if="engine" class="facts">
    <template v-if="engine.started_at">
      <dt>{{ t('engine.since') }}</dt>
      <dd>{{ formatInstant(engine.started_at) }}</dd>
    </template>
    <dt>{{ t('engine.refresh') }}</dt>
    <dd>
      {{
        engine.refresh_running
          ? t('engine.refreshRunning')
          : t('engine.refreshNone')
      }}
      {{
        engine.refreshes_waiting > 0
          ? plural('engine.refreshWaiting', engine.refreshes_waiting)
          : ''
      }}
    </dd>
    <dt>{{ t('engine.next') }}</dt>
    <dd>
      {{
        engine.next_scheduled_run
          ? formatInstant(engine.next_scheduled_run)
          : t('engine.none')
      }}
    </dd>
    <dt>{{ t('engine.error') }}</dt>
    <dd v-if="engine.latest_error">
      {{
        t('engine.errorDetail', {
          code: engine.latest_error.reason_code,
          time: formatInstant(engine.latest_error.occurred_at),
          id: engine.latest_error.request_id,
        })
      }}
    </dd>
    <dd v-else>{{ t('engine.none') }}</dd>
  </dl>
</template>
