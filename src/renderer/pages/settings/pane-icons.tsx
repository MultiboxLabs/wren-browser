// The Settings window's panes' icons, as tile icons
// (components/icons/tile-icon.tsx): each a glyph of its own in white on a
// square of colour, drawn here in its 100 units. Privacy & Security and
// Autofill & Passwords take onboarding's shield and key
// (components/icons/option-icons.tsx), and Extensions the puzzle piece its page
// has in tabs (components/icons/page-icon.tsx).

import { PAGE_GLYPHS } from "@/components/icons/page-icon";
import { CUT, TileIcon } from "@/components/icons/tile-icon";

type Props = { size?: number };

/** Debug shows a command prompt. */
export function DebugIcon({ size = 20 }: Props) {
  return (
    <TileIcon tone={["#ffb453", "#ed6b18"]} size={size}>
      {() => (
        <path
          d="m26 32 18 18-18 18m25 0h23"
          fill="none"
          stroke="#fff"
          strokeWidth="9"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      )}
    </TileIcon>
  );
}

/** General: a gear of eight broad teeth with a hole through its middle, as the system's gear symbol. */
export function GeneralIcon({ size = 20 }: Props) {
  return (
    <TileIcon tone="grey" size={size}>
      {(id) => (
        <>
          <mask id={`${id}-hole`}>
            <rect width="100" height="100" fill="#fff" />
            <circle cx="50" cy="50" r="8.5" fill="#000" />
          </mask>
          {/* Its corners rounded by a stroke of its own white. */}
          <path
            mask={`url(#${id}-hole)`}
            fill="#fff"
            stroke="#fff"
            strokeWidth="3.5"
            strokeLinejoin="round"
            d="M45.5 29.5 L46.2 24.3 L53.8 24.3 L54.5 29.5 L61.3 32.3 L65.5 29.1 L70.9 34.5 L67.7 38.7 L70.5 45.5 L75.7 46.2 L75.7 53.8 L70.5 54.5 L67.7 61.3 L70.9 65.5 L65.5 70.9 L61.3 67.7 L54.5 70.5 L53.8 75.7 L46.2 75.7 L45.5 70.5 L38.7 67.7 L34.5 70.9 L29.1 65.5 L32.3 61.3 L29.5 54.5 L24.3 53.8 L24.3 46.2 L29.5 45.5 L32.3 38.7 L29.1 34.5 L34.5 29.1 L38.7 32.3Z"
          />
        </>
      )}
    </TileIcon>
  );
}

/** Appearance: a circle, light on one half and dark on the other. */
export function AppearanceIcon({ size = 20 }: Props) {
  return (
    <TileIcon tone="graphite" size={size}>
      {(id) => (
        <>
          <mask id={`${id}-dark`}>
            <rect width="100" height="100" fill="#fff" />
            <path d="M50 29.5a20.5 20.5 0 0 1 0 41Z" fill="#000" />
          </mask>
          <circle mask={`url(#${id}-dark)`} cx="50" cy="50" r="27" fill="#fff" />
        </>
      )}
    </TileIcon>
  );
}

/** Tabs shows two overlapping pages, with the front one's title bar cut out. */
export function TabsIcon({ size = 20 }: Props) {
  return (
    <TileIcon tone="purple" size={size}>
      {() => (
        <g fill="#fff">
          <path d="M29 63a8 8 0 0 1-8-8V31a8 8 0 0 1 8-8h26a8 8 0 0 1 8 8v1H43a14 14 0 0 0-14 14Z" opacity="0.8" />
          <path
            fillRule="evenodd"
            d="M43 38h28a8 8 0 0 1 8 8v23a8 8 0 0 1-8 8H43a8 8 0 0 1-8-8V46a8 8 0 0 1 8-8Zm1 7a3 3 0 0 0 0 6h26a3 3 0 0 0 0-6Z"
          />
        </g>
      )}
    </TileIcon>
  );
}

/** Shortcuts shows the Command key's symbol, a square with a loop at each corner. */
export function ShortcutsIcon({ size = 20 }: Props) {
  return (
    <TileIcon tone="sky" size={size}>
      {() => (
        <path
          d="M43 43v-7a7 7 0 1 0-7 7h28a7 7 0 1 0-7-7v28a7 7 0 1 0 7-7H36a7 7 0 1 0 7 7Z"
          fill="none"
          stroke="#fff"
          strokeWidth="6"
          strokeLinejoin="round"
        />
      )}
    </TileIcon>
  );
}

/**
 * Extensions shows its page's puzzle piece, drawn smaller to leave the tile's
 * margin. It sits up and to the right, so its knobs do not push its body off
 * centre.
 */
export function ExtensionsIcon({ size = 20 }: Props) {
  return (
    <TileIcon tone="teal" size={size}>
      {(id) => (
        <g fill="#fff" transform="translate(54.5 45.5) scale(0.66) translate(-50 -50)">
          {PAGE_GLYPHS.extensions(id)}
        </g>
      )}
    </TileIcon>
  );
}

/** About shows the information symbol cut out of a disc. */
export function AboutIcon({ size = 20 }: Props) {
  return (
    <TileIcon tone="slate" size={size}>
      {(id) => (
        <>
          <mask id={`${id}-info`}>
            <rect width="100" height="100" fill="#fff" />
            <circle cx="50" cy="36" r="4.5" fill="#000" />
            <path d="M50 48v17" strokeWidth="8" {...CUT} />
          </mask>
          <circle mask={`url(#${id}-info)`} cx="50" cy="50" r="29" fill="#fff" />
        </>
      )}
    </TileIcon>
  );
}
