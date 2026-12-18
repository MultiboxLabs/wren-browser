import type { Toast, ToastNamed } from "./types.generated";

export type { Toast };

export const toast = {
  /** Null while none is showing; Chromium decides when each goes. */
  state: () => wren.invoke<Toast | null>("toast.state"),
  onState: (listener: (toast: Toast | null) => void) => wren.on<Toast | null>("toast.state", listener),
  /** Its button, as Chrome's: it does what it says, and the toast goes. */
  press: (id: number) => wren.invoke<null>("toast.press", { id } satisfies ToastNamed),
  /** Closes it before Chromium's time for it is up; "toast.state" follows. */
  close: (id: number) => wren.invoke<null>("toast.close", { id } satisfies ToastNamed)
};
