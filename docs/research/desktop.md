# Desktop research: toolkit, and what was merged

Read on 28 December 2026.

## The toolkit

Versions are from the crates.io index. The rest is from each project's repository.

| | Slint | Iced | libcosmic | GPUI | Vello with Parley |
| --- | --- | --- | --- | --- | --- |
| Version | 1.19.1 | 0.14.0 | Git only here | 0.3.0 | 0.12.1 and 0.14.0 |
| Own description | "stable 1.x API" | "currently experimental software" | Built on Iced, used by COSMIC | Before 1.0 | Drawing and text, no widgets |
| Screen readers | AccessKit, built in | None found in the source | "Experimental" | Not checked | None by itself |
| Layer shell | **No** | No | Yes | Not checked | No |
| Mixed-direction text | Yes | Some | Some | Not checked | Yes |
| Mirrored layouts | **None found** | None found | Not checked | Not checked | No |
| Change without a build | Yes, `slint-interpreter` | No | No | No | No |
| Licence | GPL-3.0, royalty-free or commercial | MIT | MPL-2.0 | Check before use | Apache-2.0 or MIT |

**Slint is chosen.** Qt and GTK are older and larger, but they are C++ and C, which this project does not write or build on for its own shell.

### Slint's licence

- Its [FAQ](https://github.com/slint-ui/slint/blob/master/FAQ.md) says that our own files can stay MIT under any of its licences, and that a product using the GPL option is GPL as a whole.
- The royalty-free licence needs a visible credit and forbids programs that expose Slint's API. A desktop built to be changed by its users could cross that line, so the GPL option is safer.
- `layer-shika` joins Slint to layer shell, but is AGPL-3.0. Do not use or copy it.

### What we must build

`vapour-ui`: Slint's `Platform` and `WindowAdapter` on `smithay-client-toolkit` 0.21. Slint's AccessKit connection sits partly in its `winit` backend, so our platform has to make that connection itself.

## The *Rust + Blood Edition* document

The owner supplied this second plan on 28 December 2026. It covers the desktop in depth, but not games, anti-cheat, Secure Boot, disk encryption, the kernel, the installer or the firewall. So parts of it were merged and this repository's plan stayed the base.

| Taken | Where |
| --- | --- |
| Display handling, scale from real size, profiles, 15-second return | Appendix Z |
| USB creator with reading back and strict choice of disk | Appendix Z |
| Four living scenes, power states, OLED care | Appendix Y |
| Worst-pixel contrast, glass for chrome only, five looks | Appendix Y |
| Agents read structure instead of screenshots | Appendix T |
| Ban on old languages in our own code | Appendix W |
| Video walls, deep-space pictures, shared canvas, sound, workbench, overlay | Stage 14, as extras |

| Changed or left out | Why |
| --- | --- |
| Nix, read-only root image, `greetd` | The base is Arch, and there is no greeter |
| A `wgpu` renderer for the compositor | Smithay has none. `wgpu` is used in `vapour-scene` only |
| HDR and tearing in the first phase | Smithay lacks both, so they come last in stage 7 |
| Shaders written in Rust with a nightly compiler | Nothing built with nightly ships. WGSL instead |
| GPUI and `egui` as further toolkits | One toolkit |
| Agents always seeing the whole desktop | Context is given only when asked, as appendix X says |
| Copying the running system to a stick | It would copy keys and identity |
| A developer option to write to internal disks | Too dangerous for what it gives |
| Fixed table of AI models | Models are chosen by measuring them |

**Checked against their sources:** the Blood 0.0.25 hashes, and the versions of Slint, Vello, Iced, GPUI, `wgpu`, `rmcp`, `atspi`, `exr` and `kbvm`. `mistralrs` is 0.8.1 on crates.io, where the document says 0.9.5. Its other versions, dates and speeds were **not** checked.
