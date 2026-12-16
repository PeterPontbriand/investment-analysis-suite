import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [vue()],
  define: {
    __VUE_I18N_LEGACY_API__: false,
    __VUE_I18N_FULL_INSTALL__: true,
    __INTLIFY_PROD_DEVTOOLS__: false,
  },
  // The dev server does not watch the Rust build, as Tauri's Vite guide says.
  server: { watch: { ignored: ['**/src-tauri/**'] } },
  build: { outDir: 'dist' },
});
