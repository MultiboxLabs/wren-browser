// Each rule of scripts/check/boundary-rules.ts, failing on the form it is there
// to catch and passing on its nearest neighbour. A rule reads text, not syntax,
// so a form with no fixture here is a form it may miss.
import { describe, expect, test } from "bun:test";

import { codeOnly, crateModules, ipcIssues, platformCrates, rendererIssues, rustIssues } from "./boundary-rules";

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

  test("they may reach the core's shared items and themselves, except db avoids strings", () => {
    expect(rust("src/main/pages/mod.rs", "use crate::app::strings;\nuse crate::pages::UI;")).toEqual([]);
    expect(rust("src/main/db/pins.rs", "use crate::db::Db;\nuse super::queries;")).toEqual([]);
    expect(rust("src/main/db/pins.rs", "use crate::app::strings;")).toEqual([
      "src/main/db/ must not depend on app::strings"
    ]);
    expect(rust("src/main/db/profiles.rs", "use wren::ProfileListEntry;")).toEqual([
      "src/main/db/ must not depend on wren runtime types"
    ]);
  });

  test("rusqlite stays in db/ and features/import/", () => {
    expect(rust("src/main/features/analytics/mod.rs", "use rusqlite::Connection;")).toEqual([
      "use rusqlite only in src/main/db/ or src/main/features/import/"
    ]);
    expect(rust("src/main/db/mod.rs", "use rusqlite::Connection;")).toEqual([]);
    expect(rust("src/main/features/import/snapshot.rs", "use rusqlite::Connection;")).toEqual([]);
  });

  test("only app/mod.rs defines impl State", () => {
    expect(rust("src/main/features/tabs/mod.rs", "impl State {\n fn foo(&self) {}\n}")).toEqual([
      "define methods on State only in src/main/app/mod.rs; feature actions are module functions"
    ]);
    expect(rust("src/main/app/mod.rs", "impl State {\n fn start(&self) {}\n}")).toEqual([]);
    expect(rust("src/main/features/tabs/mod.rs", "impl SettingsState {}")).toEqual([]);
  });

  test("translation layers do not call analytics::record except ipc/analytics.rs", () => {
    const wanted = ["record analytics in the owning feature action, not in a translation layer"];
    expect(rust("src/main/ipc/tabs.rs", "analytics::record(&state, Event::TabOpened);")).toEqual(wanted);
    expect(rust("src/main/menus/item.rs", "analytics::record(&state, Event::TabOpened);")).toEqual(wanted);
    expect(rust("src/main/ipc/analytics.rs", "analytics::record(&state, event);")).toEqual([]);
    expect(rust("src/main/features/tabs/mod.rs", "analytics::record(state, Event::TabOpened);")).toEqual([]);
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

  test("its shared items pass, and menus may not call into app::commands", () => {
    expect(
      rust("src/main/ipc/menu.rs", "use crate::app::{State, strings};\nuse crate::app::main_thread::MainOnce;")
    ).toEqual([]);
    expect(rust("src/main/menus/main_menu/popup.rs", "app::commands::menu_command(&state, mt, &id, browser);")).toEqual(
      ["a layer uses only State, strings, channel and main_thread of crate::app, not commands"]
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
    expect(renderer("src/renderer/features/sidebar/row.tsx", 'import { Dialog } from "radix-ui";')).toEqual([
      "import radix-ui only inside src/renderer/components/ui/"
    ]);
    expect(renderer("src/renderer/components/ui/dialog/dialog.tsx", 'import { Dialog } from "radix-ui";')).toEqual([]);
  });

  test("a ../ import fails, and @/ and ./ pass", () => {
    expect(renderer("src/renderer/features/sidebar/row.tsx", 'import { cn } from "../../utils/cn";')).toEqual([
      "use @/ instead of ../ across src/renderer/ folders"
    ]);
    expect(renderer("src/renderer/features/sidebar/row.tsx", 'const m = await import("../perf/run");')).toHaveLength(1);
    expect(
      renderer(
        "src/renderer/features/sidebar/row.tsx",
        'import { cn } from "@/utils/cn";\nimport { Row } from "./row";'
      )
    ).toEqual([]);
  });
});

describe("the renderer's look", () => {
  const row = "src/renderer/features/library/rows.tsx";

  test("a control written by hand fails outside components/ui, and passes inside it", () => {
    for (const control of [
      "<button onClick={go}>",
      '<input type="text" />',
      "<motion.button {...press(0.9)}>",
      '<div role="radio">',
      '<span role="slider" />',
      '<button\n  type="button"\n>'
    ]) {
      expect(renderer(row, control)).toHaveLength(1);
      expect(renderer("src/renderer/components/ui/search-field.tsx", control)).toEqual([]);
      expect(renderer("src/renderer/pages/game/screens.tsx", control)).toEqual([]);
    }
    expect(renderer(row, "<button>")).toEqual(["use a control of src/renderer/components/ui/ in place of `button`"]);
  });

  test("a shared control, a list's own roles and a comment pass", () => {
    expect(renderer(row, '<Button shape="row" />\n<div role="listbox" />\n// not a <button>')).toEqual([]);
  });

  test("one that stands alone passes, until it writes no control", () => {
    const omnibox = "src/renderer/features/omnibox/omnibox.tsx";
    expect(renderer(omnibox, "<input />")).toEqual([]);
    expect(renderer(omnibox, "<SearchField />")).toHaveLength(1);
  });

  test("a one-off size, corner or duration fails, in components/ui too", () => {
    for (const name of [
      "text-[13px]",
      "text-sm",
      "text-2xl",
      "rounded-[7px]",
      "rounded-t-[7px]",
      "rounded-lg",
      "hover:rounded-tl-xl",
      "duration-150",
      "motion-safe:duration-[150ms]"
    ]) {
      expect(renderer(row, `<div className="flex ${name} p-1" />`)).toHaveLength(1);
      expect(renderer("src/renderer/components/ui/menu/menu.tsx", `"${name}"`)).toHaveLength(1);
      expect(renderer("src/renderer/pages/game/screens.tsx", `"${name}"`)).toEqual([]);
    }
  });

  test("the theme's names, and what is worked out from them, pass", () => {
    const names =
      "text-ui text-fg-3 text-(--landed) rounded-control rounded-full rounded-surface-large rounded-[inherit] " +
      "rounded-[calc(var(--radius-field)-4px)] duration-fade duration-(--settings-control-duration) size-[7px]";
    expect(renderer(row, `<div className="${names}" />`)).toEqual([]);
  });
});

describe("the order of the renderer's folders", () => {
  const imports = (file: string, from: string) => renderer(`src/renderer/${file}`, `import { a } from "@/${from}";`);

  test("each folder imports from its own and any after it", () => {
    for (const [file, from] of [
      ["pages/ui/app.tsx", "features/sidebar/sidebar"],
      ["pages/ui/app.tsx", "pages/ui/top-bar"],
      ["features/peek/peek.tsx", "features/tab-view/placement"],
      ["features/peek/peek.tsx", "ipc"],
      ["components/ui/dialog/dialog.tsx", "stores/window"],
      ["stores/tabs.ts", "utils/settle"],
      ["hooks/hold.ts", "utils/log"],
      ["ipc/follow.ts", "utils/log"],
      ["utils/fill.ts", "ipc"]
    ])
      expect(imports(file, from)).toEqual([]);
  });

  test("one before it fails, however it is imported", () => {
    expect(imports("stores/pins.tsx", "features/space/space-icon")).toEqual([
      "stores/ never imports features/, which may import it"
    ]);
    expect(imports("features/library/library.tsx", "pages/settings/group")).toHaveLength(1);
    expect(imports("components/ui/button/button.tsx", "features/address/field")).toHaveLength(1);
    expect(imports("hooks/hold.ts", "stores/window")).toHaveLength(1);
    expect(imports("utils/url.ts", "hooks/use-now")).toHaveLength(1);
    const file = "src/renderer/stores/pins.tsx";
    expect(renderer(file, 'import type {\n  A\n} from "@/features/peek/peek";')).toHaveLength(1);
    expect(renderer(file, 'const { a } = await import("@/features/peek/peek");')).toHaveLength(1);
    expect(renderer(file, 'import "@/features/peek/peek";')).toHaveLength(1);
    expect(renderer(file, 'export * from "@/features/peek/peek";')).toHaveLength(1);
  });

  test("a page never imports another page", () => {
    expect(imports("pages/onboarding/steps/icon.tsx", "pages/migrate/profiles")).toEqual([
      "a page never imports another page"
    ]);
  });

  test("the test runs are outside it", () => {
    expect(imports("stores/tabs.ts", "perf/measure")).toEqual([]);
    expect(imports("e2e/dragging.ts", "features/sidebar/items")).toEqual([]);
  });
});

describe("calls and messages", () => {
  const messages = (file: string, source: string) =>
    ipcIssues(file, source).map(({ line, message }) => (line ? `${line}: ${message}` : message));
  const contract = `contract! {
    /// Closes a tab.
    call Close = "tabs.close" { id: i32 } -> ();
    event Closed = "tabs.closed" (i32);
}
`;
  const handled = `on(web_view, window, |page, of: Close| Ok(()));\nsend::<Closed>(&window.page.web_view, &id);`;

  test("one registered or sent outside contract.rs fails, however it is wrapped", () => {
    const wanted = "declare it in a contract!, and register or send it through src/main/ipc/contract.rs";
    for (const source of [
      'let _ = web_view.handle("tabs.close", close);',
      'let _ = web_view.handle_call("tabs.close", close);',
      'let _ = window\n    .page\n    .web_view\n    .send("tabs.closed", &id);',
      'let _ = window.page.web_view.send_json("tabs.closed", None);',
      'bridge::send(state, page, "tabs.closed", &id);',
      'bridge::handle_call(state, page, "tabs.close", close);'
    ]) {
      expect(ipcIssues("src/main/tabs/mod.rs", source).map((issue) => issue.message)).toEqual([wanted]);
      expect(ipcIssues("src/main/ipc/contract.rs", source)).toEqual([]);
    }
    expect(messages("src/main/analytics/sender.rs", "let _ = self.messages.send(Message::Clear);")).toEqual([]);
  });

  test("a declared call with no handler fails, and a message never sent", () => {
    expect(messages("src/main/ipc/tabs.rs", contract + handled)).toEqual([]);
    expect(messages("src/main/ipc/tabs.rs", contract)).toEqual([
      "3: call Close has no handler",
      "4: event Closed is never sent"
    ]);
    // What a test reads is no handler, nor is a comment.
    const read = "// on(|page, of: Close| ())\nlet close: Close = serde_json::from_value(value).unwrap();\n";
    expect(messages("src/main/ipc/tabs.rs", contract + read)).toHaveLength(2);
  });

  test("a file of src/main/ipc with no contract! fails, but for the layer's own", () => {
    const wanted = ["has no contract!; src/main/ipc/ holds only a page's calls and messages"];
    expect(messages("src/main/ipc/tabs.rs", "// contract! {\nfn handle() {}")).toEqual(wanted);
    expect(messages("src/main/ipc/tabs/mod.rs", "fn handle() {}")).toEqual(wanted);
    expect(messages("src/main/ipc/told.rs", "pub struct Told;")).toEqual([]);
  });

  test("a field of State from ipc fails", () => {
    const wanted = ["State keeps nothing of src/main/ipc/"];
    expect(ipcIssues("src/main/app/mod.rs", "use crate::ipc::Told;").map((issue) => issue.message)).toEqual(wanted);
    expect(messages("src/main/app/callbacks.rs", "ipc::send_quit_warning(state, mt);")).toEqual([]);
  });

  test("wren itself fails outside src/renderer/ipc", () => {
    const source = 'wren.invoke<null>("tabs.close", { id });\nwren.on<number>("tabs.closed", heard);';
    expect(renderer("src/renderer/stores/tabs.ts", source)).toHaveLength(2);
    expect(renderer("src/renderer/ipc/client.ts", source)).toEqual([]);
  });
});

describe("single-owner stateful primitives", () => {
  test("raw tab closes fail outside tabs/closes.rs and pass inside it", () => {
    const wanted = ["close tabs through src/main/features/tabs/closes.rs::try_close, not raw tab close calls"];
    expect(rust("src/main/features/pins/closing.rs", "BrowserTab::close_all(&tabs, |_| {});")).toEqual(wanted);
    expect(rust("src/main/features/tabs/recreate.rs", "let _ = tab.close_without_asking();")).toEqual(wanted);
    expect(rust("src/main/features/peeks/mod.rs", "tab.close()?;")).toEqual(wanted);
    expect(
      rust(
        "src/main/features/tabs/closes.rs",
        "tab.close()?; tab.close_without_asking()?; BrowserTab::close_all(&tabs, done);"
      )
    ).toEqual([]);
    // Non-tab close calls (popovers, ports, browsers) still pass.
    expect(rust("src/main/features/downloads/shelf.rs", "let _ = popover.close();")).toEqual([]);
  });

  test("raw tab pinning fails outside tabs/roles.rs, while extension pinning passes", () => {
    expect(rust("src/main/features/pins/mod.rs", "tab.set_pinned(true)?;")).toEqual([
      "pin tabs through src/main/features/tabs/roles.rs, not raw set_pinned calls"
    ]);
    expect(rust("src/main/features/tabs/roles.rs", "tab.set_pinned(true)?;")).toEqual([]);
    expect(rust("src/main/ipc/extensions.rs", "extensions::set_pinned(state, browser, id, true);")).toEqual([]);
  });

  test("persisted settings writes fail outside settings/mod.rs and db/settings.rs", () => {
    expect(rust("src/main/features/onboarding.rs", "state.db.update_settings(change)?;")).toEqual([
      "write persisted settings through src/main/features/settings/mod.rs::update"
    ]);
    expect(rust("src/main/features/settings/mod.rs", "state.db.update_settings(change)?;")).toEqual([]);
    expect(rust("src/main/db/settings.rs", "db.update_settings(change).unwrap();")).toEqual([]);
  });

  test("quit-warning writes fail outside quit_warning.rs", () => {
    expect(rust("src/main/ipc/settings.rs", "mt.set_quit_warning(true)?;")).toEqual([
      "change Warn Before Quitting through src/main/features/quit_warning.rs"
    ]);
    expect(rust("src/main/features/quit_warning.rs", "mt.set_quit_warning(true)?;")).toEqual([]);
  });

  test("Browser::close_all fails outside features/windows/", () => {
    expect(rust("src/main/features/spaces.rs", "Browser::close_all(&browsers, done);")).toEqual([
      "close Browsers through src/main/features/windows/, not Browser::close_all directly"
    ]);
    expect(rust("src/main/features/windows/close.rs", "Browser::close_all(&browsers, done);")).toEqual([]);
  });

  test("pin shape DB mutations fail outside pins/open.rs and db/", () => {
    const wanted = ["change pin shape through src/main/features/pins/open.rs so all Browser claims stay in sync"];
    expect(rust("src/main/features/pins/settle.rs", "state.db.split_to_tab(id, 0)?;")).toEqual(wanted);
    expect(rust("src/main/features/pins/mod.rs", "state.db.tab_to_split(id, 1, layout, &page)?;")).toEqual(wanted);
    expect(rust("src/main/features/pins/mod.rs", "state.db.set_pin_split(id, layout, 0.5, false)?;")).toEqual(wanted);
    expect(rust("src/main/features/pins/open.rs", "state.db.split_to_tab(id, 0)?;")).toEqual([]);
    expect(rust("src/main/db/pins/tests.rs", "db.split_to_tab(id, 0).unwrap();")).toEqual([]);
    // Module-path calls into `open::` still pass.
    expect(rust("src/main/features/pins/settle.rs", "open::split_to_tab(state, id, 0)?;")).toEqual([]);
  });

  test("profile creation and DB sync fail outside features/profiles/ and db/", () => {
    const wanted = ["create or sync profiles through src/main/features/profiles/"];
    expect(rust("src/main/features/import/land/profiles.rs", "mt.create_profile(Some(name), done);")).toEqual(wanted);
    expect(rust("src/main/features/onboarding.rs", "state.db.forget_profile(&id)?;")).toEqual(wanted);
    expect(rust("src/main/features/spaces.rs", "state.db.add_profile(&id)?;")).toEqual(wanted);
    expect(rust("src/main/features/profiles/mod.rs", "mt.create_profile(Some(name), done);")).toEqual([]);
    expect(rust("src/main/db/profiles.rs", "db.add_profile(&id).unwrap();")).toEqual([]);
    // Module-path calls into `profiles::` still pass.
    expect(
      rust("src/main/features/import/land/profiles.rs", "profiles::create_profile(state, mt, name, done);")
    ).toEqual([]);
  });
});
