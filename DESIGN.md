# OpenVM visual system
The user's explicit Linear/Vercel reference and confirmed dark default take priority over concept exploration. The interface uses a restrained developer-tool language: graphite surfaces, fine neutral rules, large quiet headings, dense but legible controls. The guest retains its original DSL appearance.

Tokens: background #101113, surface #17181b, raised #202226, border #303236, text #f4f4f5, secondary #a9acb3. Light: background #fafafa, surface #ffffff, raised #f0f1f3, border #d9dce0, text #17181b, secondary #5b616c. Status green #68c49b only denotes actual active execution. Font: locally served Geist; fallback sans-serif. Data uses monospace/tabular numerals. Border radius: 12px panel, 6px controls. Spacing: 4,8,12,16,24,32,48,72.

Homepage: compact navigation; centered exact brief headline and description; primary launch jumps to the VM configuration form; one OS choice, segmented memory, session name, launch. Below the form, a three-column specification strip explains local execution and disposal. No simulated guest imagery.
Workspace: full viewport, compact toolbar, black display stage, native v86 screen, small status/footer bar. Fit and native modes preserve aspect ratio. Loading overlay only covers the stage while assets initialize. Once hardware starts, all boot output stays visible. State labels distinguish hardware execution and graphical video from desktop readiness.

Responsive: configuration stacks below 640px; toolbar wraps, retains every action; the screen fits available width and height. Visible focus indicators, reduced-motion support, 44px touch controls and adequate contrast.

## Native Rust app
The native app inherits the dark neutral palette and restrained control language. egui renders the control interface; actual Ubuntu Xfce frames appear in a dedicated desktop view. Real measured memory values are separate from capacity and target. Preparing, booting, ready and error states remain distinct. Do not replace guest windows or applications with custom UI.

## VirtualBox-inspired manager (December 8, 2026)
The user requested VirtualBox as the native layout reference. The app now uses a persistent computer list, icon action toolbar, machine details, a requested-frame preview, and Details/Console/System/Memory tabs. Show desktop opens the actual Ubuntu view; it never generates substitute guest windows. The source reference is Oracle's VirtualBox Manager documentation: https://docs.oracle.com/en/virtualization/virtualbox/7.0/user/Introduction.html . The dark OpenVM palette and cube mark remain its own identity. No image-generation reference screen is required for these functional native controls.

The native manager now uses a top computer selector instead of a sidebar. Rounded 16px content surfaces and 10px controls soften the native shell. Light and dark appearances share geometry, with dark as the first-launch default and the choice persisted locally. The macOS icon matches the in-app blue cube mark.
