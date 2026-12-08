---
name: OpenVM native workspace
description: Precision, performance, and control for disposable Ubuntu computers.
colors:
  canvas: "#101113"
  surface: "#1c1e23"
  border: "#303238"
  text: "#eeeff2"
  secondary: "#a5aab6"
  accent: "#c0d1ff"
  success: "#69c99b"
  selection: "#304667"
  brand-cube: "#99c0ff"
  light-canvas: "#eef1f6"
  light-surface: "#ffffff"
  light-border: "#d5d8df"
  light-text: "#1a222e"
  light-secondary: "#4f5c6f"
  light-accent: "#2c4e99"
  light-success: "#167248"
  light-selection: "#d9e7fb"
typography:
  heading:
    fontFamily: "SF Pro, Inter, sans-serif"
    fontSize: "23px"
  title:
    fontFamily: "SF Pro, Inter, sans-serif"
    fontSize: "20px"
  section:
    fontFamily: "SF Pro, Inter, sans-serif"
    fontSize: "15px"
  body:
    fontFamily: "SF Pro, Inter, sans-serif"
    fontSize: "13px"
  button:
    fontFamily: "SF Pro, Inter, sans-serif"
    fontSize: "12px"
  label:
    fontFamily: "SF Pro, Inter, sans-serif"
    fontSize: "11px"
  code:
    fontFamily: "JetBrains Mono, monospace"
    fontSize: "12px"
rounded:
  control: "6px"
  surface: "8px"
  window: "10px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
  workspace: "24px"
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.canvas}"
    typography: "{typography.button}"
    rounded: "{rounded.control}"
    padding: "6px 12px"
  surface:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.surface}"
    padding: "16px"
  workspace-toolbar:
    backgroundColor: "{colors.canvas}"
    typography: "{typography.button}"
    height: "48px"
    padding: "8px 16px"
  live-status:
    backgroundColor: "{colors.canvas}"
    typography: "{typography.label}"
    height: "24px"
    padding: "4px 16px"
---

# Design System: OpenVM

## Overview

**Creative North Star: "Precision, performance, and control"**

OpenVM is a compact native developer workspace. The user's supplied Linear, Raycast, Ghostty, and OrbStack references establish neutral graphite surfaces, concise actions, quiet rules, and useful density. The Rust application should feel as lightweight as the local computers it manages.

The native system below replaces the earlier oversized manager treatment. It preserves the cube identity, dark first-launch default, saved light appearance, and the user's decision to omit a sidebar. The legacy React/v86 demo has a separate visual contract documented below; its typography and layout do not govern the Rust app.

**Key Characteristics:**
- Compact navigation and contextual computer actions.
- Neutral surfaces, restrained blue accents, and minimal shadows.
- Real guest frames, measured resources, and request-based activity.
- Separate computer, agent, activity, and settings workspaces.

Source of truth: `native/openvm-desktop/src/main.rs`, particularly `theme_palette`, `configure_themes`, `surface`, and `install_fonts`. Runtime data comes from the authenticated local service; the illustrative values in reference screens are not product data.

## Colors

### Primary

The pale blue accent identifies the primary action and memory trace. The darker light-theme accent maintains the same role on pale surfaces. Selection has its own subdued fill rather than tinting every container blue.

The cube mark retains its original blue in both appearances and matches the packaged application icon. It is an identity asset, not a general surface color.

### Neutral

Graphite canvas and slightly lighter surfaces establish hierarchy. Thin neutral borders distinguish cards and dividers. Primary text and secondary text have separate contrast roles. Light mode uses a pale gray canvas, white surfaces, dark text, and darker secondary text.

Green marks a reported running computer or an online engine. Paused, starting, and unavailable states remain visually distinct through text; a green dot is not proof of an active Codex connection.

**The Measured State Rule.** Never copy sample metrics or connection claims from a reference screen into a live workspace.

## Typography

The app loads macOS SF Pro from the installed system font when available, with bundled Inter as its proportional fallback. Other supported platforms use Inter. JetBrains Mono is bundled for terminal output, command entry, compact resource values, and chart annotations. Font licenses are stored in `assets/fonts/`.

Page headings are restrained and strong, with smaller panel titles and section headings. Body text stays compact; labels and live status are smaller. Numeric sizes are defined in the frontmatter. The OpenVM wordmark is a strong native label (16px). Key metric values use a compact strong treatment (18px), not oversized display typography.

Avoid long technical paragraphs on Overview. Detailed system and memory explanations belong in Configuration, Resources, and Settings.

## Layout

### Native workspace

A fixed compact toolbar sits beneath the operating system's window chrome. Its top-level destinations are Overview, Computers, AI agents, Activity, and Settings. There is no sidebar. A compact live status strip reports engine availability, computer count, and the latest operation; longer failures have a dismissible message in the content area.

The workspace has a consistent content inset. Surfaces use the shared inset, with tighter metrics and computer rows and a slightly more spacious creation panel. Shared item spacing follows the documented scale; compact controls use shorter vertical padding.

