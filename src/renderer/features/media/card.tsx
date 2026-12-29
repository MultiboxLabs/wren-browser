// What a tab plays, on a card of the sidebar's media player (player.tsx): a
// bar with the tab's icon, the controls, and its sound. Open, what plays, Stop
// and how far it has got are above the bar, so that what was under the pointer
// stays there. A press anywhere on it but on a control goes to the tab.

import { X } from "lucide-react";
import { type MouseEvent, type ReactElement, useState } from "react";
import { Favicon } from "@/components/icons/favicon";
import { SoundIcon } from "@/components/icons/icons";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import { artworkUrl, browser, media as calls, type MediaAction } from "@/ipc";
import { useWindowTab } from "@/stores/browser";
import type { HeardMedia } from "@/stores/media";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { NextTrackIcon, PauseIcon, PlayIcon, PreviousTrackIcon } from "./media-icons";
import { Notes } from "./notes";
import { CARD } from "./pile";
import { PositionLine } from "./position";

// A button's corners, beside the card's. A bar 35 points tall leaves 3.5 above
// and below a button of 28, and the corners are the card's less that. The buttons
// at its ends are further in from the sides, 6 points.
const BUTTON = "rounded-[calc(var(--radius-field)-3.5px)]";

const ACTIONS: Record<MediaAction, { icon: ReactElement; label: string }> = {
  play: { icon: <PlayIcon size={18} />, label: strings.media.actions.play },
  pause: { icon: <PauseIcon size={18} />, label: strings.media.actions.pause },
  stop: { icon: <Glyph icon={X} size={13} />, label: strings.media.actions.stop },
  previousTrack: { icon: <PreviousTrackIcon />, label: strings.media.actions.previousTrack },
  nextTrack: { icon: <NextTrackIcon />, label: strings.media.actions.nextTrack }
};

type Control = (action: MediaAction) => void;

/** A button for one of the media's actions, dimmed while the page doesn't offer it. */
function Act({ media, action, control }: { media: HeardMedia; action: MediaAction; control: Control }) {
  const { icon, label } = ACTIONS[action];
  return (
    <Button
      icon={icon}
      label={label}
      className={BUTTON}
      disabled={!media.actions.includes(action)}
      onClick={() => control(action)}
    />
  );
}

type CardProps = {
  media: HeardMedia;
  /** Asks its media for an action. */
  control: Control;
  /** The pile is fanned out, and it shows all it has. */
  open: boolean;
  /** It opens and closes at once, with no motion. */
  instant: boolean;
};

/** `front`: it is the pile's front card, the only one notes come off. */
export function MediaCard({ media, control, open, instant, front }: CardProps & { front: boolean }) {
  const tab = useWindowTab(media.tab);
  const muted = tab?.muted ?? false;
  const show = () => void calls.show(media.tab).catch(logFailure);
  return (
    // The tab's icon is the button for it that the keyboard and VoiceOver find.
    <div
      className="size-full"
      onClick={(event: MouseEvent<HTMLElement>) => {
        if (!(event.target as Element).closest("button, [role=slider]")) show();
      }}
    >
      <Details media={media} control={control} open={open} instant={instant} />
      <div
        className="absolute inset-x-0 bottom-0 flex items-center justify-between px-1.5"
        style={{ height: CARD.closed }}
      >
        <Button
          icon={
            // Open, what plays is where they would float.
            <Notes playing={front && media.playing && !muted} hidden={open}>
              <Favicon url={tab?.url ?? ""} icon={tab?.favicon} />
            </Notes>
          }
          iconTone="full"
          className={BUTTON}
          label={strings.media.player.goToTab({ title: media.title })}
          // Open, its name is above it.
          tooltip={false}
          onClick={show}
        />
        <div className="flex gap-2">
          <Act media={media} action="previousTrack" control={control} />
          <Act media={media} action={media.playing ? "pause" : "play"} control={control} />
          <Act media={media} action="nextTrack" control={control} />
        </div>
        <Button
          icon={<SoundIcon muted={muted} size={16} />}
          className={BUTTON}
          label={muted ? strings.sidebar.alerts.unmuteTab : strings.sidebar.alerts.muteTab}
          onClick={() => void browser.setMuted(media.tab, !muted).catch(logFailure)}
        />
      </div>
    </div>
  );
}

/**
 * What plays, over how far it has got, above the bar while the card is open,
 * and Stop in the corner. Its edges are in line with the icons at the bar's
 * ends, 12 points in.
 */
function Details({ media, control, open, instant }: CardProps) {
  return (
    <div
      inert={!open}
      // It settles into place just behind the card's edge, and sinks back as the
      // edge comes over it.
      className={cn(
        "absolute inset-x-1.5 pt-[9.5px]",
        !instant && "transition-[opacity,translate] ease-out-strong",
        open ? "delay-30 duration-move" : "opacity-0 duration-quick",
        !open && !instant && "translate-y-1.5"
      )}
      style={{ bottom: CARD.closed, height: CARD.open - CARD.closed }}
    >
      <div className="mx-1.5 flex h-8 w-[calc(100%-36px)] items-center gap-2">
        {media.artwork && <Artwork key={media.artwork} id={media.artwork} />}
        <span className="flex min-w-0 flex-col">
          <span className="truncate text-subtitle leading-4 font-medium text-menu-fg">{media.title}</span>
          <span className="truncate text-caption leading-3.5 text-fg-3">{media.artist || media.source}</span>
        </span>
      </div>
      <span className="absolute top-[3.5px] right-0 grid">
        <Act media={media} action="stop" control={control} />
      </span>
      <div className="pt-2">
        <PositionLine media={media} shown={open} />
      </div>
    </div>
  );
}

/** The media's artwork: square, or as wide as a video. Nothing once its image is gone. */
function Artwork({ id }: { id: string }) {
  const [failed, setFailed] = useState(false);
  if (failed) return null;
  return (
    <img
      aria-hidden
      src={artworkUrl(id)}
      draggable={false}
      onError={() => setFailed(true)}
      // A hairline, so that one as light or as dark as the card has an edge.
      className="h-8 max-w-14.25 min-w-8 shrink-0 rounded-control object-cover outline-[0.5px] -outline-offset-[0.5px] outline-separator"
    />
  );
}
