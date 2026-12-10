import {
  applyLighting,
  getDeviceInfo,
  toDeviceError,
  type DeviceInfo,
  type LightingRequest,
} from "./device";
import { toast } from "./toast.svelte";

/** Delay between reconnection attempts while the keyboard is missing. */
const RETRY_DELAY_MS = 3000;
/** Groups quick successive changes (dragging a slider) into one write. */
const APPLY_DEBOUNCE_MS = 180;

export type ConnectionStatus = "searching" | "connected" | "disconnected";

/** Tracks the keyboard connection and serializes writes to it. */
class Connection {
  status: ConnectionStatus = $state("searching");
  info: DeviceInfo | null = $state(null);
  permissionRequired = $state(false);

  #retryTimer: ReturnType<typeof setTimeout> | undefined;
  #applyTimer: ReturnType<typeof setTimeout> | undefined;
  #writing = false;
  #queuedRequest: (() => LightingRequest) | null = null;

  /** Looks for the keyboard. With `announce`, the result is shown to the user. */
  async connect({ announce = false } = {}) {
    clearTimeout(this.#retryTimer);
    try {
      this.info = await getDeviceInfo();
      this.#markConnected();
      if (announce) toast.show("Keyboard connected");
    } catch (error) {
      this.#markFailed(error, announce);
    }
  }

  /**
   * Sends the lighting to the keyboard after a short delay. `request` is
   * evaluated when the write happens, so the latest settings are always sent.
   */
  scheduleApply(request: () => LightingRequest) {
    clearTimeout(this.#applyTimer);
    this.#applyTimer = setTimeout(() => this.#write(request), APPLY_DEBOUNCE_MS);
  }

  async #write(request: () => LightingRequest) {
    if (this.#writing) {
      this.#queuedRequest = request;
      return;
    }
    this.#writing = true;
    try {
      await applyLighting(request());
      this.#markConnected();
      toast.show("Saved to keyboard");
    } catch (error) {
      this.#markFailed(error, true);
    } finally {
      this.#writing = false;
    }
    const queued = this.#queuedRequest;
    this.#queuedRequest = null;
    if (queued) await this.#write(queued);
  }

  #markConnected() {
    this.status = "connected";
    this.permissionRequired = false;
  }

  #markFailed(error: unknown, notify: boolean) {
    const { kind, message } = toDeviceError(error);
    this.status = "disconnected";
    this.permissionRequired = kind === "permission";
    if (notify && !this.permissionRequired) toast.show(message, { error: true });
    clearTimeout(this.#retryTimer);
    this.#retryTimer = setTimeout(() => this.connect(), RETRY_DELAY_MS);
  }
}

export const connection = new Connection();
