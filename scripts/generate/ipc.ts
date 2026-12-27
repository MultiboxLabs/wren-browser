// Writes src/renderer/ipc/client.ts, the pages' side of every call and
// message, from the declarations in src/main/ipc/ (`contract!`, contract.rs).
// Only Rust knows the types those name, so a unit test there writes them as
// JSON, and this turns that into TypeScript.
//
// The client is kept in git, unlike the other generated modules: writing it
// compiles the main process, which needs Wren Runtime.
import { mkdirSync, readFileSync, rmSync } from "node:fs";
import { resolve } from "node:path";
import { format, resolveConfig } from "prettier";
import { cargoTest } from "../shared/cargo-test.ts";
import type { Generator } from "./index.ts";

const path = "src/renderer/ipc/client.ts";

/** The test that writes the contract, and where it is told to (contract.rs). */
const TEST = "ipc::contract::tests::the_contract_is_whole";
const contractPath = resolve("target/ipc-contract.json");

/** A call or a message. A message takes nothing, and `value` is what it says. */
type Entry = {
  kind: "call" | "event";
  /** The client's object, then its method. */
  name: string;
  docs: string;
  params: { name: string; type: string }[];
  /** The type of a call's answer, or of a message. */
  value: string;
};

export type Contract = {
  /** Each type that crosses, declared in TypeScript. */
  types: string[];
  entries: Entry[];
};

/**
 * The objects a page in a tab uses too, which has no `wren`
 * (src/renderer/ipc/tab-link.ts): beside the object every page has, each has
 * a function that makes it for another link.
 */
const LINKED = new Set(["migrate"]);

const HEADER = `// The pages' side of the calls the main process answers and the messages it
// sends. Generated from the \`contract!\` of each file in src/main/ipc/ by
// scripts/generate/ipc.ts: change it there, and run \`bun run codegen:ipc\`.
`;

const capitalised = (name: string) => name[0].toUpperCase() + name.slice(1);

function method({ kind, name, docs, params, value }: Entry, link: string) {
  const own = name.split(".")[1];
  const comment = docs ? `/**\n * ${docs.replaceAll("\n", "\n * ")}\n */\n` : "";
  if (kind === "event")
    return `${comment}on${capitalised(own)}: (listener: (value: ${value}) => void) => ${link}.on<${value}>("${name}", listener)`;
  const taken = params.map((param) => `${param.name}: ${param.type}`).join(", ");
  const passed = params.map((param) => param.name).join(", ");
  return `${comment}${own}: (${taken}) => ${link}.invoke<${value}>("${name}", { ${passed} })`;
}

/** The client's source, not yet formatted. */
export function client({ types, entries }: Contract) {
  const objects = Map.groupBy(entries, (entry) => entry.name.split(".")[0]);
  const parts = [...objects]
    .sort(([a], [b]) => (a < b ? -1 : 1))
    .map(([object, own]) => {
      const methods = (link: string) => own.map((entry) => method(entry, link)).join(",\n");
      if (!LINKED.has(object)) return `export const ${object} = {\n${methods("wren")}\n};`;
      return [
        `/** \`${object}\`'s calls, made through \`link\`. */`,
        `export const ${object}Calls = (link: Link) => ({\n${methods("link")}\n});`,
        "",
        `export type ${capitalised(object)}Calls = ReturnType<typeof ${object}Calls>;`,
        "",
        `/** \`${object}\`'s calls, straight to the main process. */`,
        `export const ${object} = ${object}Calls(appLink);`
      ].join("\n");
    });
  const linked = [...objects.keys()].some((object) => LINKED.has(object));
  const source = [HEADER, ...(linked ? ['import { appLink, type Link } from "./link";'] : []), ...types, ...parts].join(
    "\n\n"
  );
  // A comment of one line goes on one.
  return source.replace(/\/\*\*\n \* (.*)\n \*\//g, "/** $1 */") + "\n";
}

async function contract(): Promise<Contract> {
  // An old one never passes for the new one.
  rmSync(contractPath, { force: true });
  mkdirSync("target", { recursive: true });
  const { code, output } = await cargoTest(["--lib", TEST, "--", "--exact"], {
    env: { WREN_IPC_CONTRACT: contractPath },
    quiet: true
  });
  if (code) throw new Error(`${output}\ncodegen: src/main/ipc/ gave no contract, so ${path} is as it was.`);
  return JSON.parse(readFileSync(contractPath, "utf8")) as Contract;
}

export const ipc: Generator = {
  name: "ipc",
  needs: ["strings"],
  async modules() {
    const text = await format(client(await contract()), { ...(await resolveConfig(path)), filepath: path });
    return [{ path, text }];
  }
};
