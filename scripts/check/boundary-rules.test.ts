// Each rule of scripts/check/boundary-rules.ts, failing on the form it is there
// to catch and passing on its nearest neighbour. A rule reads text, not syntax,
// so a form with no fixture here is a form it may miss.
import { describe, expect, test } from "bun:test";

import {
  declaresIpc,
  codeOnly,
  crateModules,
  ipcIssues,
  pairingIssues,
  platformCrates,
  rendererIpc,
  rendererIssues,
  rustIpc,
  rustIssues
} from "./boundary-rules";

const crates = platformCrates(`
[dependencies]
serde = "1"

# Only platform/macos/ may use these.
[target.'cfg(target_os = "macos")'.dependencies]
objc2 = "0.6"
block2 = "0.6"
objc2-app-kit = { version = "0.3", features = ["a"] }

[target.'cfg(target_os = "windows")'.dependencies]
windows = { version = "0.62", features = [
    "Win32_Foundation",
] }
windows-numerics = "0.3"

[profile.release]
lto = true
`);

/** The messages a Rust file earns. */
const rust = (file: string, source: string) => rustIssues(file, source, crates).map((issue) => issue.message);
const renderer = (file: string, source: string) => rendererIssues(file, source).map((issue) => issue.message);

describe("platformCrates", () => {
  test("reads each platform's table, by the names Rust uses", () => {
    expect(crates).toEqual({
      macos: ["objc2", "block2", "objc2_app_kit"],
      windows: ["windows", "windows_numerics"]
    });
  });

  test("finds nothing in a manifest with no such table", () => {
    expect(platformCrates('[dependencies]\nserde = "1"\n')).toEqual({ macos: [], windows: [] });
  });
});

describe("codeOnly", () => {
  test("blanks comments, strings and character literals, and keeps lifetimes", () => {
    const code = codeOnly(
      [
        'let a = "objc2::x"; // objc2::y',
        "/* outer /* inner */ objc2::z */ let b = 'x';",
        "fn f<'a>(s: &'a str) {}"
      ].join("\n")
    );
    expect(code).not.toContain("objc2");
    expect(code).toContain("fn f<'a>(s: &'a str) {}");
    expect(code.split("\n")).toHaveLength(3);
  });

  test("blanks a raw string, and a quote inside a character literal", () => {
    const code = codeOnly(`let a = r#"use objc2::x; "quoted""#; let q = '"'; let after = 1;`);
    expect(code).not.toContain("objc2");
    expect(code).toContain("let after = 1;");
  });
});

describe("a platform's crates stay in its folder", () => {
  test("a macOS crate in a part fails, by any of its names", () => {
    expect(rust("src/main/windows/open.rs", "use objc2_app_kit::NSColor;")).toEqual([
      "objc2_app_kit is allowed only in src/main/platform/macos/"
    ]);
    expect(rust("src/main/windows/open.rs", "let b = block2::RcBlock::new(|| {});")).toHaveLength(1);
    expect(rust("src/main/windows/open.rs", "use ::objc2::rc::Retained;")).toHaveLength(1);
    expect(rust("src/main/platform/windows/apps.rs", "use objc2::rc::Retained;")).toHaveLength(1);
  });

  test("the same crate in macOS's folder passes, as does a name that only looks like one", () => {
    expect(rust("src/main/platform/macos/system.rs", "use objc2_app_kit::NSColor;")).toEqual([]);
    expect(rust("src/main/windows/open.rs", 'use my_objc2::x; let s = "objc2::x"; // objc2::y')).toEqual([]);
  });

  test("a Windows crate in a part fails", () => {
    expect(rust("src/main/tabs/open.rs", "use windows::Win32::Foundation::HWND;")).toHaveLength(1);
    expect(rust("src/main/tabs/open.rs", "let v = windows_numerics::Vector2::default();")).toEqual([
      "windows_numerics is allowed only in src/main/platform/windows/"
    ]);
    expect(rust("src/main/platform/macos/system.rs", "use windows::core::w;")).toHaveLength(1);
  });

  test("Wren's own windows module passes, and so does the crate in Windows' folder", () => {
    expect(rust("src/main/tabs/open.rs", "use crate::windows;\nwindows::open(state);")).toEqual([]);
    expect(rust("src/main/platform/windows/system.rs", "use windows::Win32::Foundation::HWND;")).toEqual([]);
  });
});

