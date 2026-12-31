# VapourOS Theme Plan (Pure Blood · OKLCH / AgX)

One living scene from boot to desktop, defined in [`packages/vapour-render/themes.blood`](../packages/vapour-render/themes.blood) and rendered across the compositor and shell. The session window draws the shipped plates and the boot, shutdown, and restart cinematics. Super+L covers the session with the plate. A PIN is not checked.

## 1. Canonical Theme Naming

### Four Standard Themes (Shown in Picker)
| Theme | ID | Visual Archetype | Palette & Character | Voice-Reactive |
| --- | --- | --- | --- | --- |
| **Stardust** | `stardust` | Galaxy (`ARCHETYPE_GALAXY`) | Webb NIRCam Cosmic Cliffs. Night `L=0.115`, violet accent `H=275°`. Speech moves AgX from Base to Punchy | **Flare** |
| **Mosslight** | `mosslight` | Organic (`ARCHETYPE_ORGANIC`) | A moss forest. Slate `L=0.120`, aurora accent `H=152°`. Speech lifts the canopy warp | **Canopy** |
| **Lilywater** | `lilywater` | Monet (`ARCHETYPE_MONET`) | Water Lilies, 1906. Daylight canvas `L=0.955`, ink `L=0.240`. Speech is a pale ripple on the brush | **Ripple** |
| **Stormglow** | `stormglow` | Turner (`ARCHETYPE_TURNER`) | A NOAA storm. Indigo `L=0.135`, amber horizon `H=42°`. Speech drives that horizon | **Squall** |

### Credit Theme (`listed_in_picker = false`)
Heartbeat stays out of the picker. Oxide was the Rust credit theme, and Rust is not a language of this tree.
| Theme | ID | Visual Archetype | Palette & Character | Voice-Reactive |
| --- | --- | --- | --- | --- |
| **Heartbeat** | `heartbeat` | Galaxy (`ARCHETYPE_GALAXY`) | Blood credit. Canvas `L=0.110`, crimson accent `H=22°`. Speech is a pulse, not a landscape pan | **Pulse** |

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
