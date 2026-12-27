# A study you can repeat

[Start the rescue example](https://colbysdatamovers.com/precursor.html#constellation/rescue). This is an offline mathematical exercise once the page and module are loaded. It assumes a centered, uniformly weighted disk on an unrotated square-pixel grid. No brightness, sky position, mechanics, seeing or tracking is inferred.

## One minute before cloud

On this 3° test, B uses a simulated Canon 2000D at 2032 mm, 35% usable overlap and 77 panels. Each attempt takes eight seconds plus two seconds between attempts. One minute permits six complete attempts. Four tiles are flagged across the full grid. Two of those intersect the six center-first attempts.

* The time view assumes those six attempts succeeded. It gives 15.03% coverage.
* The interrupted view excludes failed attempts. It gives 11.87%.
* F3 simulates finding the lost file for tile 38. Usable area becomes 14.69%. That leaves one failed attempt, three outages in the full plan and 71 panels outside the deadline. This adds no time. A new exposure would need a different model.
* F1 switches order without changing the outage set. Left and Right adjust the deadline in ten-second steps. F2 opens the full outage set. The other Lab pages remain reachable with Up and Down.

The **Study JSON** button exports the current scratch experiment. **Open JSON** checks a local file, then shows its B code, count and clock. Resume applies it to the Lab only. Cancel, an unrelated file, an unknown version or a mismatch leaves the current experiment alone. F4 returns to the original view. Nothing goes into the book. You can reopen a same-version study even if the browser has no local storage. A page reload still requires the website assets.

## Reproduce on a host

```sh
cargo run --manifest-path core/Cargo.toml --example study -- --sample > exercise.json
cargo run --manifest-path core/Cargo.toml --example study < exercise.json
swiftc examples/VerifyStudy.swift -o /tmp/constellation-study
/tmp/constellation-study < exercise.json
```

The sample is the separate eight-outage repair example. Substitute the downloaded file for `exercise.json` on either input line to check the rescue case. The Foundation utility checks compatibility and basic invariants. Only Rust replays the model. File handling on Xous remains limited to the existing book. On the handheld, J then Up opens the seven-digit optical dial. Loading `1045145` sets the saved B plan as the new A. Its new comparison starts at the next overlap. It cannot transfer outages or timing.

## Contract for Apple clients

`constellation.study.v1`, UTF-8 JSON, maximum 32 KiB, `source = simulated`. Keep this namespace out of measurement storage. The authoritative shapes are [Study](../core/src/study.rs), [field code](../core/src/planning/field.rs), [timing](../core/src/clock.rs) and [failure accounting](../core/src/coverage.rs).

| Part | Meaning |
|---|---|
| `a_code`, `b_code` | Stable optical recipes sharing a body, subject, working Moon diameter and margin. Each has its own lens and overlap. |
| `a`, `b` | Recomputed audits. Percentages refer to area of the disk. `first_gap_px` is a vertical single-panel translation. |
| `clock`, `stop` | Budget, work and transition costs in seconds. The unfinished attempt contributes no area. |
| `route` | All one-based serpentine tile IDs in visit order. Distance in sensor pixels sums moves inside the completed prefix. No initial move. |
| `missing`, `missing_pct`, `best_tile`, `gain_pct` | Sorted unique one-based failures across the whole grid. Best return is greedy for covered area. Ties prefer the lower ID. |
| `interrupted` | Intersection of those failures with the attempted prefix. A future tile cannot be restored. |
| `cap`, `min_overlap_pct`, `eligible`, `selection` | A separate search over six nominal focal lengths and four overlaps. Hardware feasibility is not inferred. |
| `range` | Sensitivity of B to apparent size. The boundary in degrees refers to the first axis requiring another panel. |

Keep the original file bytes. Use the Rust checker before admitting a new simulation to a future application. A compatible result is no proof of authorship. Unknown versions or numerical disagreements should be preserved for inspection. Avoid rewriting decimal precision in a client. Keep actions on this record limited to comparison, replay and export. An adapter for an existing ETL platform can consume a verified copy without turning it into an observation or a hardware command.
