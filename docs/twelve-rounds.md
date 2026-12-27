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
