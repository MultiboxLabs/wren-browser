// WinUI 3 window caption buttons (Minimise, Maximise/Restore, Close) for
// platforms without native movable window buttons (Windows). Mirrors Wren
// Runtime's caption overlay technique: reports the Maximise button's bounds
// to the host so a transparent layered HTMAXBUTTON HWND sits over it and
// triggers Windows 11 Snap Layouts natively on hover.

import { type MouseEvent, useLayoutEffect, useRef } from "react";
import { appWindow, hasApp } from "@/ipc";
import { useMaximized, useMaximizeHovered } from "@/stores/window";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { hasNativeWindowButtons } from "@/utils/platform";

/** Opens the native Win32 window system menu on right-clicking a drag title bar. */
export function onTitleBarContextMenu(event: MouseEvent) {
  if (hasNativeWindowButtons() || !hasApp) return;
  if ((event.target as Element).closest(".no-drag, button, input, a, [role='button']")) return;
  event.preventDefault();
  void appWindow.showSystemMenu(event.clientX, event.clientY).catch(logFailure);
}

export function WindowControls({ maximizable = true, className }: { maximizable?: boolean; className?: string }) {
  const native = hasNativeWindowButtons();
  const maximized = useMaximized();
  const maximizeHovered = useMaximizeHovered();
  const maximizeRef = useRef<HTMLButtonElement>(null);

  useLayoutEffect(() => {
    if (native || !maximizable || !hasApp) return;
    let scale: MediaQueryList | undefined;
    const report = () => {
      const rect = maximizeRef.current?.getBoundingClientRect();
      if (!rect || rect.width <= 0 || rect.height <= 0) {
        void appWindow.setMaximizeButton(null).catch(logFailure);
        return;
      }
      void appWindow
        .setMaximizeButton({ x: rect.x, y: rect.y, width: rect.width, height: rect.height })
        .catch(logFailure);
    };
    const watchScale = () => {
      scale?.removeEventListener("change", rescaled);
      scale = matchMedia(`(resolution: ${devicePixelRatio}dppx)`);
      scale.addEventListener("change", rescaled);
    };
    const rescaled = () => {
      watchScale();
      report();
    };
    const observer = new ResizeObserver(report);
    if (maximizeRef.current) observer.observe(maximizeRef.current);
    observer.observe(document.documentElement);
    report();
    watchScale();
    addEventListener("resize", report);
    return () => {
      observer.disconnect();
      removeEventListener("resize", report);
      scale?.removeEventListener("change", rescaled);
      void appWindow.setMaximizeButton(null).catch(logFailure);
    };
  }, [native, maximizable]);

  if (native) return null;

  return (
    <div className={cn("window-controls no-drag", className)}>
      <button
        type="button"
        tabIndex={-1}
        aria-label={strings.common.windowControls.minimise}
        title={strings.common.windowControls.minimise}
        onClick={() => void appWindow.minimize().catch(logFailure)}
        className="window-control"
      >
        <MinimiseGlyph />
      </button>
      {maximizable && (
        <button
          ref={maximizeRef}
          type="button"
          tabIndex={-1}
          data-hovered={maximizeHovered ? "" : undefined}
          aria-label={maximized ? strings.common.windowControls.restore : strings.common.windowControls.maximise}
          title={maximized ? strings.common.windowControls.restore : strings.common.windowControls.maximise}
          onClick={() => void appWindow.maximize().catch(logFailure)}
          className="window-control"
        >
          {maximized ? <RestoreGlyph /> : <MaximiseGlyph />}
        </button>
      )}
      <button
        type="button"
        tabIndex={-1}
        aria-label={strings.common.buttons.close}
        title={strings.common.buttons.close}
        onClick={() => void appWindow.close().catch(logFailure)}
        className="window-control window-control-close"
      >
        <CloseGlyph />
      </button>
    </div>
  );
}

// 10px 1px-stroke WinUI 3 caption glyphs matching Segoe Fluent Icons.
function MinimiseGlyph() {
  return (
    <svg aria-hidden width="10" height="10" viewBox="0 0 10 10" fill="none">
      <path d="M0 5H10" stroke="currentColor" strokeWidth="1" />
    </svg>
  );
}

function MaximiseGlyph() {
  return (
    <svg aria-hidden width="10" height="10" viewBox="0 0 10 10" fill="none">
      <rect x="0.5" y="0.5" width="9" height="9" rx="1" stroke="currentColor" strokeWidth="1" />
    </svg>
  );
}

function RestoreGlyph() {
  return (
    <svg aria-hidden width="10" height="10" viewBox="0 0 10 10" fill="none">
      <rect x="0.5" y="2.5" width="7" height="7" rx="1" stroke="currentColor" strokeWidth="1" />
      <path
        d="M2.5 2.5V1.5C2.5 0.95 2.95 0.5 3.5 0.5H8.5C9.05 0.5 9.5 0.95 9.5 1.5V6.5C9.5 7.05 9.05 7.5 8.5 7.5H7.5"
        stroke="currentColor"
        strokeWidth="1"
      />
    </svg>
  );
}

function CloseGlyph() {
  return (
    <svg aria-hidden width="10" height="10" viewBox="0 0 10 10" fill="none">
      <path d="M0.5 0.5L9.5 9.5M9.5 0.5L0.5 9.5" stroke="currentColor" strokeWidth="1" />
    </svg>
  );
}
