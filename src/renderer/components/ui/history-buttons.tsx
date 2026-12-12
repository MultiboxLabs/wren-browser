// Back and Forward in one glass button group (button-group.tsx).
// Leave out a direction's action at that end of the history.

import { ChevronLeft, ChevronRight } from "lucide-react";
import { strings } from "@/strings";
import { Button } from "./button";
import { ButtonGroup, ButtonGroupSeparator } from "./button-group";
import { Glyph } from "./glyph";

export function HistoryButtons({ onBack, onForward }: { onBack?: () => void; onForward?: () => void }) {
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
