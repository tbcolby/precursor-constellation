# Verification · 27 December 2026

These checks cover the implementation through `4e6b329`. The [build guide](../README.md#build-and-verify) includes the host, WebAssembly and Xous commands.

| Gate | Result and evidence |
|---|---|
| Rust core | Eight tests passed, including 1,020 independent optical vectors, all saved-profile round trips, truncation at every byte, future schemas, frozen drafts, failed saves, duplicate IDs, cancellation and late receipts. The CSV is test input only. Rust 1.88.0 passed formatting and strict Clippy. |
| WebAssembly | Rust 1.100.1 for `wasm32-unknown-unknown`, locked dependencies and local path remapping. Both Node and Chromium passed 1,020 cases and eight replay events. Largest absolute difference divided by max(1, absolute reference) was 1.59 × 10⁻¹⁶. SHA-256 of the module was `bdea8a06f69d1f2b68c3ba2d5e1c56a6665cd0c3850a57494d13a8d153df1f36`. |
| Xous | Arm64 macOS build host, toolkit `1edf61b`, Xous `31fbe23`, Xous toolchain 1.98.1. Toolkit grade passed with zero app warnings, eight tests and zero lint findings. The final local grade regenerated the GAM table and repeated all checks. The toolkit’s CI compiler is 1.88.0. |
| Renode 1.16 | The app executable was 738,512 bytes, the development loader 1,308,648 bytes and the whole Xous image 6,987,816 bytes. Cold boot, injected keys, restart with the same disposable flash, child record and return to the app all ran. The top status strip belongs to the emulated OS. It can display development gateware warnings. |
| Plate | [PNG](sample.png), [JSON](sample.json) and [Markdown](sample.md) share one simulated ID. The Rust host example reopened the exported JSON. It also refused an unsupported version. |

## Repeat the saved-frame check

Use a disposable Renode store. The test run used a local serialized runner with the Xous PDDB CI boot script, virtual keyboard, LCD capture and the [capture plugin](../capture.py). The runner owns one emulator at a time. The plugin handles the opening views. The remaining steps below can be performed with the keys.

1. Select Constellation from the application menu. Compare [Try](try.png) to [Right](sigma.png), then F1. Return with F4. Test the Sony preview by going Left, Down, Right.
2. Reset the frame with R. Press T, enter 4600, confirm the geometry with F2 and test with Enter. F4 returns to the frame. F3, type `drift` and press Enter. Switch to 600 mm and check the original in the book.
3. Return to the frame. L, F1, F2, type `cloud` and press Enter. Terminate the emulator. Keep its simulated storage. Restart and press F4. The [book](restarted.png) must show the original 2032 mm plate, its note and the candidate measurement.
4. Enter restores a copy. L opens the stale rehearsal. F3 shows [one pending copy](pending.png). F3 applies [its receipt](verified.png). There is still one local note. The receipt does not acknowledge that note.
5. Return with F4. Select Moon, change it by 5 mdeg and keep a [child](child.png). The [parent](parent.png) must retain its 500 mdeg angle and measurement. Leave and re-enter the app. One Right press must still produce one change.

## Limits

Storage is bounded. No migration or deletion runs automatically. The worker checks the storage basis before and after saving. The book has no separately committed index. The app uses Appkit’s recoverable write path. The interrupted-byte tests run on the host and do not establish physical power-loss behavior. Rehearsal age can be unknown, especially after restart. In this synthetic trace a new snapshot establishes twelve captures and a separate receipt verifies number eight. No inference of a real transfer is possible.

No physical device, actual iPhone Safari, telescope, camera or external transport was used. There is no supported handheld export bridge in this version. The next device check is an operator-approved installation on a development Precursor, then the same save, suspend and restart sequence using a disposable basis. No flashing instructions or firmware are part of this release.

A second emulator image used test-only fault injection in its disposable build tree. It supplied an [unavailable basis](locked.png), then wrote a future version to the simulated book. The [read-only error](schema.png) remained on retry. A byte comparison inside the test image checked that the unknown record survived. No injection is in the source distributed here.
