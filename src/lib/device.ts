/** Typed wrappers around the Tauri commands exposed by the Rust backend. */
import { invoke } from "@tauri-apps/api/core";
import type { Key, KeyboardLayout } from "./layout";
import type { LightingMode, Settings } from "./settings.svelte";

export interface DeviceInfo {
  name: string;
  pid: number;
  firmware: string;
  layout: KeyboardLayout;
}

export interface DeviceError {
  kind: "permission" | "notFound" | "hid";
  message: string;
}

/** [LED id, red, green, blue] */
type LedColor = [number, number, number, number];

export interface LightingRequest {
  mode: LightingMode;
  speed: number;
  brightness: number;
  leds: LedColor[];
}

export const getDeviceInfo = () => invoke<DeviceInfo>("device_info");

export const applyLighting = (request: LightingRequest) =>
  invoke<void>("apply_lighting", { request });

export const openPrivacySettings = () => invoke<void>("open_privacy_settings");

export function toDeviceError(error: unknown): DeviceError {
  if (typeof error === "object" && error !== null && "kind" in error && "message" in error) {
    return error as DeviceError;
  }
  return { kind: "hid", message: String(error) };
}

function hexToRgb(hex: string): [number, number, number] {
  const value = parseInt(hex.slice(1), 16);
  return [(value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff];
}

/** Builds the request sent to the keyboard from the current settings. */
export function lightingRequest(settings: Settings, keys: Key[]): LightingRequest {
  const leds: LedColor[] =
    settings.mode === "static"
      ? keys.map((key) => [key.id, ...hexToRgb(settings.colors[key.id] ?? "#000000")])
      : [];
  return {
    mode: settings.mode,
    speed: settings.speed,
    brightness: settings.brightness,
    leds,
  };
}
