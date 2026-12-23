export const LABELS = ['person', 'bicycle', 'car', 'motorcycle', 'airplane', 'bus', 'train', 'truck', 'boat'] as const;
export type Label = typeof LABELS[number];

/** The vehicles a road camera is usually asked about. */
export const VEHICLES: readonly Label[] = ['car', 'truck', 'bus', 'motorcycle'];

export interface Detection {
  label: Label;
  /** objectness × class score, 0–1 */
  score: number;
  /** x, y, width, height in the frame's own pixels */
  box: [number, number, number, number];
  /** A vehicle's colour; null where the picture has none to read (an infrared night camera). */
  colour?: Colour | null;
}
