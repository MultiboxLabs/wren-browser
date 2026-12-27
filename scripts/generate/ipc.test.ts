import { describe, expect, test } from "bun:test";
import { client, type Contract } from "./ipc";

const contract = (entries: Partial<Contract["entries"][number]>[], types: string[] = []): Contract => ({
  types,
  entries: entries.map((entry) => ({ kind: "call", name: "find.set", docs: "", params: [], value: "null", ...entry }))
});

describe("the client", () => {
  test("a call takes its arguments in order, and passes them as an object", () => {
    const params = [
      { name: "id", type: "number" },
      { name: "muted", type: "boolean" }
    ];
    expect(client(contract([{ name: "browser.setMuted", params }]))).toContain(
      'setMuted: (id: number, muted: boolean) => wren.invoke<null>("browser.setMuted", { id, muted })'
    );
  });

  test("a message is heard by the name of its own with `on` before it, beside a call of that name", () => {
    const text = client(contract([{ name: "find.state" }, { kind: "event", name: "find.state", value: "Bar | null" }]));
    expect(text).toContain('state: () => wren.invoke<null>("find.state", {  })');
    expect(text).toContain(
      'onState: (listener: (value: Bar | null) => void) => wren.on<Bar | null>("find.state", listener)'
    );
  });

  test("an object uses `wren`, and one a page in a tab uses too can be made for its link", () => {
    const text = client(contract([{ name: "find.end" }, { name: "migrate.run" }]));
    expect(text).toContain("export const find = {");
    expect(text).toContain("export const migrateCalls = (link: Link) => ({");
    expect(text).toContain('run: () => link.invoke<null>("migrate.run"');
    expect(text).toContain("export const migrate = migrateCalls(appLink);");
    expect(text).toContain('import { appLink, type Link } from "./link";');
    expect(client(contract([{ name: "find.end" }]))).not.toContain("Link");
  });

  test("a comment of one line goes on one, and a longer one keeps its lines", () => {
    const text = client(
      contract(
        [{ docs: "Ends it." }, { name: "find.step", docs: "To the next.\nIt wraps." }],
        ["/**\n * A bar.\n */\nexport type Bar = {};"]
      )
    );
    expect(text).toContain("/** Ends it. */");
    expect(text).toContain("/** A bar. */");
    expect(text).toContain("/**\n * To the next.\n * It wraps.\n */");
  });
});
