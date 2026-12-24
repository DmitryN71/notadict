// The language in use. Whatever reads it is drawn again when it changes.
import { languages } from './languages';

let now = $state.raw({ code: 'en', table: {} as object });
/** Names of languages in the present one, when the browser does not know them. */
let names = $state.raw<Record<string, string>>({});
let kind = $derived(languages.find((l) => l.code === now.code)!);

/** Runs again whenever something it reads changes, as long as the app is open. */
export const follow = (f: () => void) =>
  $effect.root(() => {
    $effect(f);
  });

export const language = {
  get code() {
    return now.code;
  },
  get table() {
    return now.table;
  },
  get rtl() {
    return !!kind.rtl;
  },
  get names() {
    return names;
  },
  set names(all) {
    names = all;
  },
  form: (n: number) => kind.form(n),
  set(code: string, table: object) {
    now = { code, table };
    names = {};
  },
};
