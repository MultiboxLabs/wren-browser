// A group of what comes over (features/migrate/things.tsx) on a step's right
// half, coming in as the rest of the step does.

import { motion } from "motion/react";
import type { ComponentProps } from "react";
import { Group } from "@/features/migrate/things";
import { rise } from "./rise";

export function RisingGroup(props: ComponentProps<typeof Group>) {
  return (
    <motion.div {...rise(3)}>
      <Group {...props} />
    </motion.div>
  );
}
