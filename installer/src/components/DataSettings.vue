<script setup lang="ts">
import { computed, inject, onMounted, ref } from 'vue';
import { useRequest } from '../care.ts';
import { flowKey } from '../flow.ts';
import { formatInstant, formatSize } from '../format.ts';
import { useMessages, type MessageKey } from '../i18n.ts';
import type { Backup, CareRequest } from '../types.ts';
import CareProblem from './CareProblem.vue';
import ConfirmDialog from './ConfirmDialog.vue';

// The backups of the person's data, restoring one, and removing all data.
const flow = inject(flowKey)!;
const { t } = useMessages();
const backups = ref<Backup[] | null>(null);
const reading = useRequest();
const changing = useRequest();
const done = ref<MessageKey | null>(null);
type Question =
  { kind: 'restore' | 'delete'; backup: Backup } | { kind: 'erase' };
const asked = ref<Question | null>(null);
const understood = ref(false);
const alsoBackups = ref(false);
const understoodBackups = ref(false);
// A restore or an erase would pull the data from under a refresh.
const refreshing = computed(() => {
  const engine = flow.state.service?.engine;
  return !!engine && (engine.refresh_running || engine.refreshes_waiting > 0);
});
const blocked = computed(() => flow.running.value);

async function load(): Promise<void> {
  await reading.run(async () => {
    backups.value = (await flow.read({ kind: 'backups' })) as Backup[];
  });
}
onMounted(load);

async function apply(request: CareRequest, message: MessageKey | null) {
  done.value = null;
  const worked = await changing.run(() => flow.change(request));
  if (worked) done.value = message;
  await load();
}

function ask(question: Question): void {
  understood.value = false;
  alsoBackups.value = false;
  understoodBackups.value = false;
  changing.problem.value = null;
  done.value = null;
  asked.value = question;
}

async function confirm(): Promise<void> {
  const question = asked.value;
  asked.value = null;
  if (question === null) return;
  if (question.kind === 'erase')
    await apply(
      { kind: 'erase', delete_backups: alsoBackups.value },
      'data.removed',
    );
  else if (question.kind === 'restore')
    await apply(
      { kind: 'restore_backup', id: question.backup.id },
      'data.restored',
    );
  else await apply({ kind: 'delete_backup', id: question.backup.id }, null);
}

const time = computed(() =>
  asked.value && asked.value.kind !== 'erase'
    ? formatInstant(asked.value.backup.created_at)
    : '',
);
const confirmBlocked = computed(
  () =>
    asked.value?.kind === 'erase' &&
    (!understood.value || (alsoBackups.value && !understoodBackups.value)),
);
</script>

<template>
  <section class="program data" aria-labelledby="data-heading">
    <h2 id="data-heading">{{ t('data.heading') }}</h2>
    <p>{{ t('data.intro') }}</p>
    <p>{{ t('data.storage') }}</p>
    <CareProblem :problem="reading.problem.value" />
    <p v-if="backups === null && reading.pending.value" role="status">
      {{ t('settings.loading') }}
    </p>
    <button
      v-else-if="backups === null"
      type="button"
      class="secondary"
      @click="load()"
    >
      {{ t('programs.tryAgain') }}
    </button>
    <template v-else>
      <p v-if="backups.length === 0">{{ t('data.none') }}</p>
      <ul v-else class="backups">
        <li v-for="backup in backups" :key="backup.id" class="row">
          <span>
            <strong>{{ formatInstant(backup.created_at) }}</strong>
            <span class="meta">{{ t(`data.${backup.kind}`) }}</span>
            <span class="meta">{{ formatSize(backup.size_bytes) }}</span>
          </span>
          <span class="actions">
            <button
              type="button"
              class="secondary restore"
              :disabled="blocked || refreshing"
              @click="ask({ kind: 'restore', backup })"
            >
              {{ t('data.restore') }}
            </button>
            <button
              type="button"
              class="secondary delete"
              :disabled="blocked"
              @click="ask({ kind: 'delete', backup })"
            >
              {{ t('data.delete') }}
            </button>
          </span>
        </li>
      </ul>
    </template>
    <CareProblem :problem="changing.problem.value" />
    <p v-if="done" role="status">{{ t(done) }}</p>
    <div class="actions">
      <button
        type="button"
        class="make-backup"
        :disabled="blocked"
        @click="apply({ kind: 'make_backup' }, 'data.made')"
      >
        {{ t('data.make') }}
      </button>
    </div>
    <div class="section">
      <h3>{{ t('data.removeHeading') }}</h3>
      <p>{{ t('data.removeIntro') }}</p>
      <p v-if="refreshing" class="notice">{{ t('data.busy') }}</p>
      <div class="actions">
        <button
          type="button"
          class="secondary erase"
          :disabled="blocked || refreshing"
          @click="ask({ kind: 'erase' })"
        >
          {{ t('data.remove') }}
        </button>
      </div>
    </div>
    <ConfirmDialog
      v-if="asked?.kind === 'restore'"
      :question="t('confirmRestore.question', { time })"
      :action="t('confirmRestore.action')"
      @confirm="confirm()"
      @cancel="asked = null"
    >
      <p>{{ t('confirmRestore.text', { time }) }}</p>
    </ConfirmDialog>
    <ConfirmDialog
      v-else-if="asked?.kind === 'delete'"
      :question="t('confirmDeleteBackup.question', { time })"
      :action="t('confirmDeleteBackup.action')"
      @confirm="confirm()"
      @cancel="asked = null"
    >
      <p>{{ t('confirmDeleteBackup.text') }}</p>
    </ConfirmDialog>
    <ConfirmDialog
      v-else-if="asked?.kind === 'erase'"
      :question="t('confirmErase.question')"
      :action="t('confirmErase.action')"
      :blocked="confirmBlocked"
      @confirm="confirm()"
      @cancel="asked = null"
    >
      <p>{{ t('confirmErase.text') }}</p>
      <label class="choice">
        <input v-model="understood" type="checkbox" class="understood" />
        {{ t('confirmErase.understand') }}
      </label>
      <label v-if="backups?.length" class="choice">
        <input
          v-model="alsoBackups"
          type="checkbox"
          class="also-backups"
          @change="understoodBackups = false"
        />
        {{ t('confirmErase.alsoBackups') }}
      </label>
      <label v-if="alsoBackups" class="choice">
        <input
          v-model="understoodBackups"
          type="checkbox"
          class="understood-backups"
        />
        {{ t('confirmErase.understandBackups') }}
      </label>
    </ConfirmDialog>
  </section>
</template>
