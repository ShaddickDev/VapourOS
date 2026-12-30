# VapourOS Theme Plan (Pure Blood · OKLCH / AgX)

One living scene from boot to desktop, defined in [`packages/vapour-render/themes.blood`](../packages/vapour-render/themes.blood) and rendered without visual breaks across the compositor, lock screen, and shell.

## 1. Canonical Theme Naming

### Four Standard Themes (Shown in Picker)
| Theme | ID | Visual Archetype | Palette & Character | Voice-Reactive |
| --- | --- | --- | --- | --- |
| **Stardust** | `stardust` | Galaxy / NASA 4K (`ARCHETYPE_GALAXY`) | Deep cosmic night (`L=0.115`), violet starlight accent (`H=275°`), JWST FITS 4.0 / OpenEXR plates | No |
| **Mosslight** | `mosslight` | Organic (`ARCHETYPE_ORGANIC`) | Dark forest slate (`L=0.120`), aurora-green ribbons (`H=152°`), simplex domain warp | **Yes** |
| **Lilywater** | `lilywater` | Monet (`ARCHETYPE_MONET`) | Crisp daylight canvas (`L=0.955`), deep slate ink (`L=0.240`), impressionist water-lily brushwork (Kuwahara) | No |
| **Stormglow** | `stormglow` | Turner (`ARCHETYPE_TURNER`) | Indigo sea night (`L=0.135`), warm amber horizon glow (`H=42°`), Bruneton & Neyret atmospheric scattering | No |

### Two Credit-Only Surprise Themes (`listed_in_picker = false`)
Hidden from the standard picker and discovered only in the VapourOS credits:
| Theme | ID | Visual Archetype | Palette & Character | Voice-Reactive |
| --- | --- | --- | --- | --- |
| **Oxide** | `oxide` | Organic (`ARCHETYPE_ORGANIC`) | Active Mars dunes (Nili Patera), iron-oxide dark canvas (`L=0.130`), terracotta highlight (`H=36°`) | No |
| **Heartbeat** | `heartbeat` | Galaxy (`ARCHETYPE_GALAXY`) | Dedicated to Blood — Cone Nebula arterial crimson ribbons (`H=22°`), deep obsidian canvas (`L=0.110`) | **Yes** |

*Design rule:* no soft, featureless fog ovals. Scenes use fine ribbons, shafts of light, textured brush hairs, and sharp atmospheric horizons.

## 2. Legibility & OKLCH / AgX Guardrails
Enforced by `vapour_render.meets_oklch_legibility`:
- **Dark themes:** canvas $L \le 0.15$, body text $L \ge 0.85$.
- **Light themes (`Lilywater`):** canvas $L \ge 0.94$, body text $L \le 0.30$ and chroma $C \le 0.05$.
- **Accent discipline:** avoid the mid-lightness trap ($L \in [0.55, 0.65]$) on dynamic interactive chips.
- **Clear-glass chrome:** confined to shell surfaces (bar, dock, popovers) with a $\ge 35\%$ dark scrim over bright plates so worst-pixel WCAG 2.2 AA contrast ($\ge 4.5:1$ text, $\ge 3:1$ UI) always holds.
- **Tone mapping:** AgX view transforms (`Base`, `Golden`, `Punchy`) ahead of Wayland `color-management-v1`.

## 3. Five-State OLED & Power Governor
- **Active (AC):** $60\text{--}120\text{ Hz}$ full living scene (`100%` luminance).
- **Dim / Battery Eco:** $15\text{--}30\text{ Hz}$ (`70%` luminance).
- **Pixel Shift:** subtle static-chrome micro-shift (`65%` luminance).
- **Low-Hz Idle / Lock:** $1\text{--}5\text{ Hz}$ (`35%` luminance) or static baked plate under thermal throttle / Reduce Motion.
- **Fullscreen Game / Direct Scanout:** $0\text{ Hz}$ background shader pause (`OLED_ACTIVE` pass-through so games keep 100% GPU headroom).

## 4. Live Theme Bundles (Constellations TOML Format)
User and community themes ship as declarative TOML bundles (no executable code; custom animated applets stay in sandboxed `packages/applets-wasm/` with `allow_ffi: false`):
- `theme.toml`: `id`, `archetype`, `canvas_oklch`, `text_oklch`, `accent_oklch`, `scrim_percent`, `voice_reactive`, optional `.cube` LUT and FITS/EXR plate reference.
- Live-reloaded atomically on save with instant rollback if `meets_oklch_legibility` fails.

## 5. Blood-Drawn Stage Loop
`vapour-stage` walks one theme through firmware, unlock, services, and desktop. The stage theme id and the background theme id are the same value, including the theme carried by the boot handoff. Plymouth is not used. A fullscreen game sets the background rate to 0 Hz. Early stages draw at 30 Hz. The desktop draws at 60 Hz until the OLED governor takes over in the shell.
