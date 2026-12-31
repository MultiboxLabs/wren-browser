// All the app says of the node selected, by the names its fields have in the
// code (src/main/ipc/visualiser.rs), and what is wrong with it.

import { Button } from "@/components/ui/button/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import type { Problem } from "./problems";
import { type Node, browserName, tabName, windowName } from "./tree";

type Field = [name: string, value: string | number | boolean | null];

// A field for each but those that are nodes of their own.
function describe(node: Node): { title: string; fields: Field[] } {
  switch (node.kind) {
    case "window": {
      const { browsers, ...fields } = node.window;
      return { title: windowName(node.window), fields: [...Object.entries(fields), ["browsers", browsers.length]] };
    }
    case "browser": {
      const { tabs, ...fields } = node.browser;
      return { title: browserName(node.browser), fields: [...Object.entries(fields), ["tabs", tabs.length]] };
    }
    case "tab":
      return { title: tabName(node.tab), fields: Object.entries(node.tab) };
  }
}

export function Details({
  node,
  problems,
  onSelectTab
}: {
  /** None while nothing is selected, or once what was has gone. */
  node: Node | undefined;
  problems: Problem[];
  onSelectTab: (id: number) => void;
}) {
  if (!node)
    return (
      <p className="m-auto max-w-50 p-4 text-center text-pretty text-fg-3">
        Select a window, a Browser or a tab to see all there is to know of it.
      </p>
    );
  const { title, fields } = describe(node);
  return (
    <ScrollArea className="min-h-0 flex-1" viewportClassName="size-full p-4 pt-1">
      <h2 className="font-semibold wrap-break-word select-text">{title}</h2>
      {problems.map(({ text }) => (
        <p key={text} className="mt-2 text-danger">
          {text}
        </p>
      ))}
      <dl className="mt-3 text-subtitle">
        {fields.map(([name, value]) => (
          <div key={name} className="grid grid-cols-[8rem_minmax(0,1fr)] gap-3 border-t border-separator py-1.5">
            <dt className="truncate font-mono text-fg-3">{name}</dt>
            <dd className="font-mono wrap-anywhere select-text">
              <Value name={name} value={value} onSelectTab={onSelectTab} />
            </dd>
          </div>
        ))}
      </dl>
    </ScrollArea>
  );
}

function Value({ name, value, onSelectTab }: { name: string; value: Field[1]; onSelectTab: (id: number) => void }) {
  if (value === null || value === "") return <span className="text-fg-4">–</span>;
  if (value === false) return <span className="text-fg-3">false</span>;
  if (name === "lastActive") return value ? new Date(Number(value)).toLocaleString() : "never";
  // Another tab, by its ID.
  if (name === "behind" || name === "openedBy")
    return (
      <Button shape="inline" variant="bare" className="underline" onClick={() => onSelectTab(Number(value))}>
        {String(value)}
      </Button>
    );
  return String(value);
}
