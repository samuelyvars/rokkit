/** Stroke icons drawn on a 20×20 grid. */
export const icons = {
  static: ["M4.5 10a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0 -11 0"],
  wave: ["M2 10c2.7-5 5.3-5 8 0s5.3 5 8 0"],
  roccat: ["M10 2.5v4M10 13.5v4M2.5 10h4M13.5 10h4M5 5l2 2M13 13l2 2M15 5l-2 2M7 13l-2 2"],
  power: ["M10 3v6.5", "M6 5.6a6 6 0 1 0 8 0"],
  speed: ["M3 14l4-4 3 3 7-7", "M13 6h4v4"],
  brightness: [
    "M6.8 10a3.2 3.2 0 1 0 6.4 0a3.2 3.2 0 1 0 -6.4 0",
    "M10 2v2M10 16v2M2 10h2M16 10h2M4.3 4.3l1.4 1.4M14.3 14.3l1.4 1.4M15.7 4.3l-1.4 1.4M5.7 14.3l-1.4 1.4",
  ],
} as const;

export type IconName = keyof typeof icons;
