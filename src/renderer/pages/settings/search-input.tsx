// The text field of a search of the Settings window's: the one atop its
// sidebar (sidebar.tsx), and a pane's in its title bar
// (panes/shortcuts/shortcut-search.tsx). Escape empties it, and does no more
// while it has anything to empty.

import { cn } from "@/utils/cn";

export function SearchInput({
  value,
  onChange,
  onSubmit,
  label,
  placeholder = label,
  autoFocus,
  ownClear = false
}: {
  value: string;
  onChange: (value: string) => void;
  /** Return. */
  onSubmit?: () => void;
  label: string;
  placeholder?: string;
  /** Takes the keyboard as it shows. */
  autoFocus?: boolean;
  /** What it is in has a clear button for it, so Chromium's own is not drawn. */
  ownClear?: boolean;
}) {
  return (
    <input
      type="search"
      autoFocus={autoFocus}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      onKeyDown={(event) => {
        if (event.key === "Escape" && value) {
          event.preventDefault();
          onChange("");
        }
        if (event.key === "Enter") onSubmit?.();
      }}
      placeholder={placeholder}
      aria-label={label}
      spellCheck={false}
      // Without the search field's own look, whose padding sets its text off
      // the middle of the capsule.
      className={cn(
        "min-w-0 flex-1 appearance-none self-stretch bg-transparent p-0 text-(--settings-label) outline-none placeholder:text-(--settings-label-2) [&::-webkit-search-decoration]:hidden",
        ownClear && "[&::-webkit-search-cancel-button]:hidden"
      )}
    />
  );
}
