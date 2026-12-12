// A small Wren window for Appearance (appearance.tsx). The two drawings
// share a page, so only the address and its navigation buttons move.
// Both show the current Window Margins setting.

import { useId } from "react";
import type { AddressBar } from "@/ipc";

export function WindowPreview({ address, margins }: { address: AddressBar; margins: boolean }) {
  const id = useId();
  const sidebar = address === "sidebar";
  const inset = margins ? 4 : 0;
  return (
    <svg aria-hidden viewBox="0 0 180 96" className="w-full rounded-[inherit]">
      <defs>
        <linearGradient id={id} x2="0.8" y2="1">
          <stop stopColor="#839ef2" />
          <stop offset=".58" stopColor="#e6c2ed" />
          <stop offset="1" stopColor="#ffcf99" />
        </linearGradient>
        <clipPath id={`${id}-page`}>
          <rect x="54" y={inset} width={126 - inset} height={96 - 2 * inset} rx={inset} />
        </clipPath>
      </defs>
      <rect width="180" height="96" fill="light-dark(#d8dcf5, #454760)" />
      <circle cx="8" cy="9" r="2.3" fill="#ff6058" />
      <circle cx="15" cy="9" r="2.3" fill="#ffbd44" />
      <circle cx="22" cy="9" r="2.3" fill="#29c840" />
      <g transform={sidebar ? "translate(0 34)" : "translate(0 19)"}>
        <rect x="5" width="44" height="12" rx="4" fill="currentColor" opacity=".13" />
        {[25, 31, 19].map((width, index) => (
          <g key={width} transform={`translate(9 ${index * 14 + 4})`} fill="currentColor">
            <rect width="4" height="4" rx="1.5" opacity=".55" />
            <rect x="7" y=".5" width={width} height="3" rx="1.5" opacity=".25" />
          </g>
        ))}
      </g>
      <g clipPath={`url(#${id}-page)`}>
        <rect x="54" width="126" height="96" fill={`url(#${id})`} />
        <circle cx="142" cy="46" r="11" fill="#fff4cf" />
        <path d="M54 56Q70 46 91 58T131 60T180 42V96H54Z" fill="#a593dc" />
        <path d="M54 46C91 52 83 68 125 71S160 67 180 61V96H54Z" fill="#787acc" />
        <path d="M54 87C118 90 126 62 180 55V96H54Z" fill="#5258a8" />
        {!sidebar && <rect x="54" y={inset} width="126" height="17" fill="light-dark(#fafaff, #303046)" />}
      </g>
      <g transform={sidebar ? "translate(33 9)" : `translate(62 ${inset + 8.5})`}>
        <path
          d="m2 -2 -2 2 2 2m5 -4 2 2 -2 2"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
          strokeLinecap="round"
          strokeLinejoin="round"
          opacity=".65"
        />
      </g>
      <g transform={sidebar ? "translate(5 18)" : `translate(92 ${inset + 3})`}>
        <rect width="44" height="11" rx="5.5" fill="light-dark(#5562cf, #909bff)" />
        <circle cx="6" cy="5.5" r="2" fill="white" />
        <rect x="11" y="4" width="24" height="3" rx="1.5" fill="white" opacity=".8" />
      </g>
    </svg>
  );
}
