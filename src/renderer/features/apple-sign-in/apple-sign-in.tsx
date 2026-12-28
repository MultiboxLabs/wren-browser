// The request belongs to a tab, but macOS shows the sheet over the whole
// window. The aurora can start before the sheet appears and fade after it goes.
import { animate, AnimatePresence, motion, useMotionValue, usePresence } from "motion/react";
import { useEffect, useLayoutEffect, useMemo, useRef } from "react";
import { useSigningInWithApple } from "@/stores/browser";
import { playAurora } from "./aurora";

const ENTER = { duration: 0.96, ease: [0.3, 0.12, 0.32, 1] } as const;
const EXIT = { duration: 0.86, ease: [0.32, 0.2, 0.48, 1] } as const;

export function AppleSignIn() {
  const signingIn = useSigningInWithApple();
  return <AnimatePresence>{signingIn && <Aurora />}</AnimatePresence>;
}

function Aurora() {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [present, done] = usePresence();
  const reduced = useMemo(() => matchMedia("(prefers-reduced-motion: reduce)"), []);
  const intensity = useMotionValue(0);

  useEffect(() => {
    const surface = canvas.current!;
    let stop = playAurora(surface, reduced, () => intensity.get());
    const fallback = () => {
      stop?.();
      stop = undefined;
      surface.style.background = "radial-gradient(ellipse at 60% 0%, #94e6b38c, #206e7959 35%, transparent 72%)";
    };
    if (stop) surface.addEventListener("webglcontextlost", fallback);
    else fallback();
    return () => {
      surface.removeEventListener("webglcontextlost", fallback);
      stop?.();
      surface.style.removeProperty("background");
    };
  }, [intensity, reduced]);

  // One value drives both the canvas opacity and the light in the shader.
  // Retrying during the exit reverses the fade without restarting the sky.
  useLayoutEffect(() => {
    const fade = present ? ENTER : EXIT;
    const transition = animate(intensity, present ? 1 : 0, {
      duration: reduced.matches ? 0.2 : fade.duration,
      ease: fade.ease,
      onComplete: () => {
        if (!present) done();
      }
    });
    return () => transition.stop();
  }, [present, intensity, done, reduced]);

  return (
    <motion.canvas
      ref={canvas}
      aria-hidden
      className="pointer-events-none fixed inset-x-0 top-0 z-50 h-[min(34%,380px)] w-full rounded-t-(--window-corner)"
      style={{ opacity: intensity }}
    />
  );
}
