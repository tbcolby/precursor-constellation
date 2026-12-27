# Ten sprints for a field instrument

The starting question is what to do when the disk clips. Preserve Right, then F1. Keep all advice offline. An action here changes a simulation. There is no telescope connection, physical exposure or pointing instruction.

| Sprint | Work | Exit check |
|---|---|---|
| 1 · Baseline | Record the current module size, optical vectors, render work and user shortcuts. | Replay the opening and recovery flows. Pin a v1 plate as an interoperability fixture. |
| 2 · Refinement | Protect the current working selection through an inspection, return to the correct screen and reveal the plan key. | Verify F4 and Back, unknown keys, repeated saves, note typing and older books. |
| 3 · Image quality | Translate the approved Moon illustration to a compact brightness table for the one-bit display. Preserve a dashed missing limb, true scale, separate margin and measured marks. | Inspect small, clipped and complete frames. Bound every scanline. No decoder or large artwork on the device. |
| 4 · Rendering performance | Cache the last disk and the portal sensor field. Avoid rebuilding previews at every opening. | Count requests, cold work and warm redraw work on identical input. Report the executable and module size trade-off. |
| 5 · Best fit | Rank the six existing scenarios for the selected camera and disk. | Show the longest fitting option and make application explicit. Never silently change the body. |
| 6 · Drift and capability review | Turn centered slack into a budget in pixels. Combine sensor framing with a user-selected illustrative image speed. | Reject negative time and false precision. Compare recomputation cost, disk size and field capacity. |
| 7 · Mosaic | Keep the chosen optics and calculate a rectangular capture grid for the usable sensor and overlap. | Check minimum counts, coverage, per-tile centers and serpentine traversal. Preserve the original frame. |
| 8 · Field book | Read complete long notes and compare an edited plate with the original, leaving both immutable. | Survive a restart, a missing parent and annotation-only changes. |
| 9 · Portal | Reuse the shelf, surface planning on touch screens, and add examples with the shared WebAssembly core. | Verify example resets, keyboard, touch, export, reduced motion, navigation and load failures. |
| 10 · Release | Repeat the old tests and new failure cases. Verify emulator and live evidence. | Publish the app before the portal. Check both branch heads, public assets and live behavior. |

Use the ship log for actual results and exceptions. The baseline is the first Constellation release on 27 December 2026.

## Review after 9 and 10

The native grade, three Renode boots, plate history, browser touch flows, thirteen examples and both layout exports passed. A multi-panel regression surfaced when exporting from tile three or later. Starting the traversal at the active panel and rotating the completed list back to tile one preserves the numeric order. The same test now runs against the WebAssembly artifact. Bundle the publication with the next pair to keep one tested native and portal revision in service.

### 11 · What if a panel is lost?

Press Enter in Tiles to temporarily omit the selected panel. Compute the unique area of the disk inside that panel after subtracting neighboring coverage. Hatch the uncovered region on both devices. Cycle the simulated loss and vary the overlap. On exit restore a complete plan. Never mark a capture or rewrite the chart. A one-panel frame loses everything. Some corner panels in a wide rectangle may contribute no unique disk area.

### 12 · Check the mathematics and the cost

Use an independent area estimate for off-axis panels, verify symmetry, one-panel and zero-area bounds, and test the largest grid. Compare two image sizes, warm and cold rendering work, page load and the cost of adding the drill. Exercise the help text and high-density grid. Run hosted and emulated builds, the browser storage suite and public release checks. Pause for the next pair before further implementation.

## Review after 11 and 12

In the Canon two-panel scenario, changing usable overlap from 25% to 35% reduced the area lost with one missing exposure from 36.73% to 31.55%. Both renderers show the same reversal. The price of more overlap can be an extra row on a larger subject. A test independently rasterized 510 single-panel removals. The initial two-panel chart and its exported coordinates stayed unchanged when a preview was canceled. See [the field report](field-report.md) for sizes, performance and limits.

### 13 · How much can the framing be wrong?

Add a placement tolerance rehearsal to the existing simulator. Keep the planned grid as an immutable reference. Let the operator displace one tile in signed image pixels. Show the first visible gap, loss of edge margin and overlap with the next panel. Begin with a pure translation along one axis. Make the unsupported rotation assumption obvious. Offer two alternatives when the first gap appears, an extra panel or additional overlap. Compare the original and revised count and area on one screen. No model of mount motion, calibration or guiding.

### 14 · Check the limits

Test exact contact, a one-pixel gap, mirror symmetry, a lost corner that misses the disk, offsets larger than one tile, and return to the untouched reference. Compare against independent union rasterization. Validate readable one-bit hatching at maximum density and make subpixel uncertainty explicit. Check the unchanged v1 file, old links, memory bounds, cold and warm drawing costs and all existing vectors. Review before selecting the next two sprints. Do not branch into other photography features without separate review.

## Review after 13 and 14

The placement test now holds the original layout aside. Y in Tiles previews a vertical shift. F3 jumps to each first whole-pixel gap. F1 changes the tested panel. F2 compares a different overlap, starting at tile one. Undo restores the original panel, overlap and layout. In the first Canon panel the upper and lower limits differ because one edge is outside the disk and the other overlaps a neighbor. The 723 placements included first contact, reflection, redundant corners and shifts far beyond the sensor. An independent image union covered 144 displaced cases. Old and new web fixtures passed. No intermediate publication.

The original proposal suggested adding a row independently. Instead, the preview reports the revised count for the next overlap. Selecting it derives the rows needed for full centered coverage. The test cannot set an arbitrary row count or rotate a panel. Keeping one unambiguous grid rule makes the tolerance result reproducible.

### 15 · A sectioned field guide

Give the existing companion one address per activity, with different backgrounds and examples for framing, mosaics, the field book and lost links. Keep the instrument mounted while browsing. Keep all fifteen examples in a complete index. Offer manual previous and next navigation and a direct route for a chosen activity. Give the shifted panel its own touch controls. Keep future private tools off the public shelf.

### 16 · Consistency and release

Check direct links, keyboard isolation, back and forward, draft survival, retries, reduced motion, mobile reflow, all scenarios and file boundaries. Keep shelf behavior intact outside the companion. Compare the delivered assets after publication. Pause to review, then specify the next pair. Portal releases follow the fourth sprint in each group. Every second sprint receives a review. Every sixth receives a performance and capability review.

## Review after 15 and 16

The section browser and instrument have separate state. Entering a section preserves the instrument and draft. Choosing a demo is explicit. The first design placed two unrelated examples under the field book. Replacing them with actions that read the current book and annotate the working frame made that section useful with a real local draft. Coverage tests now include a sub-display gap that cannot be seen in the diagram. The numerical result stays visible.

### 17 · Compare two plans · Proposed

Pin one synthetic layout and inspect an alternative side by side. Show counts, reserved edges, useful overlap, the most sensitive vertical displacement and worst single-panel loss. Only compare on an identical subject and camera profile. Name the reason if they differ. Preserve the unmodified v1 chart, enable cancel and keep both plans local. There is no composite score that hides a trade-off.

### 18 · Performance and capability review · Proposed

Use a separate raster reference to rank the worst panel. Profile all allowed grids, memory peak, repeated swaps, navigation and idle energy proxies. Aim to avoid a second full diagram allocation and never block an input while a comparison initializes. Test ties, single panels and symmetric grids. Recheck time, executable size, page bytes, twelve interactions and the transfer boundary. Review at eighteen, plan nineteen and twenty, then publish the verified portal changes at twenty.
