// What the processes of a run's Wren.app use (perf.ts): the CPU time each
// has had and the memory it holds, read with ps as the page marks a scene's
// start or end (scenes.ts), and the report of how much of the CPU each kind
// of process took in each scene, and their memory. Every process of the app
// is in its bundle, which tells them from those of a Wren the user has open.

import { scenesOf } from "./scenes";

/** A kind of process: the app's own, Chromium's GPU process, the pages of Wren's interface, the tabs' pages, or another of Chromium's. */
type Kind = "main" | "gpu" | "interface" | "tabs" | "other";

const kinds: Kind[] = ["main", "gpu", "interface", "tabs", "other"];

type Process = { pid: number; cpu: number; rss: number; command: string };

/** The app's processes at a moment: their CPU time, in seconds, and memory, in KB. */
export type Snapshot = { at: number; processes: Process[] };

/** The processes of the app in `bundle` now. */
export function snapshot(bundle: string): Snapshot {
  const at = performance.now();
  const output = Bun.spawnSync(["ps", "-axww", "-o", "pid=,time=,rss=,command="]).stdout.toString();
  const processes: Process[] = [];
  for (const line of output.split("\n")) {
    const match = line.trim().match(/^(\d+)\s+(\S+)\s+(\d+)\s+(.*)$/);
    if (!match || !match[4].startsWith(`${bundle}/`)) continue;
    processes.push({ pid: Number(match[1]), cpu: seconds(match[2]), rss: Number(match[3]), command: match[4] });
  }
  return { at, processes };
}

// ps's CPU time: [[days-]hours:]minutes:seconds.
function seconds(time: string) {
  return time
    .replace("-", ":")
    .split(":")
    .reduce((total, part, index, parts) => {
      const scale = [1, 60, 3600, 86400][parts.length - 1 - index];
      return total + Number(part) * scale;
    }, 0);
}

// Sorts the processes by kind, the interface's renderer by `interfacePid` (`interfaceOf`).
function kindOf(process: Process, interfacePid: number | undefined): Kind {
  const { command } = process;
  if (!command.includes(" --type=")) return "main";
  if (command.includes("--type=gpu-process")) return "gpu";
  if (command.includes("--type=renderer") && !command.includes("--extension-process")) {
    return process.pid === interfacePid ? "interface" : "tabs";
  }
  return "other";
}

// The renderer of Wren's interface, in a snapshot from before the run opened
// any tab: of the renderers not extensions', the one that has done the most.
// The others wait for tabs, as Chromium keeps one spare, and have done
// almost nothing yet.
function interfaceOf(start: Snapshot) {
  const renderers = start.processes.filter(
    ({ command }) => command.includes("--type=renderer") && !command.includes("--extension-process")
  );
  return renderers.sort((a, b) => b.cpu - a.cpu)[0]?.pid;
}

// Each kind's share of one CPU core between two snapshots, in percent; a
// process that came or went between them counts from 0 or not at all.
function cpuBetween(from: Snapshot, to: Snapshot, interfacePid: number | undefined): Record<Kind, number> {
  const wall = (to.at - from.at) / 1000;
  const before = new Map(from.processes.map((process) => [process.pid, process.cpu]));
  const shares = Object.fromEntries(kinds.map((kind) => [kind, 0])) as Record<Kind, number>;
  for (const process of to.processes) {
    const used = process.cpu - (before.get(process.pid) ?? 0);
    shares[kindOf(process, interfacePid)] += (100 * Math.max(0, used)) / wall;
  }
  return shares;
}

// Each kind's memory in a snapshot, in MB.
function memoryOf(at: Snapshot, interfacePid: number | undefined): Record<Kind, number> {
  const sums = Object.fromEntries(kinds.map((kind) => [kind, 0])) as Record<Kind, number>;
  for (const process of at.processes) sums[kindOf(process, interfacePid)] += process.rss / 1024;
  return sums;
}

/**
 * Prints each kind of process's CPU, in percent of a core, in each scene of
 * `marks`, what was read at each scene's marks, and their memory as the
 * window is left alone, and once the tabs are open.
 */
export function reportUsage(marks: Map<string, Snapshot>) {
  const start = marks.get("idle:start");
  if (!start) return;
  const interfacePid = interfaceOf(start);
  const column = (text: string) => text.padStart(10);
  const row = (name: string, values: Record<Kind, number>, digits: number) =>
    console.log(`  ${name.padEnd(14)}${kinds.map((kind) => column(values[kind].toFixed(digits))).join("")}`);
  console.log(`\nCPU, % of a core${kinds.map(column).join("")}`);
  for (const { scene, start, end } of scenesOf(marks)) row(scene, cpuBetween(start, end, interfacePid), 1);
  console.log(`\nMemory, MB${" ".repeat(6)}${kinds.map(column).join("")}`);
  for (const name of ["idle:end", "updates:end"]) {
    const at = marks.get(name);
    if (at) row(name, memoryOf(at, interfacePid), 0);
  }
}
