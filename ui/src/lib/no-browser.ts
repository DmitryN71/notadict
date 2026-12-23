import type { Backend } from './backend';

export function browser(): Backend {
  throw new Error('This build only works inside the app');
}
