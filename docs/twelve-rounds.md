# Twelve rounds on the handheld

One round is two sprints. Each pair delivers a decision the observer can make on a 336 × 536 display. The public portal follows every second pair. At each sixth sprint check performance alongside capability. This is an offline simulator. Keep other application builds, physical actuation and cloud services outside this program.

| Pair | Major change | Proof or refinement |
|---|---|---|
| 17–18 | Pin A and change B without mutating the frame | Worst single loss, earliest vertical gap, symmetry, timing |
| 19–20 | Inspect the most fragile panel and repeated coverage | Independent area audit and portal controls |
| 21–22 | Omit several panels in one rehearsal | Compare against the union of surviving footprints |
| 23–24 | Select the most useful missing panel to restore | Verify recommendation, memory bounds and redraw cost |
| 25–26 | Model a hard stop with a finite time budget | Count completed panels, separate handling time and incomplete work |
| 27–28 | Compare the ordinary path with a center-first sequence | Validate visit identity and early coverage |
| 29–30 | Find the framing options that survive a panel cap | Compare against full enumeration, time the constrained path |
| 31–32 | Stress the chosen design as the subject changes size | Check exact transitions and preserve the reference |
| 33–34 | Carry a plan as a short reversible field code | Decode offline, reject invalid and out-of-range values |
| 35–36 | Reconstruct a plan on the pocket computer and in the portal | Prove parity, recovery and resource ceilings |
| 37–38 | Publish a typed read-only handoff for future clients | Independent Swift consumer and incompatible-version tests |
| 39–40 | Keep a portable session report and replay the decision | Walk through the entire path, revisit release gates and limits |

## First pair

Freeze a subject and body at entry. Never mix their coordinates. Let B change lens and overlap. Compare panel count, maximum single loss and smallest displacement that opens a gap. Use the actual rectangular grid and its exact area integral. Avoid a diagram per candidate. Time the largest grid, and include the one-panel and symmetric cases in the verification.

## 18 review and 19–20 plan

Changing B leaves A intact. Swapping twice and exiting leaves the original camera, subject and working selection intact. An independent raster union tested the maximum and named worst panel in 36 scenarios. A tie takes the first panel in traversal order. On an arm64 development Mac, 1000 uncached analyses took 0.228 ms for two panels and 9.45 ms for 294. These are host calculations only. Repeat with `cargo run --release --manifest-path core/Cargo.toml --example field_cost`.

Next show the worst panel, its actual missing region and how much of the disk has a second view. Check sum-of-unique area against an independently sampled union. Surface the same decision on the portal. Preserve v1 exports.

## 20 review and 21–22 plan

The initial two-panel comparison changes the worst loss from 36.73% to 31.55%. That leaves 36.90% of the second design covered at least twice. Each point supplied by exactly one panel belongs to precisely one exclusive region. Subtracting the sum of exclusive areas from the disk gives the repeated fraction. These percentages are about area, never light or signal strength. The browser exercised all 17 examples.

Next take out a set of panels. A lost pair can expose an overlap that was safe after either individual loss. Represent the lost set explicitly. Independently check the surviving union, including all missing and all restored.

## 22 review and 23–24 plan

Removing both of the two 35% panels exposes 100%, even though each exposes only 31.55% by itself. The new calculation partitions space at all usable edges and integrates each disjoint cell inside the disk. Every supported overlap is below 50%, so a cell has at most four owners. Zero, one and all losses matched the independent checks.

Next accumulate a marginal gain for each return from the completely uncovered cells. Show the largest gain and let the observer restore that panel explicitly. Verify each gain against restoring and re-solving from scratch. Measure cost on a large grid.

## 24 review and 25–26 plan

