<script setup lang="ts">
import { useMessages } from '../i18n.ts';
import { setTheme, theme, themes } from '../theme.ts';

const { t } = useMessages();
</script>

<template>
  <section class="program" aria-labelledby="appearance-heading">
    <h2 id="appearance-heading">{{ t('appearance.heading') }}</h2>
    <fieldset class="themes">
      <legend>{{ t('appearance.theme') }}</legend>
      <label v-for="choice in themes" :key="choice">
        <input
          type="radio"
          name="theme"
          :value="choice"
          :checked="theme === choice"
          @change="setTheme(choice)"
        />
        {{ t(`appearance.${choice}`) }}
      </label>
    </fieldset>
  </section>
</template>
