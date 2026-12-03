# OpenVM
<!-- impeccable:product-schema: 1 -->
## Platform
web
## Product
A real, temporary graphical Linux virtual machine executed inside a desktop browser with v86 WebAssembly.
## Audience and use
People exploring Linux without installing software or creating an account. Primary task: configure RAM, launch, interact, discard.
## Stack
React, TypeScript, Vite, npm, Tailwind CSS, Lucide React, v86, native HTML canvas. Static hosting on Cloudflare Pages.
## Capabilities and constraints
DSL 4.11 RC2 is the only supported image. No authentication, persistence, app backend or remote compute. User subsequently requested internet connectivity: traffic uses a configurable Wisp relay while execution remains local. 128/256/512 MB RAM; 16 MB video RAM. Authentic guest framebuffer and boot output. Future distributions extend the OS registry.
## Brand commitments
Minimal Linear/Vercel-inspired interface, neutral palette, compact controls. Dark is the confirmed default. Light mode is also required.
## Evidence
The user supplied a detailed implementation brief. Upstream v86's DSL configuration supplies the image reference. Cold boot observed around 30–90 seconds. User requested a generated OpenVM wallpaper inside the guest.
## Product principles
Real guest output; truthful progress; local execution; disposable sessions; focus on the guest.
