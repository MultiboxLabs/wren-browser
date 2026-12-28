import { Search } from "lucide-react";
import { Glyph } from "@/components/ui/glyph";

/** The field that searches the Library's section. The first Escape clears it; the next closes the Library. */
export function LibrarySearch({
  value,
  onChange,
  placeholder
}: {
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
}) {
  return (
    // min-w-0: a text field is as wide as its own size at least, and would
    // push the Filter button past the sidebar's edge.
    <label className="no-drag flex h-9 min-w-0 flex-1 items-center gap-2 rounded-field bg-fill px-3 text-fg-2">
      <Glyph icon={Search} size={13} className="shrink-0 glyph-2" />
      <input
        value={value}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={(event) => {
          // The first Escape clears the search; the next closes the Library.
          if (event.key === "Escape" && value) {
            event.preventDefault();
            onChange("");
          }
        }}
        placeholder={placeholder}
        spellCheck={false}
        className="min-w-0 flex-1 bg-transparent text-fg outline-none placeholder:text-fg-3"
      />
    </label>
  );
}