The 77-panel rehearsal starts with eight panels out and a 4.83% gap. Returning tile 19 reduces it to 2.86%. This is greedy recovery of disk area at this step. No prediction of brightness, travel or remaining exposure time is implied. For every missing panel in eight large-grid trials, returning it and solving again agreed with the marginal calculation. The first memory test failed at 60,000 bytes. Quantizing only the drawing bounds brought the largest tested cell and flag payload to 35,718 bytes. Full-precision cell areas remain intact. A thousand half-missing rankings on that case took 1.42 ms on the development host. This excludes scene construction, other heap allocations and screen transfer.

Next model an interruption after a fixed number of seconds. Separate per-panel work, changeover and unfinished work. Only fully completed panels contribute. Use a scratch rehearsal so no outage or plate is consumed.

**Release correction.** The first guided retry only checked the view name. A full-scene assertion reproduced a repair demo that stepped from the previous subject. Reset now discards the temporary plan and lab. Both native and web tests compare repeat runs. The original site update was held before the public push.

## 26 review and 27–28 plan

A budget counts completed panels only. Completion of panel n costs n work intervals and n−1 transitions. A per-second reference loop checked 20 timing profiles on one, two, seven and 294 panels, including exact deadlines. These are illustrative costs. No exposure recommendations or mount travel model.

Next rank the same panels from center outward. Keep the row traversal as the reference. Compare covered area at equal time, even when a large jump would take longer in reality. Show travel separately in image pixels. Validate that every panel appears once and a full sequence restores all disk area.

## 28 review and 29–30 plan

The new Lab section keeps the original simulator mounted. Six completed panels after one minute on the 77-panel example cover 6.38% in row order and 15.03% center first. The assumed switch cost is identical even on longer jumps. Path length sums sensor-plane distances between completed panel centers. It excludes the initial approach. A slow check reconstructed every prefix in two 20%-edge large layouts and both orderings without reusing the prefix calculation.

Next solve an inverse problem. Given a panel limit and a minimum overlap, find the longest of the six available focal lengths that fits. Within a focal length choose the smallest worst single loss, then fewer panels, then less overlap. If the answer is tied show the selected values. Keep the reference pinned and require explicit selection of B. Exercise every lens and overlap and record cost.

## 30 review and 31–32 plan

The selector agreed with an independent exhaustive ordering across both bodies, three margins, nine subjects, thirteen caps and five overlap floors including impossible inputs. The default Moon at a one-panel cap selects 600 mm. The 294-panel host exercise took 33.4 ms for 1,000 uncached full searches. This is a CPU comparison on the development machine. There is still no measurement of device latency. The short list of 24 combinations makes a persistent search index unnecessary.

Next show how fragile a grid can be when the apparent size changes. Hold the lens, overlap and usable rectangle fixed. Report the smaller and larger layouts plus the angular threshold at which either axis needs another panel. Prove that the threshold changes the grid on both sides without adding a tolerance to the layout itself.

## 32 review and 33–34 plan

The 3° example needs 77 panels. A 10% larger disk needs 96. The width crosses its current limit just above 3.08032° rounded. A smaller disk may cost fewer panels. This changes disk diameter only, without moving the center, estimating a probability, or deriving a real sky position. A test stepped across the exact boundary in all 2,160 combinations of body, margin, size slot, glass and overlap at the default Moon diameter.

Next give each optical plan a seven-digit field code that fits on paper. Include the schema generation, body, working Moon size even for a hypothetical subject, margin, subject, lens and overlap. Exclude sessions, timestamps, records and notes. Exhaust the whole domain, including every one-digit transcription error. Reconstruct at tile one and default drift rate. No network or pairing.

## 34 review and 35–36 plan

All 36,720 optical combinations round-trip and all 2,313,360 single-digit substitutions fail validation. V1 is the decimal digit 1, five zero-padded payload digits and a Luhn check digit over the six preceding digits. This catches typing errors, with no claims about authenticity or all transpositions. Read the mixed radices in [field.rs](../core/src/planning/field.rs) from most to least significant. Glass is always the selected lens, even when the original frame has a different lens.

Next make the code usable with just the device keys. Show both codes. Preview what a valid replacement means before the operator explicitly restarts the scratch experiment from that plan. A mistyped code must leave the experiment unchanged. F4 must still return to the untouched original. Test this with buttons, a keyboard, a second body and a second lens. Measure decoding separately from geometry.

