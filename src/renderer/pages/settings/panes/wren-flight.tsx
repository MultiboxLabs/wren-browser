// The icon in About (about.tsx). Only the button's own animation ends
// the flight. The bird's animations also send animationend events.

import { useState } from "react";
import { WrenTile } from "@/components/icons/tile-icon";
import { Button } from "@/components/ui/button/button";
import { strings } from "@/strings";
import "./wren-flight.css";

export function WrenFlight() {
  const [flying, setFlying] = useState(false);
  return (
    <Button
      variant="bare"
      shape="none"
      label={strings.settings.about.name}
      tooltip={false}
      scale={1}
      className="about-wren isolate rounded-(--settings-group-radius)"
      data-flying={flying || undefined}
      onClick={() => setFlying(true)}
      onAnimationEnd={(event) => {
        if (event.target === event.currentTarget) setFlying(false);
      }}
    >
      <WrenTile size={72} />
    </Button>
  );
}
