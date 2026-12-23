/// <reference lib="webworker" />
// Browser side of the core. Dictionaries are copied into the origin private
// file system: it survives restarts and can be read synchronously.
import init, { Core } from '../wasm/dict_wasm.js';

interface Blob_ {
  size: number;
  read(pos: number, buf: Uint8Array): boolean;
  close(): void;
}

class Handle implements Blob_ {
  size: number;
  constructor(private h: FileSystemSyncAccessHandle) {
    this.size = h.getSize();
  }
  read(pos: number, buf: Uint8Array) {
    return this.h.read(buf, { at: pos }) === buf.length;
  }
  close() {
    this.h.close();
  }
}
/** For browsers without private storage: works until the page is closed. */
class Loose implements Blob_ {
  size: number;
  constructor(private f: Blob) {
    this.size = f.size;
  }
  read(pos: number, buf: Uint8Array) {
    buf.set(new Uint8Array(new FileReaderSync().readAsArrayBuffer(this.f.slice(pos, pos + buf.length))));
    return true;
  }
  close() {}
}

const files = new Map<string, Blob_>();
const own = new Map<string, Blob_>();
const unsaved = new Map<string, Uint8Array>();
let filesDir: FileSystemDirectoryHandle | undefined;
let ownDir: FileSystemDirectoryHandle | undefined;

const host = {
  list: () => JSON.stringify([...files].map(([path, f]) => [path, f.size])),
  size: (mine: boolean, path: string) => (mine ? own : files).get(path)?.size ?? -1,
  read: (mine: boolean, path: string, pos: number, buf: Uint8Array) => (mine ? own : files).get(path)?.read(pos, buf) ?? false,
  write(path: string, data: Uint8Array) {
    // `data` is a view into WebAssembly memory.
    const copy = data.slice();
    own.get(path)?.close();
    own.set(path, new Loose(new Blob([copy])));
    unsaved.set(path, copy);
  },
};

// Folders are flattened into names, since a sync handle needs an open file and
// nesting would only add steps.
const encode = (path: string) => encodeURIComponent(path);
const decode = (name: string) => decodeURIComponent(name);

async function openAll(dir: FileSystemDirectoryHandle, into: Map<string, Blob_>) {
  for await (const [name, h] of dir as any) {
    if (h.kind === 'file' && !into.has(decode(name))) into.set(decode(name), new Handle(await h.createSyncAccessHandle()));
  }
}

async function save(dir: FileSystemDirectoryHandle, path: string, source: Blob, progress?: (part: number) => void) {
  const h = await (await dir.getFileHandle(encode(path), { create: true })).createSyncAccessHandle();
  try {
    h.truncate(0);
    const step = 8 << 20;
    for (let at = 0; at < source.size; at += step) {
      h.write(new Uint8Array(await source.slice(at, at + step).arrayBuffer()), { at });
      progress?.(Math.min(1, (at + step) / source.size));
    }
    h.flush();
  } finally {
    h.close();
  }
}

const start = (async () => {
  await init();
  try {
    const root = await navigator.storage.getDirectory();
    filesDir = await root.getDirectoryHandle('dictionaries', { create: true });
    ownDir = await root.getDirectoryHandle('index', { create: true });
    await openAll(filesDir, files);
    await openAll(ownDir, own);
  } catch (e) {
    if ((e as Error).name === 'NoModificationAllowedError') throw 'busy';
    filesDir = ownDir = undefined;
  }
  return new Core(host as any);
})();

const extra: Record<string, (args: any, progress: (name: string, part: number) => void) => Promise<unknown>> = {
  async import(list: File[], progress) {
    void navigator.storage?.persist?.();
    for (const f of list) {
      const path = f.webkitRelativePath || f.name;
      files.get(path)?.close();
      files.delete(path);
      if (filesDir) await save(filesDir, path, f, (p) => progress(f.name, p));
      else files.set(path, new Loose(f));
    }
    if (filesDir) await openAll(filesDir, files);
  },
  /** Deletes a dictionary with everything that belongs to it. */
  async remove(main: string) {
    const stem = main.replace(/(\.dsl)?\.[^./]+$/i, '').toLowerCase();
    const companion = /^(\.\d+)?\.(mdx|mdd|lsd|ifo|idx|syn|dict|dsl|dsl\.files\.zip)(\.dz|\.gz)?$/;
    for (const p of [...files.keys()]) {
      const low = p.toLowerCase();
      if (!low.startsWith(stem) || !companion.test(low.slice(stem.length))) continue;
      files.get(p)!.close();
      files.delete(p);
      await filesDir?.removeEntry(encode(p));
    }
  },
};

// One request at a time, in order: the core is synchronous anyway.
let queue: Promise<unknown> = Promise.resolve();
onmessage = ({ data: { id, method, args } }) => {
  queue = queue.then(async () => {
    try {
      const core = await start;
      const result = extra[method]
        ? await extra[method](args, (name, progress) => postMessage({ id, name, progress }))
        : JSON.parse(core.call(method, JSON.stringify(args)));
      if (ownDir) {
        for (const [path, data] of unsaved) await save(ownDir, path, new Blob([data as BlobPart]));
        unsaved.clear();
      }
      postMessage({ id, result });
    } catch (e) {
      postMessage({ id, error: String((e as Error)?.message ?? e) });
    }
  });
};
