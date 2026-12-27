// Writes the renderer's typed IPC modules from `contract!` declarations in
// src/main/ipc/ (contract.rs):
// - src/renderer/ipc/client.ts: native WebView IPC (`wren.invoke` / `wren.on`)
//   plus shared types and `*Calls(link)` factories for relayed contracts.
// - src/renderer/ipc/relay.ts: relayed `wren://` tab-page IPC over Wren
//   Components (`relayed()` in tab-link.ts).
//
// Both files are kept in git, unlike the other generated modules: writing them
// compiles the main process, which needs Wren Runtime.
import { mkdirSync, readFileSync, rmSync } from "node:fs";
import { resolve } from "node:path";
import { format, resolveConfig } from "prettier";
import { cargoTest } from "../shared/cargo-test.ts";
import type { Generator } from "./index.ts";

const clientPath = "src/renderer/ipc/client.ts";
const relayPath = "src/renderer/ipc/relay.ts";

/** The test that writes the contract, and where it is told to (contract.rs). */
const TEST = "ipc::contract::tests::the_contract_is_whole";
const contractPath = resolve("target/ipc-contract.json");

export type Transport = "webview" | "relay" | "both";

/** A call or a message. A message takes nothing, and `value` is what it says. */
type Entry = {
  kind: "call" | "event";
  /** Which transport(s) may carry this entry. */
  transport: Transport;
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

const CLIENT_HEADER = `// The WebView pages' side of the calls the main process answers and the
// messages it sends. Generated from the \`contract!\` of each file in
// src/main/ipc/ by scripts/generate/ipc.ts: change it there, and run
// \`bun run codegen:ipc\`.
`;

const RELAY_HEADER = `// The relayed tab pages' side of IPC calls carried over Wren Components
// (tab-link.ts). Generated from \`transport: relay(...)\` and
// \`transport: webview + relay(...)\` declarations in src/main/ipc/ by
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

function objectTransport(entries: Entry[]): Transport {
  const hasWebView = entries.some((entry) => entry.transport === "webview" || entry.transport === "both");
  const hasRelay = entries.some((entry) => entry.transport === "relay" || entry.transport === "both");
  if (hasWebView && hasRelay) return "both";
  if (hasRelay) return "relay";
  return "webview";
}

function collapseOneLineDocs(source: string): string {
  return source.replace(/\/\*\*\n \* (.*)\n \*\//g, "/** $1 */") + "\n";
}

/** `src/renderer/ipc/client.ts`'s source, not yet formatted. */
export function client({ types, entries }: Contract) {
  const objects = Map.groupBy(entries, (entry) => entry.name.split(".")[0]);
  let usesLink = false;
  let usesAppLink = false;
  const parts = [...objects]
    .sort(([a], [b]) => (a < b ? -1 : 1))
    .map(([object, own]) => {
      const methods = (link: string) => own.map((entry) => method(entry, link)).join(",\n");
      const transport = objectTransport(own);
      if (transport === "webview") return `export const ${object} = {\n${methods("wren")}\n};`;
      usesLink = true;
      const lines = [
        `/** \`${object}\`'s calls, made through \`link\`. */`,
        `export const ${object}Calls = (link: Link) => ({\n${methods("link")}\n});`,
        "",
        `export type ${capitalised(object)}Calls = ReturnType<typeof ${object}Calls>;`
      ];
      if (transport === "both") {
        usesAppLink = true;
        lines.push(
          "",
          `/** \`${object}\`'s calls, straight to the main process. */`,
          `export const ${object} = ${object}Calls(appLink);`
        );
      }
      return lines.join("\n");
    });
  const linkImport = usesAppLink
    ? ['import { appLink, type Link } from "./link";']
    : usesLink
      ? ['import type { Link } from "./link";']
      : [];
  const source = [CLIENT_HEADER, ...linkImport, ...types, ...parts].join("\n\n");
  return collapseOneLineDocs(source);
}

/** `src/renderer/ipc/relay.ts`'s source, not yet formatted. */
export function relayClient({ entries }: Contract) {
  const objects = Map.groupBy(entries, (entry) => entry.name.split(".")[0]);
  const relayed = [...objects]
    .filter(([, own]) => objectTransport(own) !== "webview")
    .map(([object]) => object)
    .sort((a, b) => (a < b ? -1 : 1));
  if (relayed.length === 0) {
    return `${RELAY_HEADER}\nexport const relay = {};\n`;
  }
  const factories = relayed.map((object) => `${object}Calls`).join(", ");
  const members = relayed.map((object) => `  ${object}: ${object}Calls(link)`).join(",\n");
  const source = [
    RELAY_HEADER,
    `import { ${factories} } from "./client";\nimport { relayed } from "./tab-link";`,
    "const link = relayed();",
    `/** Relayed IPC calls for \`wren://\` pages running inside browser tabs. */\nexport const relay = {\n${members}\n};`
  ].join("\n\n");
  return collapseOneLineDocs(source);
}

async function contract(): Promise<Contract> {
  // An old one never passes for the new one.
  rmSync(contractPath, { force: true });
  mkdirSync("target", { recursive: true });
  const { code, output } = await cargoTest(["--lib", TEST, "--", "--exact"], {
    env: { WREN_IPC_CONTRACT: contractPath },
    quiet: true
  });
  if (code) throw new Error(`${output}\ncodegen: src/main/ipc/ gave no contract, so ${clientPath} is as it was.`);
  return JSON.parse(readFileSync(contractPath, "utf8")) as Contract;
}

export const ipc: Generator = {
  name: "ipc",
  needs: ["strings"],
  async modules() {
    const data = await contract();
    const clientConfig = await resolveConfig(clientPath);
    const relayConfig = await resolveConfig(relayPath);
    const [clientText, relayText] = await Promise.all([
      format(client(data), { ...clientConfig, filepath: clientPath }),
      format(relayClient(data), { ...relayConfig, filepath: relayPath })
    ]);
    return [
      { path: clientPath, text: clientText },
      { path: relayPath, text: relayText }
    ];
  }
};
