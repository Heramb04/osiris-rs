export const LABELS = ['person', 'bicycle', 'car', 'motorcycle', 'airplane', 'bus', 'train', 'truck', 'boat'] as const;
export type Label = typeof LABELS[number];

/** The vehicles a road camera is usually asked about. */
export const VEHICLES: readonly Label[] = ['car', 'truck', 'bus', 'motorcycle'];
