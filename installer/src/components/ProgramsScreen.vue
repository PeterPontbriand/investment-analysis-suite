<script setup lang="ts">
import { computed, inject } from 'vue';
import { flowKey } from '../flow.ts';
import { useMessages } from '../i18n.ts';

const flow = inject(flowKey)!;
const { t } = useMessages();
const state = flow.state;
const overview = computed(() => state.overview!);
const installed = computed(() => overview.value.installed);
const listed = computed(() => overview.value.newest !== null);
const current = computed(
  () =>
    overview.value.installed_is === 'same' ||
    overview.value.installed_is === 'newer',
);
</script>

<template>
  <section aria-labelledby="programs-heading">
    <h2 id="programs-heading">{{ t('programs.heading') }}</h2>
    <p v-if="!listed" class="notice" role="alert">
      {{ t('programs.noList') }}
      <button type="button" @click="flow.load()">
        {{ t('programs.tryAgain') }}
      </button>
    </p>

    <article class="program" aria-labelledby="engine-name">
      <h3 id="engine-name">{{ t('programs.engineName') }}</h3>
      <p>
        {{ t(installed ? 'programs.engineAbout' : 'programs.engineAboutNew') }}
      </p>
      <p>
        <span v-if="installed">{{
          t('programs.installed', { version: installed.version })
        }}</span>
        <span v-else>{{ t('programs.notInstalled') }}</span>
        <span v-if="overview.newest" class="newest">{{
          t('programs.newest', { version: overview.newest })
        }}</span>
      </p>

      <template v-if="!installed && listed">
        <label class="choice">
          <input v-model="state.choices.loginStart" type="checkbox" />
          {{ t('programs.loginStart') }}
        </label>
        <div class="actions">
          <button type="button" @click="flow.install()">
            {{ t('programs.install') }}
          </button>
        </div>
      </template>

      <template v-else-if="installed && listed">
        <p v-if="overview.installed_is === 'same'">
          {{ t('programs.upToDate') }}
        </p>
        <p v-else-if="overview.installed_is === 'newer'">
          {{ t('programs.installedIsNewer') }}
        </p>
        <div v-if="!state.confirmingRemove" class="actions">
          <button
            v-if="overview.installed_is === 'older'"
            type="button"
            @click="flow.update()"
          >
            {{ t('programs.update') }}
          </button>
          <button type="button" @click="flow.askRemove()">
            {{ t('programs.remove') }}
          </button>
        </div>
        <div
          v-else
          class="confirm"
          role="alertdialog"
          aria-labelledby="confirm-question"
        >
          <p id="confirm-question">
            <strong>{{ t('confirmRemove.question') }}</strong>
          </p>
          <p>{{ t('confirmRemove.kept') }}</p>
          <div class="actions">
            <button type="button" @click="flow.remove()">
              {{ t('confirmRemove.remove') }}
            </button>
            <button type="button" @click="flow.keepEngine()">
              {{ t('confirmRemove.keep') }}
            </button>
          </div>
        </div>
      </template>
      <p class="folder">
        {{ t('programs.folder', { folder: overview.runtime_folder }) }}
      </p>
    </article>

    <article
      v-if="overview.adapter_available || installed?.adapter"
      class="program"
      aria-labelledby="adapter-name"
    >
      <h3 id="adapter-name">{{ t('programs.adapterName') }}</h3>
      <p>{{ t('programs.adapterAbout') }}</p>
      <p>{{ t('programs.adapterUsers') }}</p>
      <p>{{ t('programs.adapterWhen') }}</p>
      <p v-if="!installed">{{ t('programs.adapterNeedsEngine') }}</p>
      <template v-else>
        <p>
          {{
            installed.adapter
              ? t('programs.adapterInstalled')
              : t('programs.adapterNotInstalled')
          }}
        </p>
        <p v-if="!installed.adapter && listed && !current">
          {{ t('programs.adapterNeedsUpdate') }}
        </p>
        <div
          v-if="
            listed && !state.confirmingRemove && (installed.adapter || current)
          "
          class="actions"
        >
          <button
            v-if="installed.adapter"
            type="button"
            @click="flow.removeAdapter()"
          >
            {{ t('programs.removeAdapter') }}
          </button>
          <button v-else type="button" @click="flow.addAdapter()">
            {{ t('programs.addAdapter') }}
          </button>
        </div>
      </template>
    </article>
  </section>
</template>
