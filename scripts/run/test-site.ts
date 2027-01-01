// The pages a run of the app opens in its tabs (page-run.ts), for the
// sidebar's performance budget (perf.ts) and the end-to-end suite (e2e.ts):
// busy, still, ticking, leaving and slow ones, one with words to find, and downloads.

// A tab's page (/tab/<n>): its title changes every few seconds, its favicon
// with every third title, and it reloads now and then, so the sidebar hears
// what a window of busy tabs says.
const page = (index: number) => `<!doctype html>
<title>Tab ${index}</title>
<link rel="icon" href="/favicon/${index}/0">
<script>
  let count = 0;
  setInterval(() => {
    count++;
    document.title = "Tab ${index} · " + count;
    if (count % 3 === 0) document.querySelector("link").href = "/favicon/${index}/" + count;
    if (count % 12 === 0) location.reload();
  }, 4000 + Math.random() * 2000);
</script>
<p>Tab ${index}</p>`;

// A tab's page that keeps still (/still/<n>), for what the run measures
// without the others' changes.
const still = (index: number) => `<!doctype html>
<title>Still ${index}</title>
<link rel="icon" href="/favicon/${index}/0">
<p>Still ${index}</p>`;

// A page that leaves for another by itself a moment after it loads
// (/leaves/<address>), as a login goes to another site and back.
const leaves = (to: string) => `<!doctype html>
<title>Leaves</title>
<script>
  window.addEventListener("load", () => setTimeout(() => location.assign(${JSON.stringify(to)}), 300));
</script>`;

// A page whose title changes five times a second (/ticker/<n>), as a chat's
// with a flashing count does, for what the pins cost as they follow it.
const ticker = (index: number) => `<!doctype html>
<title>Ticker ${index}</title>
<link rel="icon" href="/favicon/${index}/0">
<script>
  let count = 0;
  setInterval(() => (document.title = "(" + ++count + ") Ticker ${index}"), 200);
</script>
<p>Ticker ${index}</p>`;

// A static page with known repeated words (/find), for find-in-page match
// counts and stepping (3x "kestrel", 2x "skylark", 0x "albatross").
const findPage = () => `<!doctype html>
<title>Find Target</title>
<link rel="icon" href="/favicon/90/0">
<p>The kestrel hovered above the ridge.</p>
<p>Another kestrel glided past a skylark.</p>
<p>A third kestrel circled beside a second skylark.</p>`;

// A page (/download-trigger/<name>) that clicks an attachment link to start a
// real download without replacing the tab's document.
const downloadTrigger = (name: string) => `<!doctype html>
<title>Download ${name}</title>
<link rel="icon" href="/favicon/91/0">
<a id="trigger" href="/download-file/${encodeURIComponent(name)}">Download ${name}</a>
<script>
  window.addEventListener("load", () => {
    setTimeout(() => document.getElementById("trigger")?.click(), 50);
  });
</script>`;

// Streams a deterministic 64 KB file over ~1.2 s so a run can observe both the
// in-progress download indicator and the completed download state.
const DOWNLOAD_CHUNKS = 8;
const DOWNLOAD_CHUNK_BYTES = 8192;
const DOWNLOAD_TOTAL_BYTES = DOWNLOAD_CHUNKS * DOWNLOAD_CHUNK_BYTES;

function downloadFile(name: string) {
  const safe = name.replace(/[^a-zA-Z0-9._-]/g, "_") || "download.txt";
  const chunk = new Uint8Array(DOWNLOAD_CHUNK_BYTES).fill(0x57); // "W"
  let sent = 0;
  const body = new ReadableStream({
    async pull(controller) {
      if (sent >= DOWNLOAD_CHUNKS) return controller.close();
      if (sent > 0) await Bun.sleep(150);
      controller.enqueue(chunk);
      sent++;
    }
  });
  return new Response(body, {
    headers: {
      "content-type": "application/octet-stream",
      "content-disposition": `attachment; filename="${safe}"`,
      "content-length": String(DOWNLOAD_TOTAL_BYTES),
      "cache-control": "no-store"
    }
  });
}

// A page that is still loading for `seconds` (/slow/<seconds>): its body
// comes a little at a time, and only then ends.
function slow(seconds: number) {
  const encoder = new TextEncoder();
  let sent = 0;
  return new ReadableStream({
    async pull(controller) {
      if (sent === 0) controller.enqueue(encoder.encode("<!doctype html><title>Loading</title><p>Loading"));
      await Bun.sleep(250);
      controller.enqueue(encoder.encode("."));
      if (++sent >= seconds * 4) controller.close();
    }
  });
}

const favicon = (hue: number) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16" rx="3" fill="oklch(0.65 0.17 ${hue})"/></svg>`;

function respond(request: Request) {
  const [, kind, index, count] = new URL(request.url).pathname.split("/");
  const html = { headers: { "content-type": "text/html" } };
  if (kind === "tab") return new Response(page(Number(index)), html);
  if (kind === "still") return new Response(still(Number(index)), html);
  if (kind === "leaves") return new Response(leaves(decodeURIComponent(index ?? "")), html);
  if (kind === "ticker") return new Response(ticker(Number(index)), html);
  if (kind === "slow") return new Response(slow(Number(index)), html);
  if (kind === "find") return new Response(findPage(), html);
  if (kind === "download-trigger") return new Response(downloadTrigger(decodeURIComponent(index ?? "file.txt")), html);
  if (kind === "download-file") return downloadFile(decodeURIComponent(index ?? "file.txt"));
  if (kind === "favicon")
    return new Response(favicon((Number(index) * 47 + Number(count) * 13) % 360), {
      headers: { "content-type": "image/svg+xml" }
    });
  return new Response("Not found", { status: 404 });
}

/**
 * Serves the pages from this machine, at `url` and again at `otherOrigin`, for
 * what changes as a page goes to another site, such as a peek opening from a
 * pin. The script stays until `stop` is called.
 */
export function startTestSite() {
  const [server, other] = [0, 0].map((port) => Bun.serve({ hostname: "127.0.0.1", port, fetch: respond }));
  return {
    url: server.url.origin,
    otherOrigin: other.url.origin,
    stop: () => {
      server.stop();
      other.stop();
    }
  };
}
