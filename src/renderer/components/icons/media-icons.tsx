// The media player's icons: solid shapes with soft corners, as the system draws
// a player's controls. Lucide's are outlines, whose joins show as blobs once
// they are filled.

import type { ReactNode } from "react";

type IconProps = { size?: number };

function Solid({ size = 16, children }: IconProps & { children: ReactNode }) {
  return (
    <svg
      aria-hidden
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="currentColor"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinejoin="round"
    >
      {children}
    </svg>
  );
}

export const PlayIcon = (props: IconProps) => (
  <Solid {...props}>
    <path d="M4.4 3.1 12.6 8l-8.2 4.9Z" />
  </Solid>
);

export const PauseIcon = (props: IconProps) => (
  <Solid {...props}>
    <path d="M4.4 3.3h1.4v9.4H4.4ZM10.2 3.3h1.4v9.4h-1.4Z" />
  </Solid>
);

const NEXT = <path d="M3 4.1 9.4 8 3 11.9ZM12.7 3.7h.3v8.6h-.3Z" />;

export const NextTrackIcon = (props: IconProps) => <Solid {...props}>{NEXT}</Solid>;
export const PreviousTrackIcon = (props: IconProps) => (
  <Solid {...props}>
    <g transform="matrix(-1 0 0 1 16 0)">{NEXT}</g>
  </Solid>
);
