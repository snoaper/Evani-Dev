// The public engine export omits the material viewer's reference pictures.
// The two historical seed/swap tests need original, byte-exact pictures. Work
// in a scratch project so the tests never fill or overwrite the viewer folder.
import { after } from "node:test";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const assets = "apps/material-view/assets";
const load = file => JSON.parse(readFileSync(join(root, file), "utf8"));
const index = load(assets + "/proc-refs/index.json");

async function picture(asset, staged) {
  const name = "proc-refs/" + asset + ".jpg";
  const sha256 = index.references[name]?.sha256;
  if (!/^[0-9a-f]{64}$/.test(sha256)) throw new Error(asset + ": missing or invalid reference lock");
  const local = join(root, assets, name);
  const cache = join(root, ".evani", "tmp", "reference-fixtures", sha256);
  const source = [local, staged, cache].find(f => f && existsSync(f));
  let bytes;
  if (source) {
    bytes = readFileSync(source);
  } else {
    const response = await fetch(index.source + "/" + asset + "/photoreal/reference", { signal: AbortSignal.timeout(30000) });
    if (!response.ok) throw new Error(asset + ": Commons returned " + response.status);
    bytes = Buffer.from(await response.arrayBuffer());
  }
  if (createHash("sha256").update(bytes).digest("hex") !== sha256) throw new Error(asset + ": reference differs from the published lock");
  if (!source) {
    mkdirSync(dirname(cache), { recursive: true });
    writeFileSync(cache, bytes);
  }
  return bytes;
}

export async function referenceFixture(manifests, extra = []) {
  const scratch = mkdtempSync(join(tmpdir(), "evani-references-"));
  after(() => rmSync(scratch, { recursive: true, force: true }));
  const files = new Map(extra.map(asset => [asset, null]));
  const copy = rel => cpSync(join(root, rel), join(scratch, rel), { recursive: true });
  for (const dir of ["catalog/procedural", "tools/evani-commons-tab", "tools/studio/commons-tab-test"]) copy(dir);
  for (const manifest of manifests) {
    copy(dirname(manifest));
    const { targets, fix } = load(manifest);
    for (const [asset, row] of Object.entries(targets || fix)) {
      files.set(asset, row.staged && join(root, dirname(manifest), row.staged));
    }
  }
  const dest = join(scratch, assets, "proc-refs");
  mkdirSync(dest, { recursive: true });
  for (const [asset, staged] of files) {
    if (!/^[a-z0-9-]+$/.test(asset)) throw new Error("Invalid reference name");
    writeFileSync(join(dest, asset + ".jpg"), await picture(asset, staged));
  }
  return scratch;
}