describe("crateModules", () => {
  const names = (file: string, code: string) => crateModules(file, code).map((reached) => reached.name);

  test("reads one path, a group, and a path with no use", () => {
    expect(names("src/main/db/pins.rs", "use crate::tabs::Tab;")).toEqual(["tabs"]);
    expect(names("src/main/db/pins.rs", "use crate::{app::State, tabs::{self, Tab}, pins};")).toEqual([
      "app",
      "tabs",
      "pins"
    ]);
    expect(names("src/main/db/pins.rs", "let n = crate::tabs::count(state);")).toEqual(["tabs"]);
  });

  test("follows super only once it has climbed to the crate's root", () => {
    expect(names("src/main/db/pins.rs", "use super::queries::all;")).toEqual([]);
    expect(names("src/main/db/pins.rs", "use super::super::tabs::Tab;")).toEqual(["tabs"]);
    expect(names("src/main/db/pins/mod.rs", "use super::super::{tabs, app};")).toEqual(["tabs", "app"]);
    expect(names("src/main/platform/windows/window/backdrop.rs", "super::super::system::os_version()")).toEqual([]);
  });
});

describe("which way calls go", () => {
  test("db, pages and platform reach no part and no other layer", () => {
    expect(rust("src/main/db/pins.rs", "use crate::tabs::Tab;")).toEqual(["src/main/db/ must not reach crate::tabs"]);
    expect(rust("src/main/pages/mod.rs", "use crate::{app::State, platform};")).toEqual([
      "src/main/pages/ must not reach crate::platform"
    ]);
    expect(rust("src/main/platform/files.rs", "let d = crate::downloads::folder();")).toHaveLength(1);
    expect(rust("src/main/db/pins.rs", "use super::super::tabs::Tab;")).toHaveLength(1);
  });

  test("they may reach the core's shared items and themselves", () => {
    expect(rust("src/main/db/pins.rs", "use crate::app::strings;\nuse crate::db::Db;\nuse super::queries;")).toEqual(
      []
    );
  });

  test("menus never reaches ipc", () => {
    expect(rust("src/main/menus/site.rs", "use crate::ipc::told;")).toEqual([
      "src/main/menus/ must not call crate::ipc"
    ]);
    expect(rust("src/main/menus/site.rs", "use crate::{tabs, ipc};")).toHaveLength(1);
    expect(rust("src/main/menus/site.rs", "use crate::{tabs, platform};")).toEqual([]);
  });
});

describe("what a layer uses of the core", () => {
  test("a layer that calls into the core fails", () => {
    expect(rust("src/main/ipc/menu.rs", "app::run_menu_command(state, id);")).toEqual([
      "a layer uses only State, strings, channel and main_thread of crate::app, not run_menu_command"
    ]);
    expect(rust("src/main/ipc/menu.rs", "use crate::app::{State, commands};")).toHaveLength(1);
    expect(rust("src/main/ipc/menu.rs", "crate::app::commands::menu_command(state, mt, id, None);")).toHaveLength(1);
  });

  test("its shared items pass, and menus alone hands on a main-menu command", () => {
    expect(
      rust("src/main/ipc/menu.rs", "use crate::app::{State, strings};\nuse crate::app::main_thread::MainOnce;")
    ).toEqual([]);
    expect(rust("src/main/menus/main_menu/popup.rs", "app::commands::menu_command(&state, mt, &id, browser);")).toEqual(
      []
    );
  });

  test("a part may call the core", () => {
    expect(rust("src/main/tabs/open.rs", "crate::app::commands::menu_command(state, mt, id, None);")).toEqual([]);
  });
});

describe("code for one platform", () => {
  const elsewhere = "code for one platform goes in src/main/platform/'s folders, not behind a cfg here";

  test("a platform's cfg outside platform's folders fails", () => {
    expect(rust("src/main/tabs/open.rs", '#[cfg(target_os = "windows")]\nfn f() {}')).toEqual([elsewhere]);
    expect(rust("src/main/tabs/open.rs", "#[cfg(not(\n    windows\n))]\nfn f() {}")).toEqual([elsewhere]);
    expect(rust("src/main/tabs/open.rs", '#[cfg_attr(target_os = "macos", allow(dead_code))]\nfn f() {}')).toEqual([
      elsewhere
    ]);
  });

  test("a build's cfg passes, as does a platform's in a comment or a string", () => {
    expect(rust("src/main/tabs/open.rs", "#[cfg(test)]\nmod tests {}\n#[cfg(debug_assertions)]\nfn f() {}")).toEqual(
      []
    );
    expect(rust("src/main/tabs/open.rs", '// #[cfg(target_os = "windows")]\nlet s = "#[cfg(windows)]";')).toEqual([]);
  });

  test("platform's folders, its mod.rs and the entry points may have one", () => {
    const gated = '#[cfg(target_os = "windows")]\nmod windows;';
    for (const file of [
      "src/main/platform/windows/system.rs",
      "src/main/platform/macos/system.rs",
      "src/main/platform/mod.rs",
      "src/main/main.rs",
      "src/main/lib.rs"
    ]) {
      expect(rust(file, gated)).toEqual([]);
    }
  });

  test("an interface file has none but the form for a type one platform never builds yet", () => {
    expect(rust("src/main/platform/window.rs", '#[cfg(target_os = "macos")]\npub fn f() {}')).toEqual([
      "an interface file of platform/ passes through to each platform's folder, with no platform cfg"
    ]);
    expect(
      rust(
        "src/main/platform/updater.rs",
        '#[cfg_attr(\n    target_os = "windows",\n    expect(dead_code, reason = "Windows has no updater yet")\n)]\npub struct Updater;'
      )
    ).toEqual([]);
  });
});

