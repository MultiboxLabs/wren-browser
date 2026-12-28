// Back and Forward: on macOS in one glass button group
// (components/ui/button/button-group.tsx); elsewhere as Windows 11's title
// bars have them, two plain buttons with an arrow each, which never scale, as
// wide as the window lays them out (--history-button-width). Leave out a
// direction's action at that end of the history.

import { ArrowLeft, ArrowRight, ChevronLeft, ChevronRight } from "lucide-react";
import { strings } from "@/strings";
import { isMac } from "@/utils/platform";
import { Button } from "@/components/ui/button/button";
import { ButtonGroup, ButtonGroupSeparator } from "@/components/ui/button/button-group";
import { Glyph } from "@/components/ui/glyph";

export function HistoryButtons({ onBack, onForward }: { onBack?: () => void; onForward?: () => void }) {
  if (!isMac()) {
    return (
      <div className="no-drag flex items-center">
        {[
          { icon: ArrowLeft, label: strings.address.navigation.back, onClick: onBack },
          { icon: ArrowRight, label: strings.address.navigation.forward, onClick: onForward }
        ].map(({ icon, label, onClick }) => (
          <Button
            key={label}
            shape="none"
            scale={1}
            icon={<Glyph icon={icon} size={16} />}
            iconTone="full"
            label={label}
            tooltip={false}
            disabled={!onClick}
            onClick={onClick}
            className="grid h-8 w-[var(--history-button-width,32px)] place-items-center rounded-[var(--fluent-radius,4px)]"
          />
        ))}
      </div>
    );
  }
  return (
    <ButtonGroup variant="glass">
      <Button
        icon={<Glyph icon={ChevronLeft} size={24} weight="light" />}
        iconTone="full"
        label={strings.address.navigation.back}
        tooltip={false}
        disabled={!onBack}
        onClick={onBack}
      />
      <ButtonGroupSeparator />
      <Button
        icon={<Glyph icon={ChevronRight} size={24} weight="light" />}
        iconTone="full"
        label={strings.address.navigation.forward}
        tooltip={false}
        disabled={!onForward}
        onClick={onForward}
      />
    </ButtonGroup>
  );
}
