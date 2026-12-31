import { readFileSync } from 'node:fs';
import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vitest/config';

const appVersion: string = (
  JSON.parse(
    readFileSync(
      new URL('./src-tauri/tauri.conf.json', import.meta.url),
      'utf8',
    ),
  ) as { version: string }
).version;

export default defineConfig({
  plugins: [vue()],
  define: { __APP_VERSION__: JSON.stringify(appVersion) },
  test: {
    environment: 'jsdom',
    include: ['tests/unit/**/*.test.ts'],
  },
});