## 36 review and 37–38 plan

The rehearsal leaves the Lab untouched on a bad check digit. F2 fixes the last digit in that example. A full seven-digit replacement from a different body, subject, margin and lens updated the preview and became A only on F3. F4 restored the original frame. The development host decoded 100,000 codes in 0.93–0.99 ms in the release example. Decoding excludes redraw, geometry, allocation of screen labels and the cost of reading the keys.

Next publish a small versioned file for the Lab. Serialize the two codes, timing scenario and order, outages, limits and sensitivity. Include recomputed results. Restrict inputs to supported values and reject disagreement on replay. Keep the field book and observations completely separate. Exercise a standalone Swift reader against the same fixture without opening the Apple applications.

## 38 review and 39–40 plan

Rust now reconstructs a Lab from its bounded file and checks the recomputed result. The independent Foundation reader on Apple Silicon reads the same file. The sample carried A 70, B 77, six completed on the clock and eight missing in the outage exercise. Both programs rejected nine bad files, including a wrong source, unsupported schema, duplicate visits and impossible progress. Swift checks a preview subset only. Use Rust for full replay.

Finally combine the two independent drills. If the first six panels were attempted and a few failed, how much useful area actually remains? Show the gain from restoring a particular failed attempt, keeping unvisited panels unavailable. Leave switch costs unchanged and label this counterfactual. Take the same experiment from the live portal into both readers with no observation data. Check cold and warm boots, including a suspended field book.

## 40 review and 41–42 plan

The combined exercise matched a separate reconstruction of every available rectangle at 80 deadlines in each of two routes. Returning tile 38 in the center-first example raised usable coverage from 11.87% to 14.69%. This simulates finding a file that was already attempted. Both readers accepted the browser download. Browser checks covered remaining in place on cancel or invalid import and restoring from a checked simulation. Explicit A and B labels survive the native renderer collapsing whitespace.

**41 · The handheld.** Inventory every reducer view and each Lab page. Work inside the real one-bit display, inspect type hierarchy, diagram positions, labels, keyboard feedback, empty and busy states. Keep every input and measurement legible. Use a common design grammar. Verify actual Xous rendering in the emulator.

**42 · The portal.** Extend the visual work through the shelf, section navigation, lessons, device, controls, downloads and narrow layouts. Maintain keyboard and screen reader access, preserve reduced motion and check all lessons again. Measure capability and redraw cost on the sixth-sprint cadence. Publish a paired visual update after verification.

## 41–42 visual review and performance

All 16 views use the new navigation and text treatment. The shared line-art test visits every view, including all eight Lab positions, and checks caption and coordinate bounds. A Renode boot and restart produced 60 distinct captures, including the restored record, twelve-file strip, notes and a recipe transfer. These are emulator captures. They do not measure physical contrast or input latency.

The Xous application file grew from 852,152 to 864,320 bytes. WebAssembly grew from 365,218 to 371,902 bytes. A 120-change Frame selection loop on the development browser still used only 240 fills and no bitmap uploads during row changes. Seven runs gave a 6.6 ms median for the loop. This measures synchronous selection work, excluding GPU completion and display refresh. The isolated 3D illustration loads separately and consumes about 141 kB gzip. It slows the background clock and reduces render size on sustained long frames. Pause and reduced motion stop background progression. A forced graphics-context loss preserved the Lab. The handheld uses no 3D library.

## Proposed next pair · 43–44

**43** · Compare two time windows on the same failure pattern. Show the crossover where another completed panel changes the preferred order. Validate against every prefix including zero time. Require user-supplied switch costs before drawing any comparison involving real equipment.

**44** · Put two verified simulation files side by side and explain the difference by lens, overlap, cost or failure. Reject mismatched subjects, preserve the source files and surface unknown versions without silently migrating them. Review resource use before adding a second simultaneous scene. This is a proposal only.
