// Where a source's profiles land: each in a Wren profile, the tab's, another
// of the user's, or a new one of its name. A source with several lists them,
// each to come over or not (`Profiles`); one with a single profile asks only
// where its things go (`Destination`), as it is no choice of the user's.

import { ChevronsUpDown } from "lucide-react";
import { Button } from "@/components/ui/button/button";
import { Menu } from "@/components/ui/menu/menu";
import { Switch } from "@/components/ui/switch/switch";
import { ProfileAvatar } from "@/features/migrate/profile-avatar";
import { Glyph } from "@/components/ui/glyph";
import type { Landing, MigrateContext, SourceProfile } from "@/ipc";
import { Group, GroupRow } from "@/features/migrate/things";
import type { ProfileChoice } from "@/features/migrate/use-migrate";
import { strings } from "@/strings";

type Props = {
  profiles: SourceProfile[];
  choices: Record<string, ProfileChoice>;
  context: MigrateContext;
  onChange: (id: string, choice: Partial<ProfileChoice>) => void;
};

export function Profiles({ profiles, choices, context, onChange }: Props) {
  return (
    <Group title={strings.import.landing.profiles}>
      {profiles.map((profile) => {
        const choice = choices[profile.id];
        if (!choice) return null;
        return (
          <GroupRow
            key={profile.id}
            icon={<ProfileAvatar name={profile.name} picture={profile.picture} className="bg-(--space) text-white" />}
            name={profile.name}
          >
            <LandingMenu
              profile={profile}
              landing={choice.landing}
              context={context}
              disabled={!choice.on}
              onChange={(landing) => onChange(profile.id, { landing })}
            />
            <Switch label={profile.name} checked={choice.on} onCheckedChange={(on) => onChange(profile.id, { on })} />
          </GroupRow>
        );
      })}
    </Group>
  );
}

/** The one profile's things, and the Wren profile they go into. */
export function Destination({ profiles: [profile], choices, context, onChange }: Props) {
  const choice = profile && choices[profile.id];
  if (!choice) return null;
  return (
    <Group>
      <GroupRow
        icon={<ProfileAvatar name={landingName(choice.landing, context)} className="bg-(--space) text-white" />}
        name={strings.import.landing.bringInto}
      >
        <LandingMenu
          profile={profile}
          landing={choice.landing}
          context={context}
          onChange={(landing) => onChange(profile.id, { landing })}
        />
      </GroupRow>
    </Group>
  );
}

// The Wren profile a landing names.
function landingName(landing: Landing, context: MigrateContext) {
  switch (landing.kind) {
    case "this":
      return context.profile?.name ?? strings.common.app.name;
    case "existing":
      return context.profiles.find(({ id }) => id === landing.id)?.name ?? strings.import.landing.unnamed;
    case "new":
      return landing.name;
  }
}

// A landing, as the menu's items name it.
const landingId = (landing: Landing) => (landing.kind === "existing" ? `existing:${landing.id}` : landing.kind);

function LandingMenu({
  profile,
  landing,
  context,
  disabled,
  onChange
}: {
  profile: SourceProfile;
  landing: Landing;
  context: MigrateContext;
  disabled?: boolean;
  onChange: (landing: Landing) => void;
}) {
  const others = context.profiles.filter(({ id }) => id !== context.profile?.id);
  const items = [
    {
      id: "this",
      label: strings.import.landing.thisProfile({ profile: context.profile?.name ?? strings.common.app.name })
    },
    ...others.map(({ id, name }) => ({ id: `existing:${id}`, label: name })),
    { id: "new", label: strings.import.landing.newProfile({ profile: profile.name }) }
  ];
  const label =
    landing.kind === "new" ? strings.import.landing.newShort({ profile: landing.name }) : landingName(landing, context);
  return (
    <Menu
      disabled={disabled}
      trigger={
        <Button variant="plain" className="text-fg-3">
          {label}
          <Glyph icon={ChevronsUpDown} size={12} />
        </Button>
      }
      items={items}
      checked={landingId(landing)}
      onSelect={(id) =>
        onChange(
          id === "this"
            ? { kind: "this" }
            : id === "new"
              ? { kind: "new", name: profile.name }
              : { kind: "existing", id: id.slice("existing:".length) }
        )
      }
    />
  );
}
