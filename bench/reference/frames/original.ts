// Excerpts from Osiris src/lib/vision/frames.ts. See docs/UPSTREAM-LICENSE.
// The route constants below replace imports of the four network adapters.
const LOOKED_UP=['singapore','estonia','japan-roads','chile'].map(s=>['/api/cctv/'+s+'?']);
const str = (v: unknown) => (typeof v === 'string' ? v : '');

const httpUrl = (v: string) => (/^https?:\/\/[^\s]+$/i.test(v) ? v : undefined);

/** The still image a catalogue entry points at: its snapshot, unwrapped from the camera proxy where it goes through one. */
export function stillOf(raw: Record<string, unknown>): string | null {
  const type = str(raw.stream_type) || 'jpg';
  const feed = str(raw.feed_url);
  // An MP4 camera's feed_url, where it has one, is a still of the clip's moment (TfL).
  if ((type !== 'jpg' && type !== 'mp4') || !feed) return null;
  if (LOOKED_UP.some(([prefix]) => feed.startsWith(prefix))) return feed;
  if (feed.startsWith('/api/cctv/proxy?')) {
    const inner = new URLSearchParams(feed.slice(feed.indexOf('?') + 1)).get('url') ?? '';
    return httpUrl(inner) ?? null;
  }
  return httpUrl(feed) ?? null;
}

export function sniffImage(b: Uint8Array): string | null {
  if (b.length >= 3 && b[0] === 0xff && b[1] === 0xd8 && b[2] === 0xff) return 'image/jpeg';
  if (b.length >= 8 && b[0] === 0x89 && b[1] === 0x50 && b[2] === 0x4e && b[3] === 0x47) return 'image/png';
  if (b.length >= 12 && String.fromCharCode(...b.subarray(0, 4)) === 'RIFF' && String.fromCharCode(...b.subarray(8, 12)) === 'WEBP') return 'image/webp';
  if (b.length >= 4 && String.fromCharCode(...b.subarray(0, 4)) === 'GIF8') return 'image/gif';
  return null;
}
