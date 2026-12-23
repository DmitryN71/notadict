export interface Tab {
  id: number;
  word: string;
  scroll: number;
  /** How the first article begins, and whose it is. */
  gist?: string;
  dict?: string;
}
