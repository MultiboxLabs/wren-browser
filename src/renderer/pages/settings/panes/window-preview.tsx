// The address sits below the window buttons or in the page's own toolbar. The
// gap around the page follows Window Margins. The window is the platform's
// own: on macOS, cropped at the preview's right and bottom, its buttons at
// its top left; on Windows, cropped at the bottom alone, its buttons at the
// end of a title bar that the sidebar and the page sit under, the page
// clipped to the window so it never spills past its frame. With that bar
// hidden (Auto-Hide Window Top Bar), the page reaches up to where it was, and
// the sidebar's field stays below the sidebar's own row. So it does where the
// page's own bar has the buttons (features/window/window-buttons.ts).

import { useId } from "react";
import type { AddressBar } from "@/ipc";
import { type ButtonsMode, placesOf } from "@/features/window/window-buttons";
import { strings } from "@/strings";
import { isMac } from "@/utils/platform";

export function WindowPreview({
  address,
  margins,
  buttons = "fixed"
}: {
  address: AddressBar;
  margins: boolean;
  /** Where the window's buttons go, where Wren draws them. */
  buttons?: ButtonsMode;
}) {
  const Window = isMac() ? MacWindow : WindowsWindow;
  return (
    <svg aria-hidden viewBox="0 0 188 104" className="w-full overflow-hidden rounded-[inherit] bg-[#2433bc]">
      <g className="blur-[8px]" fill="none">
        <path d="M-20 34C52 86 99 -24 210 14" stroke="#643fe1" strokeWidth="64" />
        <path d="M-20 36C55 86 87 -24 210 14" stroke="#c4a6ff" strokeWidth="22" />
        <path d="M-20 69C66 85 111 -15 210 39" stroke="#171284" strokeWidth="36" />
        <path d="M-20 110C97 115 95 13 210 54" stroke="#155dfa" strokeWidth="43" />
        <path d="M-20 110C81 60 61 163 210 64" stroke="#121d94" strokeWidth="42" />
        <path d="M-20 100Q20 70 72 122M105 134Q169 99 215 24" stroke="#7eacff" strokeWidth="32" />
      </g>
      <g fill="white">
        <Window sidebar={address === "sidebar"} margins={margins} buttons={buttons} />
      </g>
    </svg>
  );
}

type WindowProps = { sidebar: boolean; margins: boolean; buttons: ButtonsMode };

function MacWindow({ sidebar, margins }: WindowProps) {
  const pageTop = margins ? 24 : 18;
  return (
    <>
      <rect
        x="18"
        y="18"
        width="188"
        height="104"
        rx="13"
        fill="#0d1135"
        fillOpacity=".72"
        stroke="white"
        strokeOpacity=".18"
      />
      <g opacity=".46">
        <circle cx="32" cy="32" r="3" />
        <circle cx="42" cy="32" r="3" />
        <circle cx="52" cy="32" r="3" />
      </g>
      <g transform={`translate(106 ${pageTop})`}>
        <rect width="104" height="104" rx={margins ? 7 : 0} opacity=".1" />
        {!sidebar && <path d={margins ? "M0 7Q0 0 7 0H90V24H0Z" : "M0 0H90V24H0Z"} opacity=".14" />}
      </g>
      {sidebar && <rect x="24" y="46" width="76" height="24" rx="7" opacity=".16" />}
      <Address x={sidebar ? 62 : 147} y={sidebar ? 61 : pageTop + 15} size={10} />
    </>
  );
}