Overview contains a computer creation/opening panel, a dedicated Codex integration row, and a small status summary. Existing computers appear as actionable rows. Empty workspaces do not show large disabled desktop or discard actions.

Computers uses a selector followed by contextual Pause/Resume, Discard, and New computer actions. Desktop, Terminal, Activity, Resources, and Configuration are peer tabs. The guest desktop occupies the available space with its original aspect ratio preserved; a separate native guest window remains available. The creation form scrolls when the supported window height is constrained.

Resources displays measured host residency, request-driven frame delivery, active operations, a recent memory trace, and allocation details. Detailed configuration and system information stay out of the Overview hero. AI agents owns skill installation and describes available guest access without presenting installation as a verified live Codex connection. Appearance is a single choice in Settings, saved locally.

The primary native window starts at 1120×780 and supports a minimum of 850×620. The separate guest window starts at 1080×780 with a minimum of 700×500. These are desktop bounds, not mobile web breakpoints.

### Legacy browser demo — separate contract

The retained React/v86 application is not the Rust Ubuntu workspace. Its established palette remains: dark background `#101113`, surface `#17181b`, raised `#202226`, border `#303236`, text `#f4f4f5`, and secondary `#a9acb3`. Its light palette remains background `#fafafa`, surface white, raised `#f0f1f3`, border `#d9dce0`, text `#17181b`, and secondary `#5b616c`. It uses locally served Geist, monospace data, 12px panels, and 6px controls.

Its homepage retains compact navigation, the centered brief headline, a VM configuration form, one OS choice, memory selection, session name, and the specification strip. Its workspace retains a compact toolbar, black display stage, actual v86 output, fit/native modes, and a small footer. Configuration stacks below 640px; the toolbar wraps and retains its actions. The guest keeps its DSL appearance. Loading overlays must not hide real boot output after hardware starts. Preserve visible focus, reduced-motion support, and the browser demo's touch affordances. Do not apply this legacy structure to the native app.

## Elevation & Depth

Hierarchy comes from surface contrast and fine borders. Native egui windows have no authored drop shadow. Do not add broad glows or decorative shadow stacks. Ordinary control hover, press, and focus feedback uses egui's state styling, with a short transition duration (160ms).

## Shapes

Controls, surfaces, menus, and egui windows use the modest radius scale in the frontmatter. Shared surfaces have a thin border (1px). Avoid the prior oversized rounded outer container. The native operating system owns the outer window silhouette and window controls.

Outline computer and terminal icons use consistent fine strokes (1.4px) with an approximately 18px drawn body inside a 24px allocation. The cube geometry is authored vector artwork and is shared in identity with the application icon.

## Components

### Buttons and inputs

Primary actions use the accent fill and contrasting canvas-colored text. Secondary actions use compact egui controls; hover, active, disabled, and keyboard focus remain visible. Inputs use the same compact corner treatment and proportional typography, except commands and output use the monospace family. Destructive actions are contextual and use a restrained red treatment.

### Navigation

Top navigation uses compact selectable labels. A selected destination has a muted selection fill. Keyboard shortcuts provide New computer and top-level navigation; the app must preserve meaningful focus feedback and standard native window controls.

### Surfaces and metrics

Shared surfaces group actual tasks or state rather than decorating every line. The creation panel, agent integration row, computer rows, and measured resource cards use the same border and radius vocabulary. Do not turn every technical specification into a homepage card.

### Desktop and terminal

The display is an actual Ubuntu X11 capture. Pointer coordinates map to the guest image; text and key controls send real input. Frames update after requested input or explicit refresh, not from a decorative animation. Terminal execution shares the same guest filesystem. Booting, desktop setup, paused, and failure states have distinct, actionable copy.

### Agent integration, activity, and resources

Connect installs the managed local Codex skill. Installed status describes that setup only. Access descriptions cover guest desktop interaction, shell execution, and filesystem access through the shell.

Activity lists completed authenticated service requests with their real completion time and duration. It does not invent a transcript, ongoing agent session, or permissions UI. The memory trace uses observed QEMU resident-memory values and labels its measurement window. Configured capacity, balloon target, guest memory, host RSS, and RAM-file disk allocation remain separate.

## Do's and Don'ts

### Do:
- **Do** keep navigation and live status compact and leave the guest desktop room to work.
- **Do** use the native radius and spacing scales across both appearances.
- **Do** keep computer actions contextual and configuration details in their own panels.
- **Do** label installed skills, measured resources, and connection states precisely.
- **Do** preserve actual guest frames, native window controls, and keyboard focus.

### Don't:
- **Don't** reintroduce the sidebar or appearance buttons in the header.
- **Don't** use gradients, glass, neon glows, oversized headings, or decorative empty containers.
- **Don't** replace guest applications with painted UI or copy illustrative telemetry into live metrics.
- **Don't** present Codex skill installation as a verified live agent connection.
- **Don't** apply the legacy browser layout or Geist typography to the Rust application.
