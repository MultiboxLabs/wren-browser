// Bundles with a provisioning profile other than the manifest's, such as a
// development profile for a local build signed with an Apple Development
// certificate (scripts/build.ts). `wren bundle` reads a profile only from the
// manifest, so this bundles from a copy of the manifest that names the other
// profile.
import { resolve } from "node:path";

/**
 * Calls `bundle` with the manifest to bundle from: `manifest` itself when
 * `profile` is undefined, or a copy of it that names `profile` in place of its
 * own. The copy sits beside the manifest, because `wren bundle` resolves the
 * manifest's paths, and finds the runtime at .wren/runtime, from the
 * manifest's folder. It's deleted once `bundle` settles.
 */
export async function withProvisioningProfile(
  manifest: string,
  profile: string | undefined,
  bundle: (manifest: string) => Promise<unknown>
) {
  if (profile === undefined) return bundle(manifest);
  const copy = manifest.replace(/\.json$/, ".provisioned.json");
  const fields = JSON.parse(await Bun.file(manifest).text());
  await Bun.write(copy, JSON.stringify({ ...fields, provisioningProfile: resolve(profile) }, null, 2));
  try {
    return await bundle(copy);
  } finally {
    await Bun.file(copy).delete();
  }
}
