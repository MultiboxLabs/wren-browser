// Chromium's side panel, at the window's right: a header of ours, and the
// panel itself below it, in a <wren-view>.

import { BookOpen, Bookmark, ChevronDown, Glasses, PanelRight, X } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import { Menu } from "@/components/ui/menu/menu";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { iconUrl, sidePanel, type SidePanelState } from "@/ipc";
import { ControlsRoom } from "@/features/window/page-controls";
import { useWindowMargins } from "@/features/window/margins";
import { strings } from "@/strings";

/** The panels the menu offers, by Chromium's names for them. */
export const sidePanels = [
  { id: "ReadingList", label: strings.pageInfo.sidePanel.readingList, icon: Glasses },
  { id: "Bookmarks", label: strings.pageInfo.sidePanel.bookmarks, icon: Bookmark },
  { id: "ReadAnything", label: strings.pageInfo.sidePanel.readingMode, icon: BookOpen }
] as const;

export type SidePanelId = (typeof sidePanels)[number]["id"];

/** Chromium makes no panel narrower than 360 points. */
export const SIDE_PANEL_WIDTH = { min: 360, max: 640, initial: 360 };

export function SidePanel({
  browser,
  underButtons,
  panel: { id: panel, title, icon, width: chromiumWidth }
}: {
  /** The Browser's ID, which names its panel's element. */
  browser: number;
  /** The window's buttons are over its header's end. */
  underButtons: boolean;
  /** The open panel: one of the menu's, by Chromium's name for it, or another (an extension's, Customize Chromium). */
  panel: SidePanelState;
}) {
  // Follows the user's drag at once, and Chromium's width otherwise: the
  // one it keeps for each kind of panel.
  const [width, setWidth] = useState(chromiumWidth > 0 ? chromiumWidth : SIDE_PANEL_WIDTH.initial);
  useEffect(() => {
    if (chromiumWidth > 0) setWidth(chromiumWidth);
  }, [chromiumWidth]);
  const margins = useWindowMargins();
  const { label, icon: Icon } = sidePanels.find((each) => each.id === panel) ?? { label: title, icon: PanelRight };
  return (
    <>
      <ResizeHandle
        width={width}
        range={SIDE_PANEL_WIDTH}
        edge="left"
        grip
        className="w-2.5"
        onResize={(width) => {
          setWidth(width);
          sidePanel.setWidth(width);
        }}
      />
      {/* Without margins, its left corners square, where it meets the page's card (card.css). */}
      <section
        data-join={margins ? undefined : "left"}
        style={{ width }}
        className="card no-drag flex shrink-0 flex-col overflow-hidden"
      >
        <header className="flex h-10 shrink-0 items-center gap-1 pr-1.5 pl-1.5">
          <Menu
            items={[...sidePanels]}
            checked={panel as SidePanelId}
            onSelect={sidePanel.show}
            trigger={
              <Button icon={icon ? undefined : Icon} iconSize={15} className="font-semibold">
                {icon && <img aria-hidden src={iconUrl(icon)} width={16} height={16} />}
                {label}
                <Glyph icon={ChevronDown} size={13} className="glyph-2" />
              </Button>
            }
          />
          <div className="flex-1" />
          <Button icon={X} label={strings.pageInfo.sidePanel.close} iconSize={15} onClick={sidePanel.close} />
          {underButtons && <ControlsRoom />}
        </header>
        <div className="relative min-h-0 flex-1">
          <wren-view data-id={`sidepanel-${browser}`} className="absolute inset-0 block" />
        </div>
      </section>
    </>
  );
}
