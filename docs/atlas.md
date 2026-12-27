# Constellation · the visual atlas

The [portal](https://colbysdatamovers.com/precursor.html#constellation) opens on the same Moon problem as the handheld. The simulated sensor is the rectangle. The illuminated globe overhead is an illustration with its own motion. It never supplies a phase, star position or observing time. Pause sky stops it. A reduced-motion preference starts the scene still. The simulator remains usable if the entire decorative layer fails.

## Reading the display

The e-paper-style artwork uses a single bit on a 336 × 536 Precursor screen. The system owns the strip above the app. The app measures its remaining canvas. It uses a compass mark, view title, primary result, units, working rows, a supporting figure and four key positions. A heavier border identifies the first action. A short underline in Lab identifies the page. Return with F4, subject to the existing text and shift controls.

Every view has a role. These figures are not additional observations.

| Surface | What to look for |
|---|---|
| Frame | Dithered disk, dotted continuation outside the sensor, margin corners and a moving cursor |
| Math | Optical axis and focal plane schematic on both pages |
| Solve | Nominal disk against sensor height. Use the numerical limit when close |
| Compare | Two bars show the disk height fraction in Canon then Sony order |
| Test | The disk chord illustrates the nominal case. The estimate and residual use the entered number |
| Visual | Optical path sketch with magnification and exit pupil above |
| Keep | A landscape marks the local book. Note length remains visible |
| Book | Illustration on the empty, unavailable and populated states |
| Review | The same book mark accompanies frame provenance and paged notes |
| Note | Link receipt strip stays visible while writing a rehearsal note |
| Help | Direction key diagram and keyboard map |
| Link | Twelve positions. Top hatching means seen, bottom means verified. Underline marks the file under inspection |
| Plan | Bars follow the six focal lengths in display order, longest first |
| Drift | Centering guide. The two signed clearances remain authoritative |
| Mosaic | Corner marks enclose the diagram. Heavy outline selects a tile. Hatching marks lost area |
| Lab | Eight positions described below |

Bar lengths use a common scale **within one chart**. The largest value or 1, whichever is larger, spans the ruler. The small disk and the height guide each bottom out at one display pixel. Read values from the table. The engravings do not add precision. Long non-ASCII notes retain the previous fallback glyphs in the native viewer. Their original stored text is unchanged.

## Lab, in order

1. Plans labels each number A or B. Hatching compares worst single losses.
2. Risk locates the most damaging single loss.
3. Outages shows the union of all uncovered regions.
4. The deadline diagram hatches regions outside the completed sequence.
5. Panel limit compares B's count with the ceiling. The text describes the proposed replacement.
6. Size range uses low, nominal and high counts.
7. Interrupted combines outages with a deadline.
8. Field code shows one track per digit, zero at the top. The bracketed digit has keyboard focus.

## Design boundary

[Etch](../core/src/etch.rs) is a bounded line drawing, with a 288 × 72 coordinate space and caption. It goes through the same reducer as the screen text. The sensor and tile diagrams retain their specialized renderers. The web atlas enlarges the component relevant to the active **instrument**, even if the observer browses a different chapter. Selecting a lesson is separate from trying it. Enlarge plate opens a keyboard-isolated dialog. Escape dismisses it. The orbit scene does not read the field book.

For a future Apple interface, keep the drawing as a portable thumbnail or accessibility reference. Use the study and original records for any new numerical work. A client can scale or recolor a diagram without reimplementing the experiment. Keep timeline transitions, shader effects and illustrative artwork out of the scientific record.
