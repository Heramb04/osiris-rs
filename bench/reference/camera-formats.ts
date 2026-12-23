export const FORMATS = ['hls', 'mjpeg', 'mp4', 'jpg', 'iframe'] as const;
export type CameraFormat = typeof FORMATS[number];
export const LIVE_FORMATS: readonly CameraFormat[] = ['hls', 'mjpeg'];
export const FORMAT_KEY = 'osiris.map.cameraFormats.v1';
export type CameraCounts = Record<CameraFormat, number>;
type Camera = { stream_type?: unknown; feed_url?: unknown; stream_url?: unknown; external_url?: unknown };

export function cameraFormat(camera: Camera): CameraFormat {
  // Most stills omit stream_type. Link-only records open at their provider.
  if (!camera.feed_url && !camera.stream_url && camera.external_url) return 'iframe';
  const kind = String(camera.stream_type ?? 'jpg').trim().toLowerCase();
  return FORMATS.find(key => key === kind) ?? 'jpg';
}

export function restoreFormats(raw: string | null): readonly CameraFormat[] {
  if (!raw) return FORMATS;
  try {
    const saved = JSON.parse(raw);
    if (!Array.isArray(saved)) return FORMATS;
    const valid = FORMATS.filter(key => saved.includes(key));
    return valid.length ? valid : FORMATS;
  } catch { return FORMATS; }
}

export function countFormats(rows: readonly Camera[] = []): CameraCounts {
  const counts = { hls: 0, mjpeg: 0, mp4: 0, jpg: 0, iframe: 0 };
  for (const camera of rows) counts[cameraFormat(camera)]++;
  return counts;
}

export function filterCameras<T extends Camera>(rows: T[], selected: readonly CameraFormat[]): T[] {
  if (FORMATS.every(key => selected.includes(key))) return rows;
  return rows.filter(camera => selected.includes(cameraFormat(camera)));
}