describe("the renderer's imports", () => {
  test("radix-ui outside components/ui fails, and inside it passes", () => {
    expect(renderer("src/renderer/components/sidebar/row.tsx", 'import { Dialog } from "radix-ui";')).toEqual([
      "import radix-ui only inside src/renderer/components/ui/"
    ]);
    expect(renderer("src/renderer/components/ui/dialog.tsx", 'import { Dialog } from "radix-ui";')).toEqual([]);
  });

  test("a ../ import fails, and @/ and ./ pass", () => {
    expect(renderer("src/renderer/components/sidebar/row.tsx", 'import { cn } from "../../utils/cn";')).toEqual([
      "use @/ instead of ../ across src/renderer/ folders"
    ]);
    expect(renderer("src/renderer/components/sidebar/row.tsx", 'const m = await import("../perf/run");')).toHaveLength(
      1
    );
    expect(
      renderer(
        "src/renderer/components/sidebar/row.tsx",
        'import { cn } from "@/utils/cn";\nimport { Row } from "./row";'
      )
    ).toEqual([]);
  });
});

describe("IPC names", () => {
  const rustSide = rustIpc(
    "src/main/ipc/tabs.rs",
    'web_view.handle("tabs.open", open);\nweb_view.send("tabs.changed", &tabs);'
  );
  const tsSide = (source: string) => rendererIpc("src/renderer/ipc/tabs.ts", source);

  test("a name only one side holds fails, on that side", () => {
    const issues = ipcIssues(
      [rustSide],
      [tsSide('wren.invoke<null>("tabs.open", url);\nwren.invoke<null>("tabs.close", id);')]
    );
    expect(issues.map((issue) => `${issue.file}:${issue.line}: ${issue.message}`)).toEqual([
      'src/renderer/ipc/tabs.ts:2: IPC message "tabs.close" has no matching string in src/main/',
      'src/main/ipc/tabs.rs:2: IPC message "tabs.changed" has no matching string in src/renderer/ipc/'
    ]);
  });

  test("names both sides hold pass, wherever in src/main the Rust side sends one", () => {
    const sentElsewhere = rustIpc("src/main/onboarding.rs", 'page.web_view.send("migrate.progress", run);');
    const issues = ipcIssues(
      [rustSide, sentElsewhere],
      [
        tsSide(
          'wren.invoke<null>("tabs.open", url);\nwren.on("tabs.changed", f);\nwren.on<Run>("migrate.progress", g);'
        )
      ]
    );
    expect(issues).toEqual([]);
  });
});

describe("IPC files pair", () => {
  const rendererFiles = ["src/renderer/ipc/tab-switcher.ts", "src/renderer/ipc/index.ts"];

  test("a file of src/main/ipc with no renderer pair fails, and so does a folder", () => {
    expect(pairingIssues(["src/main/ipc/context_menu.rs"], rendererFiles).map((issue) => issue.message)).toEqual([
      "pairs with no src/renderer/ipc/context-menu.ts; src/main/ipc/ holds only a page's calls"
    ]);
    expect(pairingIssues(["src/main/ipc/tab_switcher/mod.rs"], rendererFiles)).toHaveLength(1);
  });

  test("a file that declares its calls needs no pair", () => {
    const file = "src/main/ipc/context_menu.rs";
    expect(declaresIpc('contract! {\n    call Open = "menu.open" {} -> ();\n}')).toBe(true);
    expect(declaresIpc("// contract! {\nfn handle() {}")).toBe(false);
    expect(pairingIssues([file], rendererFiles, new Set([file]))).toEqual([]);
  });

  test("a paired file passes, as do the layer's own", () => {
    expect(
      pairingIssues(["src/main/ipc/tab_switcher.rs", "src/main/ipc/mod.rs", "src/main/ipc/told.rs"], rendererFiles)
    ).toEqual([]);
  });
});
