# Terminal discovery and overrides

A file invocation leaves stdin untouched. A stdin invocation reads the document
stream normally. Direct output uses passive terminal discovery. The interactive
pager can also receive cell-size reports on its controlling terminal. Pipes and
explicit text/source exports bypass graphics and hyperlinks.

## Geometry

On Unix, `TIOCGWINSZ` supplies rows, columns, and available pixel dimensions.
Reported rows and columns take precedence over the `COLUMNS` and `LINES`
environment hints; valid positive hints supply missing values. The final defaults
are 80 columns and 24 rows. With one pixel dimension, gloss estimates the other
using a 1:2 cell aspect ratio. With neither, it uses a 10 by 20 pixel estimate.
Equations occupy an explicit rectangle of cells, so their displayed size follows
the text. Rasterizing at the cell's actual device resolution preserves fine strokes.

When a Markdown or LaTeX document uses equation graphics and either pixel
dimension is missing, the pager sends the xterm cell-size request (`CSI 16 t`).
It renders immediately using the available geometry. A valid
`CSI 6 ; height ; width t` reply within one second updates the raster
resolution through the normal reflow path. Each
dimension must be 1 through 512 device pixels. An unanswered request leaves the
estimate in use. A grid change, manual reload (`r`), or resume can refresh the
measurement. Complete window dimensions and explicit cell sizes bypass the query.

`--cell-size WIDTHxHEIGHT` overrides cell dimensions. Each dimension must be from
1 through 512 pixels, for example `--cell-size 12x24`. This affects equation size,
baselines, image fitting, and cell padding. It does not change the actual window
size or terminal font. `--font-size` independently overrides equation font size.
A font baseline is still estimated at 78% of the cell height.

Direct output captures geometry once and does not redraw existing scrollback.
The [pager](pager.md) refreshes geometry before redraws and during idle polling,
and reflows the document when the available size changes.

## Theme

`--theme auto` uses the background palette index in a valid `COLORFGBG` hint,
when present, to select the light or dark palette. This is an estimate based on
conventional palette colors, not a query of the terminal's actual background.
Missing or invalid hints select dark. Custom palettes and terminal configurations
that omit the hint may need an explicit choice.

`--theme dark` and `--theme light` override the hint. `--light` remains an alias
for the light choice. `NO_COLOR` suppresses text colors while leaving graphics
and explicitly selected geometry intact.

## Capabilities and queries

Automatic graphics selection still uses Ghostty/Kitty environment hints.
Explicit graphics and link overrides remain available. Multiplexers, dumb
terminals, and very small windows retain their existing graphics restrictions.
The pager decodes cell-size replies alongside navigation and search input on
`/dev/tty`. Active graphics capability and OSC color queries remain future work.
Direct scrollback output leaves keyboard input with the shell.

## Verification boundary

The PTY suite checks theme precedence, cell-size replies and overrides, narrow
windows, compressed graphics, link scoping, and fallback policies. Payload tests
inflate transmitted images and validate their dimensions and pixels. These
checks do not measure emulator rendering, GPU work, terminal memory, native mouse
selection, or font-specific visual alignment. Live Ghostty/Kitty checks across
fonts, zoom, scrolling, and selection remain on the roadmap.

Protocol references: [Kitty graphics](https://sw.kovidgoyal.net/kitty/graphics-protocol/)
and [xterm control sequences](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html).
