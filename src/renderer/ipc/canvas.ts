/**
 * What the main menu asks of the canvas of a window laid out as a stack, one
 * way (-1) or the other (1): the row above or below, the tab before or after in
 * the active one's row, or its page narrower or wider.
 */
export type CanvasStep = { step: "row" | "tab" | "width"; by: number };

export const canvas = {
  onStep: (listener: (step: CanvasStep) => void) => wren.on<CanvasStep>("canvas.step", listener),
  /** How wide a tab's page is, as a share of the canvas's room, which the app keeps with its row. */
  setWidth: (tab: number, width: number) => wren.invoke<null>("canvas.setWidth", { tab, width })
};
