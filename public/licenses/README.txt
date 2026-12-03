Third-party notices for OpenVM

v86: BSD-2-Clause, v86.txt. Includes SoftFloat (softfloat.txt), Zstandard (zstd.txt), and QEMU-derived floppy code (v86-qemu-mit.txt).
SeaBIOS and SeaVGABIOS: LGPL-3.0, incorporating GPL-3.0; see seabios-lgpl.txt and seabios-gpl.txt. The unmodified firmware was taken from copy/v86 commit 3d290f2fcdde31e41a70374fc87fc6ba19bc6849. Corresponding source: https://github.com/coreboot/seabios/tree/rel-1.16.2 . Build recipe and configuration are included here (seabios-build.sh, seabios.config).
Geist font: SIL Open Font License 1.1, geist.txt.
Damn Small Linux: separately licensed collection. Guest license notices remain in the ISO. See https://www.damnsmalllinux.org/ and the project's README for image and source attribution. Original applications have not been relicensed by OpenVM. OpenVM's guest modifications replace a wallpaper, a background color and a startup-browser invocation, and reduce the boot menu timeout. The complete patch logic is in scripts/customize-dsl.mjs and scripts/setup-vm-assets.mjs.
