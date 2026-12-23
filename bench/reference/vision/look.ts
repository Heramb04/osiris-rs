export { sourceOf, type VisionCamera };

export interface Look {
  status: 'working' | 'done' | 'error';
  mode: 'frame' | 'watch';
  /** Who asked: the reader, or OI Assist. */
  by: 'you' | 'oi';
  error?: string;
  /** The frame the boxes were found on, as an object URL. */
  frame?: string;
  /**
   * While the first frame is read: its size, which pass of how many is
   * running over which part of it (none yet while the detector loads), and
   * how many objects the passes so far have found.
   */
  scan?: { width: number; height: number; pass: number; of: number; region: Region | null; found: number };
  analysis?: FrameAnalysis;
  /** The analysis is the look's first, so the overlay reveals it rather than swapping boxes in place. */
  reveal?: boolean;
  /**
   * A watch: how long, how far through, and once done what it came to. On a
   * live stream, also what it has counted so far, which number each box in the
   * frame shown has in that count, and which boxes were counted on this frame.
   */
  watch?: { seconds: number; elapsed: number; summary?: WatchSummary; count?: WatchCount };
  /** The vehicles named by the reader's own model, by their index among the detections. */
  identify?: { status: 'working' | 'done' | 'error'; error?: string; byIndex: Record<number, Identity> };
}

export interface WatchCount { tally: Tally; numbers: (number | null)[]; fresh: number[] }

const looks = new Map<string, Look>();
const running = new Map<string, AbortController>();
const videos = new Map<string, HTMLVideoElement>();
const listeners = new Set<() => void>();

function set(id: string, next: Look | null) {
  const prev = looks.get(id);
  if (prev?.frame && prev.frame !== next?.frame) URL.revokeObjectURL(prev.frame);
  if (next) looks.set(id, next); else looks.delete(id);
  for (const l of listeners) l();
}

const subscribe = (l: () => void) => { listeners.add(l); return () => listeners.delete(l); };

/** The look at a camera, for its overlay. */
export function useLook(id: string | null | undefined): Look | null {
  return useSyncExternalStore(subscribe, () => (id ? looks.get(id) ?? null : null), () => null);
}

const NONE: (Look | null)[] = [];

/** The looks at several cameras, in order: for the camera wall's totals. */
export function useLooks(ids: readonly string[]): (Look | null)[] {
  const last = useRef<(Look | null)[]>(NONE);
  const read = () => {
    const now = ids.map(id => looks.get(id) ?? null);
    const prev = last.current;
    // The same looks as last time are the same snapshot, or React would render for ever.
    if (prev.length === now.length && prev.every((l, i) => l === now[i])) return prev;
    last.current = now;
    return now;
  };
  return useSyncExternalStore(subscribe, read, () => NONE);
}

/** How many viewers show each camera. */
const shown = new Map<string, number>();

/**
 * A viewer shows a camera: its look lasts while any viewer shows it, and is
 * stopped once none has for a moment. The moment is what lets a viewer that
 * mounts again at once (React's development checks do) keep it.
 */
export function showLook(id: string): () => void {
  shown.set(id, (shown.get(id) ?? 0) + 1);
  return () => {
    const n = (shown.get(id) ?? 1) - 1;
    if (n > 0) { shown.set(id, n); return; }
    shown.delete(id);
    setTimeout(() => { if (!shown.has(id)) clearLook(id); }, 0);
  };
}

/** The camera viewer says which <video> is playing a stream camera, so its frames can be read. */
export function registerVideo(id: string, video: HTMLVideoElement | null) {
  if (video) videos.set(id, video); else videos.delete(id);
}

/**
 * The reader is about to look at a camera (a pointer over Analyze, a finger
 * on it): load the detector, and fetch a still camera's frame, so the click
 * finds both on their way.
 */
export function prime(camera: VisionCamera) {
  warmUp();
  if (sourceOf(camera) === 'still') fetchStillEarly(camera.id);
}

/** Stops a look and clears its overlay. */
export function clearLook(id: string) {
  running.get(id)?.abort();
  running.delete(id);
  forgetSession(id);
  set(id, null);
}

const sleep = (ms: number, signal: AbortSignal) => new Promise<void>((resolve, reject) => {
  const t = setTimeout(resolve, ms);
  signal.addEventListener('abort', () => { clearTimeout(t); reject(signal.reason); }, { once: true });
});

/** Waits for the viewer to start playing a stream camera, up to `ms`. */
async function videoFor(id: string, signal: AbortSignal, ms = 10_000): Promise<HTMLVideoElement> {
  const until = Date.now() + ms;
  for (;;) {
    const v = videos.get(id);
    if (v && v.readyState >= 2 && v.videoWidth) return v;
    if (Date.now() > until) throw new Error('The stream did not start playing');
    await sleep(250, signal);
  }
}

