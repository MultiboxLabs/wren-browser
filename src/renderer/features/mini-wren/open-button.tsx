import { ChevronDown } from "lucide-react";
import { Button } from "@/components/ui/button/button";
import { Keycap } from "@/components/ui/keycap";
import { Menu, type MenuItem } from "@/components/ui/menu/menu";
import { SpaceIcon } from "@/features/space/space-icon";
import { appWindow } from "@/ipc";
import { useShortcut } from "@/stores/shortcuts";
import { useSpaceList } from "@/stores/window-space";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { formatKeys } from "@/utils/shortcut";

/**
 * Open, which moves the page to a tab, with its shortcut after the space it
 * names, and beside it, joined to it, a menu of every space to move it to
 * instead, of any profile, in the user's order. A private page stays in its
 * profile, so it has no menu.
 */
export function OpenButton({ disabled, target }: { disabled: boolean; target: string }) {
  const { spaces, profile } = useSpaceList();
  const openKeys = useShortcut("open-as-tab")?.keys;
  const items: MenuItem<string>[] = spaces.map((space) => ({
    id: String(space.id),
    label: space.name,
    mark: <SpaceIcon icon={space.icon} size={14} />
  }));
  const open = (space: number | null) => void appWindow.openAsTab(space).catch(logFailure);
  const choosing = !profile?.offTheRecord && items.length > 0;
  return (
    <div className="no-drag flex shrink-0 gap-px">
      <Button
        variant="filled"
        disabled={disabled}
        onClick={() => open(null)}
        className={cn("gap-1 rounded-mini-wren-bar px-2 text-fg-2", choosing && "rounded-r-none")}
      >
        {strings.miniWren.toolbar.openIn({ target: <span className="font-semibold text-fg">{target}</span> })}
        {openKeys && <Keycap>{formatKeys(openKeys)}</Keycap>}
      </Button>
      {choosing && (
        <Menu
          disabled={disabled}
          trigger={
            <Button
              variant="filled"
              icon={ChevronDown}
              iconSize={14}
              label={strings.miniWren.toolbar.openInAnotherSpace}
              className="w-5.5 rounded-l-none rounded-r-mini-wren-bar"
            />
          }
          items={items}
          onSelect={(id) => open(Number(id))}
          align="end"
        />
      )}
    </div>
  );
}
