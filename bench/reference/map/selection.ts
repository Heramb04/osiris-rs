import {layoutTile,tilesOverlap,tileHeight,type TileGeometry} from './map-tile-layout.ts';
import {previewMedia,VIDEO_KINDS,type PreviewKind} from './camera-preview.ts';
const MIN_ZOOM = 13;
const MAX_TILES = 8;
/** Simultaneously decoding tiles. Snapshots fill whatever is left of MAX_TILES. */
const MAX_VIDEO_TILES = 4;

/** 16:9 frame, so nothing is letterboxed inside its own container. */
const GEOM: TileGeometry = { width: 176, imageHeight: 99, labelHeight: 20, gap: 26 };
const TILE_W = GEOM.width;
const IMG_H = GEOM.imageHeight;
const LABEL_H = GEOM.labelHeight;
const GAP = GEOM.gap;
const TILE_H = tileHeight(GEOM);

/** Placement lives in lib/map-tile-layout — the live-news tiles share it. */
function layout(pt: { x: number; y: number }, width: number, height: number) {
  return layoutTile(pt, { width, height }, GEOM);
}
export interface PreviewCamera {
  id: string;
  name: string;
  lng: number;
  lat: number;
  feed_url: string;
  city?: string;
  country?: string;
  source?: string;
  stream_url?: string;
  stream_type?: string;
  external_url?: string;
  /** Resolved once during selection — see lib/camera-preview. */
  media: { kind: PreviewKind; url: string };
}
export function selectPreviews(map,active,prev){
  let out=prev;
  function setCams(fn){out=fn(prev)}
  function recompute(){
    if (!map || !active || map.getZoom() < MIN_ZOOM) {
      setCams(prev => (prev.length ? [] : prev));
      return;
    }

    let feats;
    try {
      feats = map.queryRenderedFeatures({ layers: ['cctv-dots'] });
    } catch {
      return; // layer not added yet
    }

    const canvas = map.getCanvas();
    const cx = canvas.clientWidth / 2;
    const cy = canvas.clientHeight / 2;

    const seen = new Set<string>();
    const candidates: { cam: PreviewCamera; box: ReturnType<typeof layout>; d: number }[] = [];

    for (const f of feats) {
      const p = (f.properties ?? {}) as Record<string, unknown>;
      const id = String(p.id ?? '');
      if (!id || seen.has(id)) continue;

      const str = (k: string) => (p[k] ? String(p[k]) : undefined);
      /* What this camera can actually show in a tile. Null means it needs an
         embed, or has no usable URL — either way it stays a dot. */
      const media = previewMedia({ stream_type: str('stream_type'), feed_url: str('feed_url'), stream_url: str('stream_url') });
      if (!media) continue;

      const coords = (f.geometry as { coordinates?: [number, number] })?.coordinates;
      if (!coords) continue;
      seen.add(id);

      const pt = map.project(coords);
      candidates.push({
        cam: {
          id,
          name: String(p.name ?? 'CAMERA'),
          lng: coords[0],
          lat: coords[1],
          feed_url: String(p.feed_url ?? ''),
          city: str('city'),
          country: str('country'),
          source: str('source'),
          stream_url: str('stream_url'),
          stream_type: str('stream_type'),
          external_url: str('external_url'),
          media,
        },
        box: layout(pt, canvas.clientWidth, canvas.clientHeight),
        d: (pt.x - cx) ** 2 + (pt.y - cy) ** 2,
      });
    }

    /* Nearest the middle of the screen first, then drop any tile that would
       land on top of one already taken — overlapping frames read as one
       unusable smear rather than as several cameras. */
    candidates.sort((a, b) => a.d - b.d);
    const picked: typeof candidates = [];
    let videos = 0;
    for (const c of candidates) {
      if (picked.length >= MAX_TILES) break;
      /* Decoding is the expensive part, so the moving tiles are rationed
         separately. A video camera past the cap is skipped rather than
         ending the search: the snapshot behind it can still have the slot. */
      const isVideo = VIDEO_KINDS.has(c.cam.media.kind);
      if (isVideo && videos >= MAX_VIDEO_TILES) continue;
      const clash = picked.some(p => tilesOverlap(p.box, c.box, GEOM));
      if (clash) continue;
      picked.push(c);
      if (isVideo) videos++;
    }

    setCams(prev => {
      const same = prev.length === picked.length && prev.every((p, i) => p.id === picked[i].cam.id);
      return same ? prev : picked.map(p => p.cam);
    });
  }
  recompute();return out;
}
