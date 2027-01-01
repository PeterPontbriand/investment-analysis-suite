<script setup lang="ts">
import { inject, onMounted, ref } from 'vue';
import { useRequest } from '../care.ts';
import { flowKey } from '../flow.ts';
import { formatInstant } from '../format.ts';
import { useMessages } from '../i18n.ts';
import type { Client, Scope } from '../types.ts';
import CareProblem from './CareProblem.vue';
import ConfirmDialog from './ConfirmDialog.vue';

// The applications that hold a token of the Engine, and what each may do.
const flow = inject(flowKey)!;
const { t } = useMessages();
const clients = ref<Client[] | null>(null);
const reading = useRequest();
const changing = useRequest();
// The permissions that the Suite Manager offers. It never adds or takes away the two management ones.
const offered: readonly Scope[] = ['read', 'analyze', 'edit'];
const asked = ref<{ kind: 'remove' | 'permissions'; client: Client } | null>(
  null,
);
const chosen = ref<Scope[]>([]);

async function load(): Promise<void> {
  await reading.run(async () => {
    clients.value = (await flow.read({ kind: 'clients' })) as Client[];
  });
}
onMounted(load);

function ask(kind: 'remove' | 'permissions', client: Client): void {
  chosen.value = offered.filter((scope) => client.scopes.includes(scope));
  changing.problem.value = null;
  asked.value = { kind, client };
}

async function confirm(): Promise<void> {
  const question = asked.value;
  asked.value = null;
  if (question === null) return;
  const { client_id, scopes } = question.client;
  await changing.run(() =>
    flow.change(
      question.kind === 'remove'
        ? { kind: 'remove_client', client_id }
        : {
            kind: 'set_scopes',
            client_id,
            // Every other permission needs `read`, and a held management permission stays.
            scopes: [
              'read',
              ...chosen.value.filter((scope) => scope !== 'read'),
              ...scopes.filter((scope) => !offered.includes(scope)),
            ],
          },
    ),
  );
  await load();
}
</script>

<template>
  <section class="program clients" aria-labelledby="clients-heading">
    <h2 id="clients-heading">{{ t('clients.heading') }}</h2>
    <CareProblem :problem="reading.problem.value" />
    <p v-if="clients === null && reading.pending.value" role="status">
      {{ t('settings.loading') }}
    </p>
    <button
      v-else-if="clients === null"
      type="button"
      class="secondary"
      @click="load()"
    >
      {{ t('programs.tryAgain') }}
    </button>
    <p v-else-if="clients.length === 0">{{ t('clients.none') }}</p>
    <ul v-else class="clients-list">
      <li v-for="client in clients" :key="client.client_id">
        <div class="row">
          <span>
            <strong>{{ client.name }}</strong>
            <span class="meta">{{ formatInstant(client.created_at) }}</span>
          </span>
          <span class="actions">
            <button
              type="button"
              class="secondary permissions"
              :disabled="flow.running.value"
              @click="ask('permissions', client)"
            >
              {{ t('clients.change') }}
            </button>
            <button
              type="button"
              class="secondary remove"
              :disabled="flow.running.value"
              @click="ask('remove', client)"
            >
              {{ t('clients.remove') }}
            </button>
          </span>
        </div>
        <p class="scopes">
          <span v-for="scope in client.scopes" :key="scope" class="badge">{{
            t(`clients.${scope}`)
          }}</span>
        </p>
      </li>
    </ul>
    <CareProblem :problem="changing.problem.value" />
    <ConfirmDialog
      v-if="asked?.kind === 'remove'"
      :question="t('clients.removeQuestion', { name: asked.client.name })"
      :action="t('clients.removeAction')"
      @confirm="confirm()"
      @cancel="asked = null"
    >
      <p>{{ t('clients.removeText', { name: asked.client.name }) }}</p>
    </ConfirmDialog>
    <ConfirmDialog
      v-else-if="asked?.kind === 'permissions'"
      :question="t('clients.permissionsQuestion', { name: asked.client.name })"
      :action="t('clients.save')"
      @confirm="confirm()"
      @cancel="asked = null"
    >
      <label v-for="scope in offered" :key="scope" class="choice">
        <input
          v-model="chosen"
          type="checkbox"
          :value="scope"
          :disabled="scope === 'read'"
        />
        {{ t(`clients.${scope}`) }}
      </label>
    </ConfirmDialog>
  </section>
</template>
