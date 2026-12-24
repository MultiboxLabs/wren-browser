// Runs end-to-end scenarios against a real Dev Wren.app on an isolated data
// folder (`run/page-run.ts`), behind the user's windows (`open -W -n -g`).
// Scenarios live under `src/renderer/e2e/scenarios/` and are catalogued in
// `src/renderer/e2e/catalog.ts`.
//
//   --scenario <name>  run one or more scenarios (repeatable; runs all when omitted)
//   --list             list available scenarios and exit
//   --no-build         run the Wren.app already built
//   --quick            pass --quick to `scripts/build.ts --channel dev`
import { parseArgs } from "util";
import { SCENARIOS, type ScenarioName } from "../src/renderer/e2e/catalog";
import { buildForRun, pageRun } from "./run/page-run";
import { startTestSite } from "./run/test-site";

const { values } = parseArgs({
  args: process.argv.slice(2),
  options: {
    scenario: { type: "string", multiple: true },
    list: { type: "boolean", default: false },
    "no-build": { type: "boolean", default: false },
    quick: { type: "boolean", default: false }
  }
});

if (values.list) {
  console.log("Available E2E scenarios:");
  for (const { name, description } of SCENARIOS) console.log(`  ${name.padEnd(16)} ${description}`);
  process.exit(0);
}

const knownNames = new Set<string>(SCENARIOS.map((scenario) => scenario.name));
const requested = values.scenario?.length ? values.scenario : SCENARIOS.map((scenario) => scenario.name);
const unknown = requested.filter((name) => !knownNames.has(name));
if (unknown.length > 0) {
  console.error(`Unknown scenario(s): ${unknown.join(", ")}`);
  console.error(`Available scenarios: ${SCENARIOS.map((scenario) => scenario.name).join(", ")}`);
  process.exit(1);
}

// Preserve CLI order while dropping duplicate flags.
const scenarios = [...new Set(requested)] as ScenarioName[];

let currentScenario = "";
let currentScene = "";
let checked = 0;
let wrong = 0;
let known = 0;
const completedScenarios = new Set<string>();

if (!values["no-build"]) await buildForRun({ quick: values.quick });
const site = startTestSite();
await pageRun(
  { run: "e2e", url: site.url, otherOrigin: site.otherOrigin, scenarios },
  {
    background: true,
    starting: `Running E2E scenarios: ${scenarios.join(", ")}…`,
    heard: (entry) => {
      if (entry.kind !== "e2e") return;
      completedScenarios.add(entry.scenario);
      if (entry.scenario !== currentScenario) {
        currentScenario = entry.scenario;
        currentScene = "";
        console.log(`\n=== ${entry.scenario} ===`);
      }
      if (entry.scene !== currentScene) {
        currentScene = entry.scene;
        console.log(`\n${entry.scene}`);
      }
      checked++;
      if (entry.wrong === null) return console.log(`  ✓ ${entry.name}`);
      // Marked as failing until a change to come (`Step.fails`): does not fail the run.
      if (entry.known !== null) known++;
      else wrong++;
      console.log(`  ${entry.known === null ? "✗" : "!"} ${entry.name}: ${entry.wrong}`);
      if (entry.known !== null) console.log(`    Known: ${entry.known}`);
      for (const name of entry.untried) console.log(`  – ${name}: not tried`);
    }
  }
).finally(site.stop);

if (checked === 0) {
  console.error("The E2E run executed no checks.");
  process.exit(1);
}
const missing = scenarios.filter((name) => !completedScenarios.has(name));
if (missing.length > 0) {
  console.error(`\nScenario(s) reported no checks: ${missing.join(", ")}`);
  process.exit(1);
}
if (wrong) {
  console.error(`\n${wrong} of ${checked} E2E checks failed.`);
  process.exit(1);
}
if (known) console.log(`\n${checked - known} E2E checks passed, and ${known} failed that are marked as failing.`);
else console.log(`\nAll ${checked} E2E checks passed across ${scenarios.length} scenario(s).`);
