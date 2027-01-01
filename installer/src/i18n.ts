import { createI18n, useI18n } from 'vue-i18n';
import en from './locales/en.json';

type Paths<T> = {
  [K in keyof T & string]: T[K] extends string ? K : `${K}.${Paths<T[K]>}`;
}[keyof T & string];

// Message keys, typed from en.json: an unknown key fails the type check.
export type MessageKey = Paths<typeof en>;

export function createAppI18n() {
  return createI18n({
    legacy: false,
    globalInjection: false,
    locale: 'en',
    fallbackLocale: 'en',
    messages: { en },
  });
}

export function useMessages() {
  const { t, te } = useI18n();
  return {
    t: (key: MessageKey, parameters?: Record<string, string | number>) =>
      parameters ? t(key, parameters) : t(key),
    // A message with a count, which picks the singular or the plural form.
    plural: (key: MessageKey, count: number) => t(key, { count }, count),
    // True when the key exists; the step and reason names come from the Rust side.
    has: (key: string) => te(key),
    // A message whose key is built at run time, such as a step name.
    dynamic: (key: string) => t(key),
  };
}
