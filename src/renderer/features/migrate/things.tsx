// The lists wren://migrate and onboarding show of what comes over: groups of
// rows, as the system's settings group theirs, one rounded fill with rows
// divided by a hairline that starts where their text does. Choosing, each
// thing has a switch, and says how much of it there is; once it flies, each
// says how far it has come, then what landed. A page may give what flies and
// what landed a colour of its own, as `--flying` and `--landed`.

import type { ReactNode } from "react";
import { Button } from "@/components/ui/button/button";
import { Switch } from "@/components/ui/switch/switch";
import type { Thing, ThingProgress } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { shareOf, type ThingSummary } from "./summary";
import { ThingIcon } from "./thing-icons";
import { detail, landedText, NAMES } from "./thing-text";

export function Group({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <section className="flex w-full flex-col gap-1.5">
      {title && <h2 className="px-3.5 text-subtitle text-fg-3">{title}</h2>}
      <div className="flex flex-col rounded-surface bg-fill py-1">{children}</div>
    </section>
  );
}

/** A row: its icon, its name, then what it says and does at its end. */
export function GroupRow({ icon, name, children }: { icon: ReactNode; name: ReactNode; children?: ReactNode }) {
  return (
    <div className="relative flex h-12.5 items-center gap-3 px-3.5 text-page-detail [&+&]:before:absolute [&+&]:before:top-0 [&+&]:before:right-0 [&+&]:before:left-[52px] [&+&]:before:border-t-[0.5px] [&+&]:before:border-separator">
      {icon}
      <span className="min-w-0 flex-1 truncate font-medium">{name}</span>
      {children}
    </div>
  );
}

/** The rows of a `Group` that choose what comes over. */
export function ChooseThingRows({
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
  return summaries.map((summary) => (
    <GroupRow key={summary.thing} icon={<ThingIcon thing={summary.thing} size={26} />} name={NAMES[summary.thing]}>
      {summary.thing === "extensions" ? (
        <Button
          variant="bare"
          shape="inline"
          className="text-subtitle tabular-nums hover:underline"
          onClick={extensions.choose}
        >
          {strings.import.things.chooseExtensions({ chosen: extensions.chosen, total: extensions.of })}
        </Button>
      ) : (
        <span className="text-subtitle text-fg-3 tabular-nums">{detail(summary)}</span>
      )}
      <Switch
        label={NAMES[summary.thing]}
        checked={isOn(summary.thing)}
        onCheckedChange={(on) => setOn(summary.thing, on)}
      />
    </GroupRow>
  ));
}

/** The rows of a `Group` that show how far each thing has come. */
export function FlyingThingRows({ things }: { things: ThingProgress[] }) {
  return things.map((each) => (
    <GroupRow key={each.thing} icon={<ThingIcon thing={each.thing} size={26} />} name={NAMES[each.thing]}>
      <Progress progress={each} />
    </GroupRow>
  ));
}

function Progress({ progress: { state, done, total, note, thing } }: { progress: ThingProgress }) {
  if (state === "waiting") return <span className="text-subtitle text-fg-3">{strings.import.things.waiting}</span>;
  if (state === "flying") {
    return (
      <span className="h-1 w-30 overflow-hidden rounded-full bg-fill">
        <span
          className="block h-full rounded-full bg-(--flying,var(--fg-2)) transition-[width] duration-slow"
          style={{ width: `${shareOf({ state, done, total }) * 100}%` }}
        />
      </span>
    );
  }
  const failed = state === "failed";
  return (
    <span className="flex min-w-0 flex-col items-end text-subtitle leading-tight">
      <span className={cn("tabular-nums", failed ? "text-danger" : "text-(--landed,var(--fg-2))")}>
        {failed ? strings.import.things.didntLand : landedText(thing, done)}
      </span>
      {note && <span className="truncate text-fg-3">{note}</span>}
    </span>
  );
}
