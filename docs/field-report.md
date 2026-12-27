# A disk in two panels

27 December 2026 · [Field sprint log](field-sprints.md) · [First release and fault injection](verification.md)

## Follow the worked example

1. Open [Keep the detail](https://colbysdatamovers.com/precursor.html#constellation/panels) or press M on the original frame. For this simulation use the Canon 2000D, 2032 mm, a 0.500° disk and no edge reservation. The 4771.12 px disk has room across the width. It clips vertically.
2. At 25% usable overlap the centered plan needs two panels. Their centers are about 1503.36 px above and below the planned center. Right or F1 changes the panel. The display rounds offsets to whole pixels.
3. Press Enter or X to omit the highlighted panel. The hatching changes ends when you press Right. The uncovered area is 36.73% either way. Increasing overlap to 35% with F2 gives 31.55%. If the count changes, inspect the whole plan again. A clipped corner of the rectangular mosaic may contribute nothing unique to the disk.
4. Restore with Enter or F4. In the browser, Save chart and Panel JSON export the complete proposed layout. Both downloads stay hidden in the missing-panel rehearsal. [Example JSON](field/mosaic.json) · [Printable chart](field/mosaic.png).

[![Simulated panel two](field/second.png)](field/second.png) [![Missing lower area](field/missing.png)](field/missing.png)

## What the numbers mean

The sensor profile uses nominal dimensions and the horizontal pixel pitch for both axes. For edge reservation m expressed as a fraction per edge, each usable dimension is its original extent multiplied by 1 − 2m. Neighboring centers are separated by that usable extent multiplied by 1 − overlap. Count one panel plus the ceiling of the uncovered diameter divided by the step, with a minimum of one. This is a minimal axis-aligned rectangular cover for those fixed steps. It may include redundant corners. There is no claim that every possible arrangement needs as many panels.

Losing one panel exposes only the intersection of its uniquely covered column and row with the disk. Integrate the unit circle over that rectangle. This is the missing fraction of the modeled subject, not the exposed fraction of the sensor or the brightness lost. The renderer uses coarse hatching. The number comes from the full-precision geometry. Subpixel detail can disappear from the picture.

The JSON schema `constellation.mosaic.v1` contains a simulated source, subject, degrees, body, train, focal length, edge and overlap percentages, usable dimensions and a numbered serpentine list of panel centers. Coordinates are signed image pixels from disk center, right and down positive. Selecting a different panel never rotates the exported order. No pointing model, automatic movement or true sky coordinates are involved. Neither field notes nor observation IDs are included.

## What changed in the renderer

The device reads a packed 8192-byte brightness map derived from the portal's illustrative Moon. The source asset remains on the site. The optional macOS tool `swift tools/shade.swift source.png check.bin` regenerates the map from that square illustration. The renderer uses integer circle extents and cached one-bit horizontal spans. A maximum of 1536 three-byte spans bounds the cache payload. The browser takes the same map from WebAssembly, stipples it once and repaints only changed rows on selection. Thumbnails use a separate, synthetic simulator when approaching the gallery.

| Check | First release | This release |
|---|---:|---:|
| RISC-V executable | 738,512 bytes | 784,100 bytes |
| Renode Xous image | 6,987,816 bytes | 7,020,584 bytes |
| Uncompressed browser module | 236,867 bytes | 276,330 bytes |
| Browser canvas fills for 120 row changes | 23,280 | 240 |
| Desktop thumbnail PNG encodes at opening | 9 | 0 |
| Median scripting time for those changes | 11.6 ms | 6.0 ms |

One local Chromium session at 1440 × 900. Count calls to `fillRect`, `toDataURL` and `putImageData` after boot, then reset counters and dispatch 120 ArrowDown events to the instrument per trial. Seven trials per median. Results include JavaScript and reducer calls. They exclude asynchronous presentation and do not establish hardware frame rate. The bigger module trades transfer size for the map, new planning features and coverage math. Small viewports can require scrolling.

## Verification

- Rust 1.88.0 format and strict Clippy on both crates, 15 core tests, source lint, pinned Xous grade on toolchain 1.98.1, Xous `31fbe23` and toolkit `1edf61b`. The first release plate still decodes. The host refused an unknown version.
- 36,720 combinations including a 294-panel layout. Every grid covered both dimensions with no superfluous whole row or column. For 510 individual removals an independent 200 × 200 rasterization of the union agreed within 0.6 percentage point. Tested zero and total loss, symmetric counterparts, forward and reverse order and export after later selections.
- Run `cargo test --manifest-path core/Cargo.toml -- --nocapture` for grid counts and `cargo run --release --manifest-path core/Cargo.toml --example paint_cost` to compare alternating and fixed radii. Across 2000 requests, alternating radii needed 2000 builds and a fixed radius needed one. These measure span preparation only.
- Renode with disposable flash exercised the [planner](field/plan.png), [wider field](field/wide-grid.png), [time budget](field/budget.png), [changed overlap](field/less-loss.png), simulated loss and recovery, restore, child and [history](field/compare-change.png). The top strip is the simulated OS and can show development warnings.
- Node and Chromium exercised the actual module against 1020 vectors and eight replay events. All fourteen browser demos and their resets, keyboard, touch targets, files, blocked storage, simultaneous tabs, damaged records, module retry and eight viewport sizes were exercised on a local preview. The built module digest is `c2547b3ab70eccbf3aa787707ae402e61937f6c5565d06439d9dca0be427c93e`.
- This is simulation. No physical installation, telescope access, image acquisition, solar mode, ETL round trip or actual phone test. A straight-line pixel speed is an assumption. Its time budget omits field rotation, projection error, vibration, seeing and tracking behavior. It cannot recommend an exposure.
