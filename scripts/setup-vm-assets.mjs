import { readFile, writeFile, mkdir } from "node:fs/promises";
import { createHash } from "node:crypto";
import { customizeDSL } from "./customize-dsl.mjs";
const root = new URL("../", import.meta.url);
const lockURL = new URL("scripts/vm-assets.lock.json", root);
const update = process.argv.includes("--update-lock");
let lock = update ? {} : JSON.parse(await readFile(lockURL, "utf8"));
const sha = (b) => createHash("sha256").update(b).digest("hex");
const commit = "3d290f2fcdde31e41a70374fc87fc6ba19bc6849";
const sources = [
  ["emulator/libv86.js", "node_modules/v86/build/libv86.js"],
  ["emulator/v86.wasm", "node_modules/v86/build/v86.wasm"],
  [
    "bios/seabios.bin",
    `https://raw.githubusercontent.com/copy/v86/${commit}/bios/seabios.bin`,
  ],
  [
    "bios/vgabios.bin",
    `https://raw.githubusercontent.com/copy/v86/${commit}/bios/vgabios.bin`,
  ],
  ["images/dsl-4.11.rc2.iso", "https://i.copy.sh/dsl-4.11.rc2.iso"],
];
const manifest = {};
for (const [path, source] of sources) {
  console.log(`Preparing ${path}`);
  let bytes;
  if (!update && lock[path]) {
    try {
      const cached = await readFile(new URL("public/vm/" + path, root));
      if (sha(cached) === lock[path].sha256) bytes = cached;
    } catch {}
  }
  if (!bytes) {
    if (source.startsWith("https:")) {
      const response = await fetch(source);
      if (!response.ok) throw Error(`${source}: HTTP ${response.status}`);
      bytes = Buffer.from(await response.arrayBuffer());
    } else bytes = await readFile(new URL(source, root));
  }
  const digest = sha(bytes);
  if (!update && digest !== lock[path]?.sha256)
    throw Error(
      `Integrity mismatch: ${path}. Refusing changed upstream assets.`,
    );
  lock[path] = { source, sha256: digest, bytes: bytes.length };
  await mkdir(new URL("public/vm/" + path.split("/")[0] + "/", root), {
    recursive: true,
  });
  if (path.endsWith(".iso")) {
    // Same-length ISOLINUX edits preserve ISO extents: 1s boot timeout. Guest DHCP stays enabled for internet access.
    // This is still the original DSL filesystem and desktop, not a custom distribution.
    bytes = await customizeDSL(bytes);
    const from = Buffer.from("TIMEOUT 300");
    const at = bytes.indexOf(from);
    if (at < 0) throw Error("Expected DSL boot configuration is missing");
    bytes.write("TIMEOUT 010", at, "ascii");
    const chunks = [];
    for (let i = 0; i < bytes.length; i += 16 * 1024 * 1024) {
      const data = bytes.subarray(i, i + 16 * 1024 * 1024);
      const part = `${path}.part${chunks.length}`;
      await writeFile(new URL("public/vm/" + part, root), data);
      chunks.push({
        url: "/vm/" + part + "?sha256=" + sha(data),
        sha256: sha(data),
        bytes: data.length,
      });
    }
    manifest.iso = chunks;
  } else {
    await writeFile(new URL("public/vm/" + path, root), bytes);
    manifest[path] = {
      url: "/vm/" + path + "?sha256=" + digest,
      sha256: digest,
      bytes: bytes.length,
    };
  }
}
if (update) await writeFile(lockURL, JSON.stringify(lock, null, 2) + "\n");
await writeFile(
  new URL("public/vm/manifest.json", root),
  JSON.stringify(manifest, null, 2) + "\n",
);
console.log("All VM assets verified and ready.");
