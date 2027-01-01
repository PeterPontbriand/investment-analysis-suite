<script setup lang="ts">
/* global document, getComputedStyle, HTMLElement -- DOM types; src/ configures no browser globals */
import { onMounted, ref } from 'vue';
import { useMessages } from '../i18n.ts';

// The name above the menu: the suite on one line, and below it the application, sized to the same width.
const { t } = useMessages();
const box = ref<HTMLElement | null>(null);
const suite = ref<HTMLElement | null>(null);
const application = ref<HTMLElement | null>(null);

function fit(): void {
  const first = suite.value;
  const second = application.value;
  const outer = box.value;
  if (first === null || second === null || outer === null) return;
  const padding = getComputedStyle(outer);
  const room =
    outer.clientWidth -
    parseFloat(padding.paddingLeft) -
    parseFloat(padding.paddingRight);
  if (!(room > 0)) return;
  first.style.fontSize = '';
  second.style.fontSize = '';
  let size = parseFloat(getComputedStyle(first).fontSize);
  // A longer translation shrinks until it fits on one line.
  while (first.offsetWidth > room && size > 8) {
    size -= 0.25;
    first.style.fontSize = `${size}px`;
  }
  if (second.offsetWidth > 0) {
    const natural = parseFloat(getComputedStyle(second).fontSize);
    second.style.fontSize = `${(natural * first.offsetWidth) / second.offsetWidth}px`;
  }
}

onMounted(() => {
  fit();
  // The width changes once the fonts have loaded.
  void document.fonts?.ready.then(fit);
});
</script>

<template>
  <p ref="box" class="product">
    <span ref="suite" class="suite">{{ t('title.suite') }}</span>
    <span ref="application" class="application">{{ t('title.manager') }}</span>
  </p>
</template>