// Windows' window, in the preview's units and on macOS's scale: the same
// address field, bar and text, and one gap (GAP) between the sidebar's field,
// the page and the window's edges, the field's top level with the page's.
// Its frame fits the preview's width, as its buttons are at its top right,
// and is cropped at the bottom alone.
const FRAME = { x: 14, y: 14, width: 160, height: 104, radius: 9 };
const RIGHT = FRAME.x + FRAME.width;
const TITLE_BAR = FRAME.y + 28;
const SIDEBAR_END = FRAME.x + 82;
const GAP = 6;
// The address: a field in the sidebar, or a bar across the page's top.
const FIELD = { x: FRAME.x + GAP, y: TITLE_BAR + GAP, width: SIDEBAR_END - FRAME.x - 2 * GAP, height: 24, radius: 7 };
const BAR = 24;
// Minimise, maximise and close, 6 units each and 12 apart, as far in from
// the frame's top and end as macOS's buttons are from its top and start,
// and as faint.
const BUTTONS_INSET = 11;
const BUTTONS_Y = FRAME.y + BUTTONS_INSET + 3;
const CLOSE_X = RIGHT - BUTTONS_INSET - 3;
// What they take of the end of the page's bar when they are in it, where the
// address is smaller and the page wider, to fit it beside them.
const BUTTONS_ROOM = RIGHT - CLOSE_X + 27;
const PAGE_WITH_BUTTONS_X = SIDEBAR_END - 18;

function WindowsWindow({ sidebar, margins, buttons }: WindowProps) {
  const id = useId().replace(/[^\w-]/g, "");
  const { topBar, windows } = placesOf(buttons);
  const inPage = windows === "page";
  const top = topBar === "fixed" ? TITLE_BAR : FRAME.y;
  const pageX = inPage ? PAGE_WITH_BUTTONS_X : SIDEBAR_END;
  const page = margins
    ? { x: SIDEBAR_END, y: top + GAP, width: RIGHT - GAP - SIDEBAR_END, radius: FIELD.radius }
    : { x: pageX, y: top, width: RIGHT - pageX, radius: 0 };
  return (
    <>
      <defs>
        <clipPath id={`${id}-window`}>
          <rect x={FRAME.x} y={FRAME.y} width={FRAME.width} height={FRAME.height} rx={FRAME.radius} />
        </clipPath>
        <clipPath id={`${id}-page`}>
          <rect x={page.x} y={page.y} width={page.width} height={FRAME.height} rx={page.radius} />
        </clipPath>
      </defs>
      <rect
        x={FRAME.x}
        y={FRAME.y}
        width={FRAME.width}
        height={FRAME.height}
        rx={FRAME.radius}
        fill="#0d1135"
        fillOpacity=".72"
        stroke="white"
        strokeOpacity=".18"
      />
      {topBar !== "autoHide" && (
        <g fill="none" stroke="white" strokeOpacity=".46" strokeWidth="1.2" strokeLinecap="round">
          <path d={`M${CLOSE_X - 27} ${BUTTONS_Y}h6`} />
          <rect x={CLOSE_X - 15} y={BUTTONS_Y - 3} width="6" height="6" rx="1.2" />
          <path d={`M${CLOSE_X - 3} ${BUTTONS_Y - 3}l6 6m0 -6l-6 6`} />
        </g>
      )}
      <g clipPath={`url(#${id}-window)`}>
        <g clipPath={`url(#${id}-page)`}>
          <rect x={page.x} y={page.y} width={page.width} height={FRAME.height} opacity=".1" />
          {!sidebar && <rect x={page.x} y={page.y} width={page.width} height={BAR} opacity=".14" />}
        </g>
      </g>
      {sidebar && (
        <rect x={FIELD.x} y={FIELD.y} width={FIELD.width} height={FIELD.height} rx={FIELD.radius} opacity=".16" />
      )}
      <Address
        x={sidebar ? FIELD.x + FIELD.width / 2 : page.x + (page.width - (inPage ? BUTTONS_ROOM : 0)) / 2}
        y={(sidebar ? FIELD.y : page.y) + 15}
        size={inPage ? 7 : 10}
      />
    </>
  );
}

function Address({ x, y, size }: { x: number; y: number; size: number }) {
  return (
    <text x={x} y={y} textAnchor="middle" fontSize={size} fontWeight="450" letterSpacing="-.2" fill="#ced8fa">
      {strings.settings.addressBar.example}
    </text>
  );
}
