// What comes over, a row for each thing the source has. Choosing, each has a
// switch, and says how much of it there is; once it flies, each says how far
// it has come, then what landed.

import { shareOf, type ThingSummary } from "@/features/migrate/summary";
import { ThingIcon } from "@/features/migrate/thing-icons";
import { detail, landedText, NAMES } from "@/features/migrate/thing-text";
import { Switch } from "@/components/ui/switch/switch";
import type { Thing, ThingProgress } from "@/ipc";
import { cn } from "@/utils/cn";
import { strings } from "@/strings";
import { Group, Row } from "./group";

export function ChooseThings({
  summaries,
  isOn,
  setOn,
  extensions
}: {
  summaries: ThingSummary[];
  isOn: (thing: Thing) => boolean;
  setOn: (thing: Thing, on: boolean) => void;
  /** How many extensions are chosen, of how many, and a way to choose them. */
  extensions: { chosen: number; of: number; choose: () => void };
}) {
  return (
    <Group>
      {summaries.map((summary) => (
        <Row key={summary.thing} icon={<ThingIcon thing={summary.thing} size={26} />} name={NAMES[summary.thing]}>
          {summary.thing === "extensions" ? (
            <button
              className="text-subtitle text-(--fg-faint) tabular-nums hover:underline"
              onClick={extensions.choose}
            >
              {strings.import.things.chooseExtensions({ chosen: extensions.chosen, total: extensions.of })}
            </button>
          ) : (
            <span className="text-subtitle text-(--fg-faint) tabular-nums">{detail(summary)}</span>
          )}
          <Switch
            label={NAMES[summary.thing]}
            checked={isOn(summary.thing)}
            onCheckedChange={(on) => setOn(summary.thing, on)}
          />
        </Row>
      ))}
    </Group>
  );
}

export function FlyingThings({ things }: { things: ThingProgress[] }) {
  return (
    <Group>
      {things.map((each) => (
        <Row key={each.thing} icon={<ThingIcon thing={each.thing} size={26} />} name={NAMES[each.thing]}>
          <Progress progress={each} />
        </Row>
      ))}
    </Group>
  );
}

function Progress({ progress: { state, done, total, note, thing } }: { progress: ThingProgress }) {
  if (state === "waiting")
    return <span className="text-subtitle text-(--fg-faint)">{strings.import.things.waiting}</span>;
  if (state === "flying") {
    return (
      <span className="h-1 w-30 overflow-hidden rounded-full bg-(--fill)">
        <span
          className="block h-full rounded-full bg-(--space) transition-[width] duration-slow"
          style={{ width: `${shareOf({ state, done, total }) * 100}%` }}
        />
      </span>
    );
  }
  const failed = state === "failed";
  return (
    <span className="flex min-w-0 flex-col items-end text-subtitle leading-tight">
      <span className={cn("tabular-nums", failed ? "text-danger" : "text-(--landed)")}>
        {failed ? strings.import.things.didntLand : landedText(thing, done)}
      </span>
      {note && <span className="truncate text-(--fg-faint)">{note}</span>}
    </span>
  );
}
