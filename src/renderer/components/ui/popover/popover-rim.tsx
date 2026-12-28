// The lines along an arrowed popover's outline: a dark one round it and a
// light rim inside. popover.mac.css has their colours and widths.

import { useId } from "react";
import { popoverLight, type PopoverShape } from "./popover-shape";

// The light on the rim, in lines one over another along the outline: how far
// in each reaches, in points, and how much of the light it has. Together they
// are brightest at the edge and fade inwards.
const LIGHT_LINES = [
  { reach: 2, share: 0.16 },
  { reach: 1, share: 0.3 },
  { reach: 0.5, share: 0.6 }
] as const;

/**
 * Draws the dark line strictly outside the silhouette and the light rim
 * strictly inside it, so neither softens the other. The rim is even all round,
 * and lit where the outline faces up or down, as the system's is.
 */
export function PopoverRim({ shape }: { shape: PopoverShape }) {
  const { w: width, h: height, outline } = shape;
  const id = useId().replace(/[^\w-]/g, "");
  const clipId = `popover-clip-${id}`;
  const outerMaskId = `popover-outer-${id}`;
  const lightId = `popover-light-${id}`;
  const maskPad = 4;
  return (
    <svg aria-hidden width={width} height={height} className="pointer-events-none absolute inset-0 overflow-visible">
      <defs>
        <clipPath id={clipId}>
          <path d={outline} />
        </clipPath>
        <mask
          id={outerMaskId}
          maskUnits="userSpaceOnUse"
          x={-maskPad}
          y={-maskPad}
          width={width + maskPad * 2}
          height={height + maskPad * 2}
        >
          <rect x={-maskPad} y={-maskPad} width={width + maskPad * 2} height={height + maskPad * 2} fill="white" />
          <path d={outline} fill="black" />
        </mask>
        <linearGradient id={lightId} gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="0" y2={height}>
          {popoverLight(shape).map(({ y, light }) => (
            <stop key={y} offset={y / height} stopColor="var(--popover-rim-lit)" stopOpacity={light} />
          ))}
        </linearGradient>
      </defs>
      <path
        d={outline}
        fill="none"
        stroke="var(--surface-edge)"
        style={{ strokeWidth: "var(--popover-edge-width)" }}
        mask={`url(#${outerMaskId})`}
      />
      <g fill="none" clipPath={`url(#${clipId})`}>
        <path d={outline} stroke="var(--popover-rim)" style={{ strokeWidth: "var(--popover-rim-width)" }} />
        {LIGHT_LINES.map(({ reach, share }) => (
          <path key={reach} d={outline} stroke={`url(#${lightId})`} strokeWidth={reach * 2} strokeOpacity={share} />
        ))}
      </g>
    </svg>
  );
}
