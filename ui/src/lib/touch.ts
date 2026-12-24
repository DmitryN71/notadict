// A long press belongs to the app, not to the browser it is drawn by. Articles
// have documents of their own, where text is selected as usual.
import { native } from './backend';

addEventListener('contextmenu', (e) => {
  const typed = (e.target as Element).closest('input, textarea');
  // In a browser on a computer its menu is expected.
  if (!typed && (native || (e as PointerEvent).pointerType === 'touch')) e.preventDefault();
});
