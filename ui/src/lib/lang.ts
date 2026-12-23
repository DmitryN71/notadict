import { backend } from './backend';
import { t } from './i18n';

const names = new Intl.DisplayNames([document.documentElement.lang], { type: 'language' });

let known: Record<string, string> = {};
/** WebViews of some systems come without names of languages. */
export async function learnNames() {
  if (names.of('en') !== 'en') return;
  known = await backend.languageNames(await backend.call('codes', {}), document.documentElement.lang);
}

export function languageName(code: string) {
  if (!code) return t('langUnknown');
  const n = known[code] ?? names.of(code) ?? code;
  return n[0].toUpperCase() + n.slice(1);
}
export const pairName = (from: string, to: string, any = t('langAny')) =>
  from || to ? `${from.toUpperCase() || any}\u202f\u2192\u202f${to.toUpperCase() || any}` : any;
