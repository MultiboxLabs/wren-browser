// The address sits below the window buttons or in the page's own toolbar.
// The gap around the page follows Window Margins.

import type { AddressBar } from "@/ipc";
import { strings } from "@/strings";

export function WindowPreview({ address, margins }: { address: AddressBar; margins: boolean }) {
  const sidebar = address === "sidebar";
  const pageTop = margins ? 24 : 18;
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
        <text
          x={sidebar ? 62 : 147}
          y={sidebar ? 61 : pageTop + 15}
          textAnchor="middle"
          fontSize="10"
          fontWeight="450"
          letterSpacing="-.2"
          fill="#ced8fa"
        >
          {strings.settings.addressBar.example}
        </text>
      </g>
    </svg>
  );
}
