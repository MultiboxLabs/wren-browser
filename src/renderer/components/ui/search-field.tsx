// A field that searches what is beside it: a magnifying glass, the text, and
// a button that clears it while there is any. Escape clears it first, and
// only then does what it does around the field, such as closing the popover
// it is in. `SearchInput` is the text alone, for a search with a frame of its
// own.

import { Search, X } from "lucide-react";
import type { ComponentProps } from "react";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { Glyph } from "./glyph";

type SearchInputProps = Omit<ComponentProps<"input">, "type" | "value" | "onChange" | "aria-label"> & {
  value: string;
  onChange: (value: string) => void;
  /** Its name, and its placeholder unless it has another. */
  label: string;
};

export function SearchInput({
  value,
  onChange,
  onKeyDown,
  label,
  placeholder = label,
  className,
  ...props
}: SearchInputProps) {
  return (
    <input
      type="search"
      spellCheck={false}
      {...props}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      onKeyDown={(event) => {
        onKeyDown?.(event);
        if (event.key !== "Escape" || !value) return;
        event.preventDefault();
        event.stopPropagation();
        onChange("");
      }}
      placeholder={placeholder}
      aria-label={label}
      // Without Chromium's own look for a search: its padding, which sets the
      // text off the middle, and its clear button.
      className={cn(
        "min-w-0 flex-1 appearance-none self-stretch bg-transparent p-0 text-fg outline-none select-text placeholder:text-fg-3",
        "[&::-webkit-search-cancel-button]:hidden [&::-webkit-search-decoration]:hidden",
        className
      )}
    />
  );
}

/** `className` is its box's, and `iconSize` its glass's. */
export function SearchField({
  className,
  iconSize = 13,
  ...input
}: Omit<SearchInputProps, "className"> & { className?: string; iconSize?: number }) {
  return (
    <label
      className={cn(
        "search-field no-drag flex h-9 min-w-0 items-center gap-2 rounded-field bg-fill px-3 text-fg-2",
        className
      )}
    >
      <Glyph icon={Search} size={iconSize} className="shrink-0" aria-hidden />
      <SearchInput {...input} />
      {input.value && (
        <button
          type="button"
          tabIndex={-1}
          aria-label={strings.common.buttons.clearSearch}
          // The keyboard stays in the field.
          onMouseDown={(event) => event.preventDefault()}
          onClick={() => input.onChange("")}
          className="search-field-clear grid size-4 shrink-0 place-items-center rounded-full bg-fg-3 text-(--surface)"
        >
          <Glyph icon={X} size={10} weight="bold" />
        </button>
      )}
    </label>
  );
}

/**
 * Whether a key is Escape in a search with text in it, which it clears
 * (`SearchInput`). Radix hears Escape before the field does, so what closes on
 * it asks this first.
 */
export function clearsSearch({ key, target }: Pick<KeyboardEvent, "key" | "target">) {
  const field = target as Partial<HTMLInputElement> | null;
  return key === "Escape" && field?.type === "search" && !!field.value;
}
