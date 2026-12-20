// The `window` E2E scenario: maximises the window and restores it by the
// call a page's own maximise button makes, and checks that the app says
// which it is, when asked and as it changes.

import { appWindow } from "@/ipc";
import { until } from "@/e2e/dragging";
import { type E2EScenario } from "@/e2e/harness";

export const windowScenario: E2EScenario = () => {
  // What the app has told the page as the window changed.
  const heard: boolean[] = [];
  let stop = () => {};
  // How the window started: a small screen may open one at its maximised size.
  let started = false;

  // Makes the call, then waits until the window is `now`, asked and told.
  const changedTo = async (now: boolean) => {
    let asked: boolean | undefined;
    await appWindow.maximize();
    await until(
      async () => {
        asked = await appWindow.maximized();
        return asked === now && heard.at(-1) === now;
      },
      () =>
        `The window should be ${now ? "maximised" : "restored"}. Asked, it says ${asked}; it told the page ${heard.length ? heard.join(", ") : "nothing"}.`
    );
  };

  return [
    {
      name: "Maximising and restoring the window",
      steps: [
        {
          name: "the maximise call changes the window and tells its page",
          does: async () => {
            stop = appWindow.onMaximized((maximized) => heard.push(maximized));
            started = await appWindow.maximized();
            await changedTo(!started);
          }
        },
        {
          name: "the same call puts the window back",
          does: async () => {
            await changedTo(started);
            stop();
          }
        }
      ]
    }
  ];
};
