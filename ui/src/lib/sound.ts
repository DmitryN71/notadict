import { backend } from './backend';

let audio: HTMLAudioElement | undefined;

/** Plays a recording from a dictionary. */
export async function play(id: string, name: string) {
  const s = await backend.call('media', { id, name });
  audio?.pause();
  audio = new Audio(`data:${s.mime};base64,${s.data}`);
  await audio.play();
}
