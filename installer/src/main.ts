import { createApp } from 'vue';
import App from './App.vue';
import { tauriBridge } from './bridge.ts';
import { createFlow, flowKey } from './flow.ts';
import { createAppI18n } from './i18n.ts';
import './styles.css';

createApp(App)
  .use(createAppI18n())
  .provide(flowKey, createFlow(tauriBridge))
  .mount('#app');
