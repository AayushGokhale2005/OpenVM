import { inflateSync, deflateSync } from "node:zlib";
import { readFile } from "node:fs/promises";
// Minimal ISO9660 reader. These pinned images use exact ASCII file identifiers.
function record(image, path) {
  const pvd = 16 * 2048;
  if (image.toString("ascii", pvd + 1, pvd + 6) !== "CD001")
    throw Error("Expected ISO9660 image");
  let current = {
    offset: pvd + 156,
    extent: image.readUInt32LE(pvd + 158),
    size: image.readUInt32LE(pvd + 166),
  };
  for (const name of path.split("/").filter(Boolean)) {
    let found;
    const end = current.extent * 2048 + current.size;
    for (let pos = current.extent * 2048; pos < end; ) {
      const length = image[pos];
      if (!length) {
        pos = Math.ceil((pos + 1) / 2048) * 2048;
        continue;
      }
      const file = image
        .toString("ascii", pos + 33, pos + 33 + image[pos + 32])
        .replace(/;1$/, "")
        .replace(/\.$/, "");
      if (file.toLowerCase() === name.toLowerCase()) {
        found = {
          offset: pos,
          extent: image.readUInt32LE(pos + 2),
          size: image.readUInt32LE(pos + 10),
        };
        break;
      }
      pos += length;
    }
    if (!found) throw Error(`Missing pinned ISO file: ${path}`);
    current = found;
  }
  return current;
}
function get(image, path) {
  const r = record(image, path);
  return image.subarray(r.extent * 2048, r.extent * 2048 + r.size);
}
function replace(image, path, content) {
  const r = record(image, path);
  const capacity = Math.ceil(r.size / 2048) * 2048;
  if (content.length > capacity)
    throw Error(`Replacement exceeds original ISO allocation: ${path}`);
  image.fill(0, r.extent * 2048, r.extent * 2048 + capacity);
  content.copy(image, r.extent * 2048);
  image.writeUInt32LE(content.length, r.offset + 10);
  image.writeUInt32BE(content.length, r.offset + 14);
}
export async function customizeDSL(source) {
  const image = Buffer.from(source);
  const compressed = get(image, "/KNOPPIX/KNOPPIX");
  const blockSize = compressed.readUInt32BE(128),
    count = compressed.readUInt32BE(132);
  if (blockSize !== 65536 || count !== 1959)
    throw Error("Unexpected pinned DSL cloop layout");
  const blocks = [];
  for (let i = 0; i < count; i++) {
    const a = Number(compressed.readBigUInt64BE(136 + i * 8)),
      b = Number(compressed.readBigUInt64BE(144 + i * 8));
    blocks.push(inflateSync(compressed.subarray(a, b)));
  }
  const root = Buffer.concat(blocks);
  const wallpaper = await readFile(
    new URL("../assets/openvm-wallpaper.jpg", import.meta.url),
  );
  replace(root, "/opt/.backgrounds/Maintenance_by_bigg16_small.jpg", wallpaper);
  const startup = get(root, "/etc/skel/.jwm.inc")
    .toString()
    .replace("#784A32", "#101113");
  replace(root, "/etc/skel/.jwm.inc", Buffer.from(startup));
  // Keep the first launch clear so the actual guest wallpaper is visible.
  const xinit = get(root, "/etc/skel/.xinitrc")
    .toString()
    .replace(
      "  dillo /usr/share/doc/dsl/getting_started.html &>/dev/null &",
      "  # OpenVM: open the guest help browser from its desktop icon.",
    );
  // The comment must stay inside the original file allocation.
  replace(root, "/etc/skel/.xinitrc", Buffer.from(xinit));
  const encoded = [];
  const header = Buffer.alloc(136 + (count + 1) * 8);
  compressed.copy(header, 0, 0, 136);
  let offset = header.length;
  for (let i = 0; i < count; i++) {
    header.writeBigUInt64BE(BigInt(offset), 136 + i * 8);
    const raw = root.subarray(i * blockSize, (i + 1) * blockSize);
    const from = Number(compressed.readBigUInt64BE(136 + i * 8)),
      to = Number(compressed.readBigUInt64BE(144 + i * 8));
    const block = raw.equals(blocks[i])
      ? compressed.subarray(from, to)
      : deflateSync(raw, { level: 9 });
    encoded.push(block);
    offset += block.length;
  }
  header.writeBigUInt64BE(BigInt(offset), 136 + count * 8);
  replace(image, "/KNOPPIX/KNOPPIX", Buffer.concat([header, ...encoded]));
  return image;
}
