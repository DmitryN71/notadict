import { t } from './i18n';

const names = new Intl.DisplayNames([document.documentElement.lang], { type: 'language' });

export function languageName(code: string) {
  if (!code) return t('langUnknown');
  const n = names.of(code) ?? code;
  return n[0].toUpperCase() + n.slice(1);
}
export const pairName = (from: string, to: string, any = t('langAny')) =>
  from || to ? `${from.toUpperCase() || any}\u202f\u2192\u202f${to.toUpperCase() || any}` : any;
