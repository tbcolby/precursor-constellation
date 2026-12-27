# A gap too small for the screen

**Sprint 16 · 27 December 2026.** Use [the two-panel rehearsal](https://colbysdatamovers.com/precursor.html#constellation/offset) with the nominal Canon and 8SE. The subject is an assumed 0.500° disk. There is no mount or shutter control.

Move **tile one** downward 1122 pixels. All of the modeled disk is still covered. Move it one pixel farther and the exposed cap is smaller than one hatch row. Now try the other direction. The first negative gap is at −1003 pixels. Tile two reverses those limits. The common edge and the outer limb have different clearances.

[![Second tile limits](shift/offset.png)](shift/offset.png) [![A sub-display gap](shift/edge.png)](shift/edge.png)

- **Y in Tiles** enters a disposable copy of the grid. Up and Down translate the selected panel vertically by 100 image pixels. Left and Right adjust it by one. Positive Y is down. F3 jumps to the first gap on alternating sides. A panel with no unique disk area has no such limit.
- **F1** transfers the offset to the next panel. **F2** recomputes the grid with the next overlap, starting at tile one. Check the displayed tile and count before comparing. **F4**, Y or Enter restores the original layout and selection. The chart and JSON stay disabled during the preview.
- The grid shows the original panel positions. Hatching shows the area newly exposed inside the disk. Its percentage comes from the area integral. It can remain nonzero below the display scale. A gap here is geometric. It does not account for distortion, changing orientation, time, optical performance or physical movement.

## Calculation

The missing-panel test already identifies the portion supplied only by one row and column. Intersect that rectangle with the displaced edge and the disk. An offset on one axis can uncover only a strip of this rectangle. For the first whole-pixel gap, use the longest vertical chord inside the unique column, clip it to the unique row, and measure to each edge of the selected panel. Tangency alone loses no area. The answer is the next integer after the corresponding clearance. The offset is bounded to ±12,000 pixels.

## Checks

In addition to the [previous field checks](field-report.md), the host compared 723 placements, including opposite-direction limits, redundant corners, exact contact and displacement beyond the sensor. A separate 160 × 160 union of rectangles tested 144 cases within 0.8 percentage point. This checks the model against a sampled approximation. Run `cargo test --manifest-path core/Cargo.toml --test field -- --nocapture` and the WebAssembly parity command in the [README](../README.md).

The continuous integration toolchain is pinned to Rust 1.88.0. The local Xous grade with 1.98.1 passed 17 tests and reported no compiler or lint findings. Renode ran cold and warm with disposable storage. The executable was 793,168 bytes, the emulator image 7,028,776 bytes, and the browser module 282,878 bytes before compression. SHA-256 of the portal module was `77230b3fb9dd32492cee0082291b9e2cb52c4dd69f054a2b8b578bde5d2fa59b`. The desktop redraw trial recorded 240 canvas fills and a local median of 6.2 ms per 120 selection changes. These are host observations only.

No physical Precursor, camera, telescope, phone or external ingestion was involved. [Next pair](field-sprints.md).
