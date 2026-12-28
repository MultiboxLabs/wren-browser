// The browsers the user may bring their things over from, as pills: each
// app's icon and name, the chosen one ringed in the accent.

import { RadioGroup, RadioOption } from "@/components/ui/radio-group";
import type { MigrateSource } from "@/ipc";
import { cn } from "@/utils/cn";
import { SourceIcon } from "@/features/migrate/source-icon";
import { strings } from "@/strings";

export function Sources({
  sources,
  chosen,
  onChoose
}: {
  sources: MigrateSource[];
  chosen?: string;
  onChoose: (id: string) => void;
}) {
  return (
    <RadioGroup
      label={strings.import.page.browsers}
      value={chosen}
      onChange={onChoose}
      className="flex flex-wrap justify-center gap-2.5"
    >
      {sources.map((source) => (
        <RadioOption
          key={source.id}
          value={source.id}
          scale={0.97}
          look={(on) =>
            cn(
              "flex h-10 items-center gap-2 rounded-full pr-4 pl-2 text-page-detail",
              on
                ? "bg-(--page) text-(--fg) shadow-[0_0_0_2px_var(--space),0_2px_10px_rgb(79_85_214/0.18)]"
                : "bg-(--pill) text-(--fg-quiet) hover:text-(--fg)"
            )
          }
        >
          {() => (
            <>
              <SourceIcon source={source} size={26} />
              {source.name}
            </>
          )}
        </RadioOption>
      ))}
    </RadioGroup>
  );
}
