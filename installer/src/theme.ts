/* global document, localStorage -- the browser's own objects; src/ configures no browser globals */
import { ref } from 'vue';

// The colour theme that the person chose in Settings, kept across restarts. "system" follows the operating system
// and is the default. A failure to read or write the storage means the default.
export const themes = ['system', 'light', 'dark'] as const;
export type Theme = (typeof themes)[number];

const KEY = 'ias.theme';

function read(): Theme {
  try {
    const saved = localStorage.getItem(KEY);
    return themes.find((theme) => theme === saved) ?? 'system';
  } catch {
    return 'system';
  }
}

export const theme = ref<Theme>(read());

// Shows the chosen theme; styles.css has one rule for each fixed theme.
export function applyTheme(): void {
  const root = document.documentElement;
  if (theme.value === 'system') delete root.dataset['theme'];
  else root.dataset['theme'] = theme.value;
}

export function setTheme(value: Theme): void {
  theme.value = value;
  applyTheme();
  try {
    localStorage.setItem(KEY, value);
  } catch {
    // The choice holds until the program closes.
  }
}
