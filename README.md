# Constellation

**[The visual atlas](docs/atlas.md)** covers the complete handheld and browser views. Enlarge the live plate to read a diagram, or use the small steps under a lesson to browse without replacing the experiment. The orbiting globe and stars are illustrative. Pause sky stops the background.

**Will the Moon fit?** Open the [browser instrument](https://colbysdatamovers.com/precursor.html#constellation) and press **Right** once. The Moon goes from 119.01% of the Canon frame height to 35.14%. Press **F1** to follow the calculation.

[![The Moon clips on the 8SE](docs/field/try.png)](docs/field/try.png) [![The disk fits at 600 mm](docs/field/sigma.png)](docs/field/sigma.png)

The Xous app runs offline. The store simulator runs the same Rust reducer compiled to WebAssembly. The two displays draw independently. **SIM** means the disk, equipment choices and lost-link exercise are illustrative. Nothing discovers, pairs, aims, guides, exposes or triggers a camera. Use at night. No solar mode.

**Keep the 8SE.** Try [a two-panel mosaic](https://colbysdatamovers.com/precursor.html#constellation/panels). Press Enter to lose one panel. Press F2 to see how much additional overlap protects. Press F4 to restore, then save the chart in the browser. See the [worked example, measurements and limits](docs/field-report.md).

**How far can a panel slip?** [Try the shift rehearsal](https://colbysdatamovers.com/precursor.html#constellation/offset). In Tiles, Y previews vertical placement. F3 jumps to the first gap, then to the opposite one. Left and Right move a pixel. Up and Down move 100. F1 switches panels. F2 tests another overlap beginning at tile one. F4 or Enter restores the exact starting layout. [Read the limits](docs/shift.md).

The [mosaics](https://colbysdatamovers.com/precursor.html#constellation/section/mosaics), [field book](https://colbysdatamovers.com/precursor.html#constellation/section/book) and [rehearsal](https://colbysdatamovers.com/precursor.html#constellation/section/rehearsal) sections share your current instrument. Browse with the arrow buttons. Starting an example is separate.

**[Save the most sky](https://colbysdatamovers.com/precursor.html#constellation/rescue)** with one minute, six attempts and two failures. Press F3 to find the most useful file. In the browser use Study JSON and Open JSON to repeat an experiment locally. [Read the study format and replay it in Rust](docs/study.md), with a standalone Swift compatibility check.

**[Open the field lab](https://colbysdatamovers.com/precursor.html#constellation/duel)** or use J from Frame, Plan or Tiles. A freezes your starting plan. B starts at the next overlap. F1 changes overlap, F2 changes glass, F3 swaps the pair. Down goes to the risk map. F4 returns. [Twelve rounds](docs/twelve-rounds.md) explains what was tested and what the estimates mean.

**[Recover missing panels](https://colbysdatamovers.com/precursor.html#constellation/repair)** in the field lab. Up and Down cycle views. In Outages, Left and Right select a panel, F1 toggles it, F2 clears the rehearsal, and F3 restores the panel with the largest immediate gain. The model assumes every remaining panel covers its full usable rectangle. Changing B clears its outage scenario.

**[Take a field code](https://colbysdatamovers.com/precursor.html#constellation/code)** with J then Up. Write down A or B. Type seven digits or change the bracketed digit with F2, moving with Left and Right. Check the preview. F3 restarts the temporary Lab with that recipe as A and the next overlap as B. F4 returns to your original view. Leaving the code page discards edits. The code carries only optical choices. It omits timing, tile selection, drift rate, outages and observations. [Practice a typo](https://colbysdatamovers.com/precursor.html#constellation/recall).

**[Set a panel limit](https://colbysdatamovers.com/precursor.html#constellation/cap)** with Left and Right. F2 changes the minimum overlap. F3 copies the selected result into B. The search favors focal length before single-panel loss, panel count and overlap. Check mechanical fit separately. **[Test the size range](https://colbysdatamovers.com/precursor.html#constellation/range)** with F1. F2 and F3 edit B.

**[What if clouds arrive?](https://colbysdatamovers.com/precursor.html#constellation/limit)** On the time view, Left or Right adjusts ten seconds and brackets adjust one. F1 changes work cost, F2 switch cost, F3 the order. The model counts complete panels only. Compare path length as well as area. It assumes fixed time between panels regardless of distance. No exposure or motion advice.

## Try it

| Input | What happens |
|---|---|
| Up, Down, Enter | Select Glass, Body, Moon or Margin |
| Left, Right, [ or ] | Change the selected value |
| F1 / D | See the math. F1 again shows field and scale |
| F2 / S | Solve for the longest focal length. Arrows change the reserved margin |
| F3 / K | Freeze a copy. Type a note and use Enter or F1 to write it |
| F4 / B | Open the field book on the frame screen. Use arrows to choose, Enter to restore a copy |
| C, T, E | Compare bodies, test a chord or try an eyepiece |
| P | Compare six focal lengths. Left and Right preview glass. Up and Down change the assumed subject size. F1 applies only the selected glass to the working Moon |
| G | Explore the framing limit at an assumed drift speed. This is separate from exposure or tracking |
| M | Step through the panels with F1. F2 cycles overlap, F3 changes glass and Enter toggles the missing-panel rehearsal |
| F3 inside the book | Read frame history and the entire note. F1 and F2 page through it |
| L, ?, R | Rehearse a lost link, show help or reset the working frame |
| F4 in a view | Return one level or cancel entry. Backspace deletes a character in a text field |

At 0.500° the Canon EOS 2000D at 2032 mm predicts a 17.73 mm disk, about 4771 original pixels. Its width fits and its poles clip. The Sony α7R V preview gives a 74.51% disk at about 4721 px. This compares framing only. A profile makes no claims about lens compatibility, quality or the actual focal length of your train.

**Try a measurement.** T opens a blank field. Use an unscaled full-width image, a known angular diameter and a central horizontal chord with both limbs present. Type the diameter in pixels. F2 confirms those assumptions, then F1 tests them. F3 keeps the prediction and the estimate together. Missing evidence leaves the result unknown. The store’s 4600 px example is synthetic.

**Lose the link.** L starts with seven captures. F1 freezes the last snapshot. F2 opens the local note. Type, save, and re-enter L after restarting. F3 reconciles twelve captures with eleven verified copies. Left and Right inspect IDs. The second F3 applies the receipt for `sim-08`. The exercise has one stable note and never sends it anywhere. It is a local example of the distinction between capture and verification in Nightshift.

## Build and verify

Use an isolated checkout of [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit/tree/1edf61b0c37da59263841a04fd8935ac31b90938) and [Xous](https://github.com/betrusted-io/xous-core/tree/31fbe2306db5bc2df737b12369e350f1a1eec58b). The top-level package acquires relative GAM and Appkit paths through integration. The host core and browser module build independently.

```sh
# From the app checkout
cargo +1.88.0 fmt --manifest-path core/Cargo.toml --check
cargo +1.88.0 clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings
cargo +1.88.0 test --manifest-path core/Cargo.toml
rustfmt +1.88.0 --edition 2021 --check src/main.rs
sh web/build.sh
node web/parity.mjs web/target/wasm32-unknown-unknown/release/constellation_web.wasm

# From a directory containing the three checkouts
xous-dev-toolkit/bin/integrate --grade --xous-root xous-core precursor-constellation
(cd xous-core && cargo xtask run constellation)
```

For Renode use the Xous cross toolchain and a disposable development checkout. After a hosted build an empty `target/SVD_PATH` can prevent image creation. Rerunning the UTRA build script regenerates the device description.

```sh
(cd xous-core && touch utralib/build.rs && cargo xtask renode-image constellation --feature pddb/smalldb --no-verify)
(cd xous-dev-toolkit && python3 scripts/renode_capture.py --xous-root ../xous-core --app constellation --script ../precursor-constellation/capture.py)
```

The image command is for emulation only. See [verification](docs/verification.md) for the emulator wrapper used here and what remains untested. No prebuilt device image is distributed.

## Model and records

The centered disk has diameter `f × 2 tan(θ/2)`. The original width sets the pixel scale. Each edge reserves its own margin. Fit decisions use full precision. For example, at 5% the mathematical limit is 1536.663 mm and the largest whole millimeter choice is 1536. The visual calculator uses a nominal 203.2 mm aperture and 2032 mm focal length.

The app holds up to 48 v1 records per book, each with a random ID, model and profile revision, units, original prediction, optional measurement, parent and separate annotation. A note may use up to 320 UTF-8 bytes. The Xous book enumerates individual PDDB keys on open. A worker uses Appkit’s spare key, sync and readback. The browser uses origin-local storage. Each new rehearsal gets a separate browser entry. A write failure keeps the draft and withholds the receipt. No remote backup exists.

The browser book downloads PNG, Markdown and JSON. To inspect a JSON plate offline, run the following from this repository.

```sh
cargo run --manifest-path core/Cargo.toml --example plate < docs/sample.json
```

Only import records from a trusted source. Structural and arithmetic consistency checks do not prove authenticity. There is no approved physical PDDB transfer or automatic sync to Tyler.app. The versioned files leave that integration separate from the interactive tool.

Apache-2.0. The repository includes a small packed brightness map derived from the portal illustration. The full website illustration stays on the shelf.
