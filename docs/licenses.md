# Licenses and attribution

OpenVM's application code is [MIT licensed](../LICENSE). This does not relicense the guest operating system, emulator, firmware, fonts, or other dependencies.

| Component | Source and license |
| --- | --- |
| v86 | [copy/v86](https://github.com/copy/v86), BSD-2-Clause; [notice](../public/licenses/v86.txt) |
| SoftFloat | Included by v86; [BSD-style notice](../public/licenses/softfloat.txt) |
| Zstandard | Included by v86; [BSD notice](../public/licenses/zstd.txt) |
| QEMU-derived floppy code | Included by v86; [MIT notice](../public/licenses/v86-qemu-mit.txt) |
| SeaBIOS / SeaVGABIOS | [SeaBIOS 1.16.2](https://github.com/coreboot/seabios/tree/rel-1.16.2), [LGPL-3.0](../public/licenses/seabios-lgpl.txt), incorporating [GPL-3.0](../public/licenses/seabios-gpl.txt) |
| Damn Small Linux | [DSL project](https://www.damnsmalllinux.org/); a collection of separately licensed packages, including Linux and GNU software |
| Geist | [SIL Open Font License 1.1](../public/licenses/geist.txt) |
| React | MIT |
| Lucide | ISC |

The original guest image is hosted at [the upstream v86 image server](https://i.copy.sh/dsl-4.11.rc2.iso). Guest package notices remain inside the image. Consult those notices and [DSL source resources](https://www.damnsmalllinux.org/wiki/) when redistributing it.

The pinned firmware's [upstream build recipe](../public/licenses/seabios-build.sh) and [configuration](../public/licenses/seabios.config) are included with the notices. Full application and image provenance is recorded in the [development guide](development.md) and `scripts/vm-assets.lock.json`.

## OpenVM wallpaper

The wallpaper was created with the built-in Imagegen tool for this project:

- [Original PNG](../assets/openvm-wallpaper.png)
- [1024 × 768 guest JPEG](../assets/openvm-wallpaper.jpg)
- [Exact generation prompt](../assets/openvm-wallpaper.prompt.txt)

Setup installs the JPEG inside the real guest filesystem. It is not a React overlay.
