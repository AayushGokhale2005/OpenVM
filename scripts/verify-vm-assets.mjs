import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
const root = new URL("../public", import.meta.url);
const manifest = JSON.parse(
  await readFile(new URL("./vm/manifest.json", root.href + "/"), "utf8"),
);
for (const asset of Object.values(manifest).flat()) {
  const bytes = await readFile(new URL("." + asset.url, root.href + "/"));
  if (
    bytes.length !== asset.bytes ||
    createHash("sha256").update(bytes).digest("hex") !== asset.sha256
  )
    throw Error("Asset verification failed: " + asset.url);
}
console.log("Every served asset matches its manifest.");