/**
 * Seconds between frames in a watch: a still camera's picture is held for a
 * few seconds anyway. A live watch counts everything that passes, so it reads
 * up to four frames a second, fewer on a device whose detector is slower.
 */
const STEP = { still: 5, video: 0.25 } as const;

export interface LookResult { camera: string; analysis: FrameAnalysis; watch?: WatchSummary; text: string }

/**
 * Looks at a camera: one frame, or with `watch` seconds a run of frames, each
 * counted. Starting a new look at a camera stops the one before.
 */
export async function look(camera: VisionCamera, options: { watch?: number; by?: 'you' | 'oi' } = {}): Promise<LookResult> {
  const source = sourceOf(camera);
  if (!source) throw new Error('This camera is a web player, so its picture cannot be read');
  const id = camera.id;
  running.get(id)?.abort();
  const controller = new AbortController();
  running.set(id, controller);
  const { signal } = controller;
  const seconds = Math.max(0, Math.min(60, Math.round(options.watch ?? 0)));
  const mode = seconds > 0 ? 'watch' : 'frame';
  const by = options.by ?? 'you';
  const base: Look = { status: 'working', mode, by, ...(mode === 'watch' ? { watch: { seconds, elapsed: 0 } } : {}) };
  set(id, base);
  forgetSession(id);

  const samples: FrameAnalysis[] = [];
  const tracker = source === 'video' && mode === 'watch' ? new Tracker() : null;
  let count: WatchCount | undefined;
  let media: number | undefined;
  const started = Date.now();
  try {
    for (;;) {
      const grab: Grab = source === 'still' ? await grabStill(id, signal) : await grabVideo(await videoFor(id, signal));
      if (signal.aborted) { grab.image.close(); URL.revokeObjectURL(grab.url); throw signal.reason; }
      // A stream that is buffering shows the frame already read: counted again after it caught up, its cars would be new ones.
      if (tracker && grab.media !== undefined && grab.media === media) {
        grab.image.close();
        URL.revokeObjectURL(grab.url);
        if ((Date.now() - started) / 1000 >= seconds) break;
        await sleep(STEP.video * 1000, signal);
        continue;
      }
      media = grab.media;
      const first = samples.length === 0;
      // The first frame is shown as soon as it is in hand, and each pass of the detector as it begins.
      if (first) set(id, { ...base, frame: grab.url, scan: { width: grab.image.width, height: grab.image.height, pass: 0, of: 0, region: null, found: 0 } });
      const analysis = await analyseBitmap(grab.image, grab.at, id, {
        // A live watch wants several frames a second, so it reads each one once.
        tiles: !(source === 'video' && mode === 'watch'),
        onPass: first ? p => { const now = looks.get(id); if (now?.scan && !signal.aborted) set(id, { ...now, scan: { ...now.scan, ...p } }); } : undefined,
      });
      if (signal.aborted) { if (!first) URL.revokeObjectURL(grab.url); throw signal.reason; }
      samples.push(analysis);
      // Timed by the stream's own clock, so a stall does not read as the cars having raced ahead.
      if (tracker) count = { ...tracker.update(analysis.detections, (grab.media ?? 0) * 1000), tally: tracker.tally() };
      const elapsed = Math.min(seconds, (Date.now() - started) / 1000);
      set(id, { ...base, frame: grab.url, analysis, reveal: first, ...(mode === 'watch' ? { watch: { seconds, elapsed, count } } : {}) });
      if (mode === 'frame' || elapsed >= seconds) break;
      // Frames on a fixed beat from the start, so a slow fetch does not stretch the watch.
      await sleep(Math.max(0, started + samples.length * STEP[source] * 1000 - Date.now()), signal);
    }
    const last = samples[samples.length - 1];
    const watch = mode === 'watch' ? summariseWatch(samples, seconds, count?.tally) : undefined;
    const current = looks.get(id);
    set(id, { ...base, status: 'done', frame: current?.frame, analysis: last, reveal: current?.reveal, ...(watch ? { watch: { seconds, elapsed: seconds, summary: watch, count } } : {}) });
    return { camera: id, analysis: last, watch, text: describeFrame(last) };
  } catch (err) {
    if (signal.aborted) throw new Error('The look was stopped');
    const message = err instanceof Error ? err.message : 'The camera could not be analysed';
    set(id, { ...base, status: 'error', error: message, frame: looks.get(id)?.frame });
    throw new Error(message);
  } finally {
    // Done with the detector: its worker is free for the next camera (a newer look at this one keeps its own).
    if (running.get(id) === controller) { running.delete(id); forgetSession(id); }
  }
}
