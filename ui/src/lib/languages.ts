// Languages of the interface and how each of them counts.

export interface Language {
  code: string;
  /** As its speakers write it. */
  name: string;
  rtl?: boolean;
  /** Which of the forms "one|few|many" goes with a number. Old WebViews have no Intl.PluralRules. */
  form: (n: number) => number;
}

const same = () => 0;
const one = (n: number) => (n === 1 ? 0 : 1);
/** Zero of a thing is still one thing. */
const zeroOne = (n: number) => (n < 2 ? 0 : 1);
const few = (n: number) => n % 10 >= 2 && n % 10 <= 4 && (n % 100 < 12 || n % 100 > 14);
const eastSlavic = (n: number) => (n % 10 === 1 && n % 100 !== 11 ? 0 : few(n) ? 1 : 2);
const polish = (n: number) => (n === 1 ? 0 : few(n) ? 1 : 2);
const czech = (n: number) => (n === 1 ? 0 : n >= 2 && n <= 4 ? 1 : 2);
const romanian = (n: number) => (n === 1 ? 0 : n === 0 || (n % 100 > 0 && n % 100 < 20) ? 1 : 2);
/** one|two|others */
const hebrew = (n: number) => (n === 1 ? 0 : n === 2 ? 1 : 2);
/** zero|one|two|few|many|others */
const arabic = (n: number) => (n < 3 ? n : n % 100 >= 3 && n % 100 <= 10 ? 3 : n % 100 >= 11 ? 4 : 5);

/** In the order of their names, as in a list to choose from. */
export const languages: Language[] = [
  { code: 'id', name: 'Bahasa Indonesia', form: same },
  { code: 'cs', name: 'Čeština', form: czech },
  { code: 'de', name: 'Deutsch', form: one },
  { code: 'en', name: 'English', form: one },
  { code: 'es', name: 'Español', form: one },
  { code: 'fr', name: 'Français', form: zeroOne },
  { code: 'it', name: 'Italiano', form: one },
  { code: 'hu', name: 'Magyar', form: same },
  { code: 'nl', name: 'Nederlands', form: one },
  { code: 'pl', name: 'Polski', form: polish },
  { code: 'pt', name: 'Português (Brasil)', form: zeroOne },
  { code: 'ro', name: 'Română', form: romanian },
  { code: 'sv', name: 'Svenska', form: one },
  { code: 'vi', name: 'Tiếng Việt', form: same },
  { code: 'tr', name: 'Türkçe', form: same },
  { code: 'el', name: 'Ελληνικά', form: one },
  { code: 'bg', name: 'Български', form: one },
  { code: 'kk', name: 'Қазақша', form: same },
  { code: 'ru', name: 'Русский', form: eastSlavic },
  { code: 'uk', name: 'Українська', form: eastSlavic },
  { code: 'he', name: 'עברית', rtl: true, form: hebrew },
  { code: 'ar', name: 'العربية', rtl: true, form: arabic },
  { code: 'fa', name: 'فارسی', rtl: true, form: same },
  { code: 'hi', name: 'हिन्दी', form: zeroOne },
  { code: 'bn', name: 'বাংলা', form: same },
  { code: 'th', name: 'ไทย', form: same },
  { code: 'ko', name: '한국어', form: same },
  { code: 'ja', name: '日本語', form: same },
  { code: 'zh-Hans', name: '简体中文', form: same },
  { code: 'zh-Hant', name: '繁體中文', form: same },
];

/** Codes that systems use for the same languages, and the closest one for those not translated. */
const others: Record<string, string> = { iw: 'he', in: 'id', be: 'ru' };

/** The first language of the system that the interface has. */
export function system(wanted: readonly string[] = navigator.languages ?? [navigator.language]) {
  for (const tag of wanted) {
    const [base] = tag.toLowerCase().split('-');
    const code = base === 'zh' ? (/-(hant|tw|hk|mo)\b/i.test(tag) ? 'zh-Hant' : 'zh-Hans') : others[base] ?? base;
    if (languages.some((l) => l.code === code)) return code;
  }
  return 'en';
}
