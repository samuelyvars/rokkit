const INFO_DURATION_MS = 1400;
const ERROR_DURATION_MS = 4000;

/** A short message shown at the bottom of the keyboard preview. */
class Toast {
  message = $state("");
  isError = $state(false);
  visible = $state(false);
  #timer: ReturnType<typeof setTimeout> | undefined;

  show(message: string, { error = false } = {}) {
    this.message = message;
    this.isError = error;
    this.visible = true;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(
      () => (this.visible = false),
      error ? ERROR_DURATION_MS : INFO_DURATION_MS,
    );
  }
}

export const toast = new Toast();
