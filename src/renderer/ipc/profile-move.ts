// Asking before tabs go to another profile, where they are made again
// without their history: a drop of tabs of the list, or a Mini Wren's page
// opened as a tab. src/main/ipc/profile_move.rs is the app's side.

import type { SidebarCrossing } from "./types.generated";

/** What goes to another profile, which the page asks about before it does (components/profile-move-dialog.tsx). */
export type MoveQuestion = SidebarCrossing;

export const profileMove = {
  /** A move would make tabs again in another profile: it waits for `answer`. */
  onAsk: (listener: (question: MoveQuestion) => void) => wren.on<MoveQuestion>("profileMove.ask", listener),
  /** Answers what the page asks: true moves them, false leaves them. */
  answer: (go: boolean) => wren.invoke<null>("profileMove.answer", go)
};
