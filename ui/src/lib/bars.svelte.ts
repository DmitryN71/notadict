// Which buttons the bars hold, and in what order.
import type { Key } from './i18n';
import type { IconName } from './Icon.svelte';
import { prefs } from './settings.svelte.ts';

/** Every button there is: its picture, what it does, and a caption short enough to stand under it. */
export const buttons = {
  search: ['search', 'search', 'searchShort'],
  toc: ['contents', 'dictsHere', 'tocShort'],
  speak: ['speak', 'speak', 'speakShort'],
  prev: ['undo', 'wordBack', 'wordBackShort'],
  next: ['redo', 'wordForward', 'wordForwardShort'],
  star: ['star', 'favoritesAdd', 'starShort'],
  note: ['note', 'noteAdd', 'noteText'],
  find: ['find', 'findOnPage', 'findShort'],
  copy: ['copy', 'copyWordAny', 'copyShort'],
  copyArticle: ['copy', 'copyArticle', 'copyArticleShort'],
  share: ['share', 'shareArticle', 'shareShort'],
  groups: ['books', 'groups', 'groupShort'],
  newTab: ['plus', 'tabNew', 'tabNewShort'],
  tabs: ['grid', 'tabsAll', 'tabs'],
  pageDown: ['down', 'pageDown', 'pageDownShort'],
  pageUp: ['up', 'pageUp', 'pageUpShort'],
  nextDict: ['nextDict', 'nextDict', 'nextDictShort'],
  prevDict: ['prevDict', 'previousDict', 'previousDictShort'],
  smaller: ['smaller', 'textSmaller', 'smaller'],
  bigger: ['bigger', 'textBigger', 'bigger'],
  theme: ['theme', 'theme', 'setTheme'],
  paste: ['paste', 'paste', 'pasteShort'],
  random: ['shuffle', 'random', 'randomShort'],
  review: ['cards', 'review', 'review'],
  home: ['search', 'searchShort', 'searchShort'],
  favorites: ['star', 'favorites', 'favorites'],
  progress: ['chart', 'progress', 'progress'],
  dicts: ['books', 'dicts', 'dicts'],
  settings: ['gear', 'settings', 'settings'],
  more: ['more', 'moreShort', 'moreShort'],
} satisfies Record<string, [IconName, Key, Key]>;
export type ButtonId = keyof typeof buttons;

/** The bar of sections, and the two around an article. */
export type Place = 'main' | 'top' | 'bottom';
export const places: Record<Place, {
  name: Key;
  about: Key;
  start: ButtonId[];
  /** More would not fit on a small phone. */
  most: number;
  /** Without these there would be no way to some parts of the app. */
  locked: ButtonId[];
  offer: ButtonId[];
}> = {
  bottom: {
    name: 'barBottom',
    about: 'barBottomAbout',
    start: ['search', 'toc', 'speak', 'prev', 'more'],
    most: 7,
    locked: ['more'],
    offer: ['search', 'toc', 'speak', 'prev', 'next', 'star', 'note', 'find', 'copy', 'copyArticle', 'share', 'groups', 'newTab', 'tabs', 'pageDown', 'pageUp', 'nextDict', 'prevDict',
      'smaller', 'bigger', 'theme', 'paste', 'random', 'favorites', 'progress', 'dicts', 'settings', 'more'],
  },
  top: {
    name: 'barTop',
    about: 'barTopAbout',
    start: ['groups', 'star'],
    most: 3,
    locked: [],
    offer: ['groups', 'star', 'speak', 'toc', 'prev', 'next', 'note', 'find', 'copy', 'copyArticle', 'share', 'newTab', 'tabs', 'smaller', 'bigger', 'theme'],
  },
  main: {
    name: 'barMain',
    about: 'barMainAbout',
    start: ['home', 'favorites', 'progress', 'dicts', 'settings'],
    most: 7,
    locked: ['home', 'settings'],
    offer: ['home', 'favorites', 'progress', 'dicts', 'settings', 'review', 'random', 'paste', 'newTab', 'tabs', 'groups', 'theme', 'pageDown', 'pageUp'],
  },
};

const ARROWS: ButtonId[] = ['pageDown', 'pageUp', 'nextDict', 'prevDict'];
/** The arrows that the settings ask for. */
const wanted = (place: Place) => (place === 'top' ? '' : place === 'main' ? (prefs.reader ? 'pages' : '') : prefs.arrows || (prefs.reader ? 'pages' : ''));

function withArrows(list: ButtonId[], place: Place, arrows: string) {
  const rest = list.filter((id) => !ARROWS.includes(id));
  if (!arrows) return rest;
  const pair: ButtonId[] = arrows === 'dicts' ? ['nextDict', 'prevDict'] : ['pageDown', 'pageUp'];
  if (place === 'main') return [...rest, ...pair];
  // On both sides of the middle, under the thumbs.
  const middle = Math.floor(rest.length / 2);
  return [...rest.slice(0, middle), pair[0], ...rest.slice(middle, middle + 1), pair[1], ...rest.slice(middle + 1)];
}

/** What stands in a bar now. */
export function bar(place: Place): ButtonId[] {
  const own = prefs.bars[place];
  const arrows = wanted(place);
  if (!own) return withArrows(places[place].start, place, arrows);
  // A copy of the settings may come from another version.
  const list = own.list.filter((id) => id in buttons);
  for (const id of places[place].locked) if (!list.includes(id)) list.push(id);
  // The setting has changed since: it wins over the arrows of that time.
  return own.arrows === arrows ? list : withArrows(list, place, arrows);
}
export function arrange(place: Place, list: ButtonId[]) {
  prefs.bars[place] = { list, arrows: wanted(place) };
}
export const restore = (place: Place) => delete prefs.bars[place];
export const isOwn = (place: Place) => !!prefs.bars[place];
