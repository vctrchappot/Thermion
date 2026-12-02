# Thermion design system

Dark, quiet, instrument-like. Surfaces are neutral, numbers are monospaced, and
colour appears only when it says something about heat or pressure.

Tokens live in [`src/index.css`](../src/index.css); components in
[`src/components`](../src/components).

## Where it comes from

Eight reference shots (SaaS analytics dashboards and two observability widgets)
were reduced to the traits they share:

| Seen in the references | In Thermion |
| --- | --- |
| Card as a dark shell with an inset data surface (latency budget, tool-call graph, ticket dashboard) | `Panel`: header on the shell, content in a `well` |
| Radial and linear segmented ticks (revenue dial, latency ring, task progress) | `TickGauge`, `TickBar` |
| Monospaced figures and metadata (observability widgets) | Geist Mono for every number, device name and subtitle |
| Icon in a dashed square beside title and subtitle | Panel headers and the titlebar mark |
| One mint accent on otherwise grey data | `--color-ok`, shared with "normal" status |
| Hairline and dashed dividers rather than boxes inside boxes | `Readout` rows, stat strips, chart gridlines |
| Segmented control with a filled active item | `Segmented` |
| Small tinted status tags with a dot | `Chip`, `StatusChip` |
| Bordered list rows with a value tag on the right | Drive rows |
| Compact floating tooltip over an area chart | `Sparkline` hover |

Left out on purpose: the sidebars (the dashboard is the only page, and the width
is better spent on data), greetings, avatars and promo cards.

## Colour

| Token | Value | Use |
| --- | --- | --- |
| `canvas` | `#09090b` | Window background |
| `shell` | `#0f0f11` | Panel, drawer, drive row |
| `well` | `#161619` | Inset data surface |
| `raised` | `#212125` | Active segment, tooltip, button |
| `line-soft` / `line` / `line-strong` | `#202023` / `#27272a` / `#3f3f46` | Borders, dividers, dashed tiles |
| `ink` / `ink-2` / `ink-3` | `#fafafa` / `#a1a1aa` / `#787881` | Values / labels / metadata |
| `tick` | `#34343a` | Unlit ticks |
| `ok` | `#3ee6a0` | Normal |
| `warm` | `#fbbf24` | Within 15 °C of the alert limit |
| `hot` | `#fb7185` | At or above the limit |

Rules:

- Status colours are never decoration. If it is not temperature or pressure, it
  is grey. VRAM, capacity and thread load are therefore monochrome.
- Colour always travels with a word or a number, never alone.
- The tray icon (`src-tauri/src/tray.rs`) uses the same three status colours.

## Themes

The table above is **Matte dark**, the default. A theme only overrides tokens on
`html[data-theme]`; components never branch on it.

| Theme | Change |
| --- | --- |
| OLED black | Canvas and panels are `#000000`; hairlines step down with them |
| Glass | Surfaces and hairlines become translucent over window blur (Windows) |
| Light | White panels on `#f4f4f5`; status colours darken to `#047857`, `#b45309`, `#e11d48` |

`sheet` is the one surface that stays opaque in every theme: drawers, dialogs,
tooltips and toasts must remain readable over live data.

## Progressive disclosure

The dashboard shows the headline of each part. Depth is one step away and never
stacks: only one overlay is open at a time.

| Surface | For |
| --- | --- |
| Right drawer (560 px) | A card's details, behind tabs |
| Narrow drawer (372 px) | Settings, behind tabs |
| Centred dialog | Cooling, which needs width for the curve |
| Top dialog | Command palette |

## Type

Geist for words, Geist Mono for data. Both are bundled, so nothing is fetched.

| Role | Style |
| --- | --- |
| Dial value | Mono 34 px, tight tracking |
| Hero value | Mono 28 px |
| Panel title | Sans 13 px medium |
| Readout value | Mono 13 px |
| Label | Sans 11–12 px, `ink-2` |
| Metadata, axis | Mono 10–11 px, `ink-3` |

Digits are always `tabular-nums` so live values do not shift.

## Shape and space

- 4 px grid. 12 px between panels and inside wells.
- Radius: panel 14, well 10, control 8, chip 6. Nested radii step down.
- Depth comes from surface steps and hairlines. No drop shadows.
- Dashed borders mean "frame, not content": icon tiles, dividers, the `SIM` tag.

## Components

- **Panel**: icon tile, title, mono subtitle, status chip, chevron; then the
  well. The whole panel opens its drawer; the chevron is the keyboard path.
- **TickGauge**: 54 ticks over 270°, scaled 20–110 °C. Lit ticks take the status
  colour; one bright tick marks the alert limit.
- **TickBar**: 2 px ticks on a 5 px pitch. Lit ticks are clipped, not stretched.
- **Readout**: label left, mono value right, dashed rule. An optional square
  swatch keys the row to a mark.
- **Sparkline**: one series, 1 m to 1 h window, 1.5 px line, soft fill, dotted
  gridlines, dashed limit line, hover tooltip with age. Downsampled points carry
  a faint min–max band so spikes are not averaged away.
- **Chip**: tinted background, dot, mono text.
- **Segmented**: for up to four mutually exclusive choices; also used as tabs.
- **Fan curve**: ink line on the dotted grid, draggable and keyboard-movable
  points, the present temperature as a grey marker. Not status coloured.
- **Glance**: pill and vertical dock are translucent surfaces; the text overlay
  has none, so it uses white glyphs with a dark halo in every theme.

## Simulated data

Anything invented is visibly different: a dashed `SIM` tag, a dashed sparkline,
dimmed gauge ticks. It never reaches alerts, the tray, statistics, history or
exports.

## Motion and performance

- 150 ms for hover and press, 200 ms for drawers and dialogs, which ease in and
  close at once.
- Live values do not animate. Transitions on once-per-second data would keep the
  compositor busy for no information.
- `prefers-reduced-motion` removes all transitions.
