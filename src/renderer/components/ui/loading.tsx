import { LoaderCircle } from "lucide-react";
import { useEffect, useState } from "react";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { Glyph } from "./glyph";

/**
 * While a list is read: a spinner, once the wait is long enough to be one. A
 * quicker reading shows the list with nothing before it.
 */
export function Loading() {
  const [shown, setShown] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setShown(true), 300);
    return () => clearTimeout(timer);
  }, []);
  return (
    <div role="status" aria-label={strings.common.states.loading} className="grid justify-center pt-10">
      <Glyph
        icon={LoaderCircle}
        size={18}
        aria-hidden
        className={cn("animate-spin glyph-3 transition-opacity duration-fade", !shown && "opacity-0")}
      />
    </div>
  );
}
