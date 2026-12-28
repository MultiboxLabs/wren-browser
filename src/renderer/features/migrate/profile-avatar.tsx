// A source's profile's picture, as its browser shows it; or, with none to be
// had, its initial on a disc, filled as the page that shows it gives
// (`className`), as wren://migrate and onboarding fill it.

import { useState } from "react";
import { iconUrl } from "@/ipc";
import { cn } from "@/utils/cn";

export function ProfileAvatar({ name, picture, className }: { name: string; picture?: string; className: string }) {
  // The picture that failed, not that one did: the next profile's may be there.
  const [failed, setFailed] = useState<string | null>(null);
  if (picture && picture !== failed)
    return (
      <img
        src={iconUrl(picture)}
        alt=""
        draggable={false}
        onError={() => setFailed(picture)}
        className="size-6.5 shrink-0 rounded-full object-cover"
      />
    );
  return (
    <span
      className={cn("grid size-6.5 shrink-0 place-items-center rounded-full text-subtitle font-semibold", className)}
    >
      {name[0]}
    </span>
  );
}
