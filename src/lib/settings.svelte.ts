import { KeyboardLayout } from "./layout";

export type LightingMode = "static" | "wave" | "default" | "off";
export type LayoutChoice = "auto" | KeyboardLayout;

export interface Settings {
  mode: LightingMode;
  /** 1..=100 (%) */
  brightness: number;
  /** 1..=11, used by the wave effect */
  speed: number;
  /** Color used to paint keys, as #rrggbb. */
  color: string;
  /** Per-key colors for the static mode, by LED id. Missing keys are unlit. */
  colors: Record<number, string>;
  layout: LayoutChoice;
}

const STORAGE_KEY = "rokkit";

const DEFAULTS: Settings = {
  mode: "static",
  brightness: 100,
  speed: 6,
  color: "#ff6a2b",
  colors: {},
  layout: "auto",
};

function load(): Settings {
  try {
    const stored = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
    const settings = { ...DEFAULTS, ...stored };
    // Older versions stored the layout as a string.
    if (settings.layout !== "auto") settings.layout = Number(settings.layout) as KeyboardLayout;
    return settings;
  } catch {
    return { ...DEFAULTS };
  }
}

export function saveSettings(settings: Settings) {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
}

/** Persisted user settings, shared by the whole app. */
export const settings: Settings = $state(load());
