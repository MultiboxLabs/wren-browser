import type {
  PermissionAnswer as PermissionAnswerArgs,
  PermissionChoice,
  PermissionNamed,
  PermissionPrompt
} from "./types.generated";

export type { PermissionPrompt };

/** "dismiss" closes the request with no answer, as Chrome's close button does. */
export type PermissionAnswer = PermissionChoice;

export const permission = {
  /** Null while no request is open. */
  state: () => wren.invoke<PermissionPrompt | null>("permission.state"),
  onState: (listener: (prompt: PermissionPrompt | null) => void) =>
    wren.on<PermissionPrompt | null>("permission.state", listener),
  /** Answers the request, which closes; "permission.state" follows. An Allow too soon after it opened fails, and it stays. */
  answer: (id: number, answer: PermissionAnswer) =>
    wren.invoke<null>("permission.answer", { id, answer } satisfies PermissionAnswerArgs),
  /** A quiet request's full prompt, which comes as a new request. */
  showFull: (id: number) => wren.invoke<null>("permission.showFull", { id } satisfies PermissionNamed)
};
