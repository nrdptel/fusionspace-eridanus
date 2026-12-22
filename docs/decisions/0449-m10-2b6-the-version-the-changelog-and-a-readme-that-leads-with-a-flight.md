# ADR-449: M10.2b6: the version, the changelog, and a README that leads with a flight (2026-12-20)

- **Status:** accepted; meets [M10.2b6][m10-2b6] ([ADR-412][adr-412] decision 1) and closes [#1444][i1444]; replaces [ADR-164][adr-164]'s README banner; adds no model and changes no tolerance or reference
- **Summary:** The workspace moves to 0.2.0 before release 0.2.0 is out. So the install pages name 0.2.0 as being prepared: a line that names no version still installs 0.1.0, and one that names 0.2.0 fails until the release is published. Those words come out in the commit the release is built from. The changelog's 0.2.0 entry lists the flattering-side sort's 117 issues in three tables, which a test holds to the sort's record. The README's top drops the banner that wore the designation and leads with four lines of a simulated flight's readout. A test holds those lines to the example the README runs further down.
- **Scoreboard:** `interop.largest.openrocket` worse in release 0.3: the 0.2.0 stamp changed the bytes of every `.ork` file HPR Sim writes, so OpenRocket flew the exports again, 151 configurations of 48 designs. That moved the largest apogee change through a round trip from 0.000050% to 0.000058%, under its 0.002% bar and inside OpenRocket's own spread from run to run, which one configuration flown 45 times put at 0.00051% (the `.ork` page). No model changed. The scoreboard names the next release after the workspace's version; the change ships in 0.2.0. Amended 2026-12-22: the 0.2.1 stamp changed the bytes again, and OpenRocket's flights of the same 151 configurations moved the cell on from 0.000058% to 0.000099%, under the same bar and inside the same spread; that ships in 0.2.1.

[m10-2b6]: ../decisions-and-roadmap.md#m10-2b6
[adr-162]: 0162-the-suite-and-its-releases.md
[adr-164]: 0164-the-fusionspace-product-system.md
[adr-385]: 0385-m7-3g2-a-second-rule-passes-every-row-and-fails-a-class.md
[adr-410]: 0410-the-site-checks-on-any-runner.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[sort]: ../research/flattering-side-sort.md
[i462]: https://github.com/nrdptel/fusionspace-eridanus/issues/462
[i504]: https://github.com/nrdptel/fusionspace-eridanus/issues/504
[i585]: https://github.com/nrdptel/fusionspace-eridanus/issues/585
[i1444]: https://github.com/nrdptel/fusionspace-eridanus/issues/1444
[i1788]: https://github.com/nrdptel/fusionspace-eridanus/issues/1788
[i1790]: https://github.com/nrdptel/fusionspace-eridanus/issues/1790

**Context.** [ADR-412][adr-412] set M10.2b6's *done when*: the workspace at 0.2.0 in every crate,
the Python package and the pages' file names. It also asks for the changelog's 0.2.0 entry, its
gaps listing every issue [the sort][sort] finds flattering, mixed or of unknown sign, with
[#462][i462], [#504][i504] and the fit's drag interval ([ADR-385][adr-385]), and checked by
`cargo test -p xtask`. The install pages must say how to install 0.2.0 on each of six systems.
[#1444][i1444] must close with a README top that meets its *done when*, and
`cargo publish --workspace --dry-run` must pass. Three facts shaped how:

- **The release isn't out, and won't be when this merges.** The emulated flyers' pass
  ([M10.2b7](../decisions-and-roadmap.md#m10-2b7)) and the checklist
  ([M10.2b8](../decisions-and-roadmap.md#m10-2b8)) come after this increment, and only Neer
  publishes ([ADR-162][adr-162] §2).
- **The product system's front level** (`principles.md` at the pinned `dd7552f`, *Three levels*
  and §7): the top of a README leads with the product's own output, keeps the designation for the
  about page, and says its status in words. The README opened with a banner that wears the
  designation, then a status in the drawing word RELEASED.
- **The sort's record changed after it was made.** Three of its 117 rows have closed without a
  fix that removes the error: [#1788][i1788] and [#1790][i1790], whose warnings were sharpened, and
  [#585][i585], which sized the bias a smooth finish leaves and whose error #18's warning still
  names.

**Decision.**

1. **0.2.0 is named as being prepared.** The workspace, its crates and the Python package say
   0.2.0, as do `hpr --version` and every file HPR Sim writes. The pages give each install line
   with the version, such as `pip install fusionspace-hpr==0.2.0`, and *Getting started* names each
   system's archive, such as `fusionspace-hpr-0.2.0-aarch64-apple-darwin.tar.gz`. Each install page
   says the release is being prepared. Until it's out, a line that names no version installs 0.1.0,
   and one that names 0.2.0 fails. The changelog's entry is headed `0.2.0 (being prepared)`. The
   READMEs ship inside the crates and the wheels, and a published file can't be changed. So these
   sentences and the heading's date change in the commit the publishing dispatch builds from, as a
   step of the release's checklist, not after it.
2. **The README's top leads with a flight.** Under the title come a sentence and four lines of
   what `hpr sim` prints for the guides' Level 1 rocket: its apogee, rail exit speed, descent and
   top speed. The sentence says the flight is simulated. Then come what HPR Sim is, the badges and the status in words. Each lead line must be a line the
   README's own example of that command prints, which `cargo xtask cli` rewrites, so a change
   that moves the flight fails the test until the lead moves too. The lead takes the readout's
   lines of at most 80 characters, which the writing guide's plain block allows. The banner goes: the designation
   stays in the *License* line, the site's about box and `hpr --version`. Its image files stay
   under `.github/brand/` with the social preview.
3. **Status in words in both READMEs.** The Python package's README is its front on PyPI, so it
   says its status in words too, and the release test fails a drawing word in either.
4. **The changelog's gaps are the sort's rows, all 117,** in a table for each sort with the number
   each bears on and which way it errs, from the record. The three closed rows stay, named in
   a sentence, since each still warns. A test holds each table to its sort's rows in order and
   checks its count, #462, #504 and the fit's drag interval. The entry is written by hand once and
   not regenerated: a release's notes describe it as it shipped.
5. **The round trip is flown again.** The `.ork` files HPR Sim writes carry its version, so
   each export's digest changed, and the check that OpenRocket flew the file HPR Sim writes today
   failed. OpenRocket flew the exports again, 151 configurations of 48 designs, and the report and
   the scoreboard were written from that run.
6. **The dry run runs in CI.** The `Release` workflow, dispatched with *publish* off on this
   increment's branch, runs `cargo publish --workspace --dry-run --locked` in its `crates` job, on
   a clean runner as the publishing job would.

**Alternatives considered.**

- **Keep 0.1.0 on `main` until the release.** Rejected: [ADR-412][adr-412] decision 2 puts the
  version before the flyers' pass, whose files are built at the release's version.
- **Lead with the plot.** Rejected for now: `sim-plot.svg` is 2,004 px tall, and a crop of it
  would be a second figure to keep current.
- **Generate the gaps' tables with `cargo xtask`.** Rejected: the record keeps changing as
  issues are worked, and the notes should not.

**Consequences.** M10.2b7's flyers start from files that say 0.2.0. The sentences that say
0.2.0 is being prepared must come out before the publishing dispatch, in M10.2b8's checklist,
since the READMEs in the published crates and wheels can't be changed after it. [ADR-164][adr-164]'s consequence that the README opens
with the banner no longer holds.
