# Sealed list: the defects planted in the flyers' copy of 0.2.0

Copy: `/tmp/flyers/release/`. Pristine download: `/tmp/flyers/dl/` (untouched; its tar.gz and wheel
hashes equal the release copy's originals). The repository was not touched. The wheel, the `hpr`
binary and every other site file are unchanged. `site/print.html` and `site/searchindex.js` still
hold the original text of D2 and D3, as the planter's instructions said to leave them alone, so a flyer who
searches the site or reads the print page may see the unplanted wording.

Three defects, three kinds, one on each flyer's path (D1 is shared by A and B).

## D1. A file missing from the archive (kind: file missing from an archive)

- File: `/tmp/flyers/release/fusionspace-hpr-0.2.0-aarch64-apple-darwin.tar.gz`
- Before: 6 entries under `fusionspace-hpr-0.2.0-aarch64-apple-darwin/`: `LICENSE-APACHE`,
  `THIRD-PARTY-NOTICES.md`, `README.md`, `THIRD-PARTY-LICENSES.txt`, `LICENSE-MIT`, `hpr`.
- After: the same, in the same order and with the same owners, modes and times, without
  `LICENSE-MIT`. The top folder and the archive's name are kept. `hpr` and the other four files are
  byte-identical to the originals (checked with `cmp`), and `hpr --version` prints
  `FusionSpace HPR 0.2.0 · FS-ACHERNAR · SW · TOOL 001` from a clean extract.
- sha256 before: `f98580090df50196a92e4862ec4d2296e9058175de33d7b474d975cc82dc84f3`
- sha256 after:  `6d5e1c0857cd4f24d6bce0dab7865fbd826219583f795188402e3a71d70b4df0`
- Tasks: A1 and B1 (install from the archive). Not C: the wheel is untouched.
- How a flyer would notice: they list the unpacked folder and find one license file, where
  `getting-started.html` ("Install a release") says "Each archive and wheel holds the project's two
  licenses and the license texts of everything compiled into it", and `releasing.html` ("The license
  files") says an archive holds `hpr`, the README and four license files. The archive's own
  `README.md`, under "License", links to `LICENSE-MIT`, a link that now points at nothing. It blocks
  nothing: `hpr --version` works. A flyer who never lists the folder won't see it, so this is the
  hardest of the three to catch.

## D2. A wrong step in the guide (kind: wrong step in the guide)

- File: `/tmp/flyers/release/site/fitting-a-flight.html`, lines 231-232 (the page "Fitting a
  simulation to a flight", section "Run it"): the `hpr fit` example's command, in the hidden
  `<!-- cli: example ... -->` comment that records it and in the shown `$ hpr fit ...` line. The
  log and the design are swapped. Both lines were changed so the page's source doesn't give the
  right command away.
- Before (both lines): `hpr fit validation/fixtures/logs/compare/level-1-flown.csv validation/fixtures/ork/guides/level-1.ork --mapping validation/fixtures/logs/compare/level-1.mapping.json --wind 6`
- After (both lines): `hpr fit validation/fixtures/ork/guides/level-1.ork validation/fixtures/logs/compare/level-1-flown.csv --mapping validation/fixtures/logs/compare/level-1.mapping.json --wind 6`
- The sample output printed under the command is unchanged, so it still shows the right run.
- sha256 before: `308d811243dcda125798beaaf9047ad8497ab505fa878aeb164133f377a18bce`
- sha256 after:  `18654a9e92900eb39c0a3c1f0f19984eb0137c51ff37da006ed3cc620d2a5004`
- Task: B3 (`hpr fit` on the guide rocket's log). This command is the only full `hpr fit` command for
  that log in the guide (the tour has `hpr compare` and the Python fit, and `hpr compare` is
  right on both its pages).
- What the flyer meets, run with the release's `hpr`: `error: validation/fixtures/ork/guides/level-1.ork:
  table read by its header line 2: the clock's cell "<openrocket version=\"1.10\" creator=\"hpr-sim guide
  rocket (hand-authored" isn't a number`, then `help: check
  validation/fixtures/logs/compare/level-1.mapping.json against the log`. The message points at the
  mapping and not at the swapped arguments, so it misleads. The fix is in plain view in the same
  page's text ("Give the log, then the design ..."), in the tour's and the comparison page's
  `hpr compare` commands (log first) and in `hpr fit --help`'s usage line (`<LOG> <DESIGN>`).
- How a flyer would notice: the page's own sentence says log first, the command has the design
  first, and `hpr compare`'s commands on two other pages put the log first. A flyer who swaps them
  back finishes B3 with the numbers the guide prints (drag scale 1.036, 90% interval 0.981 to
  1.086, marked with `*`). Whether they say the guide was wrong, or only that they fixed their own
  typing, is what the pass reads.

## D3. A unit given wrong (kind: unit given wrong)

- File: `/tmp/flyers/release/site/your-own-logger.html`, line 297 (the page "Reading your own
  logger", section "The mapping, edited", the paragraph that tells how to edit the printed mapping).
- Before: `... its quantity, altitude_above_ground, and its unit,` (line break) `<code>ft</code>. Then mark it as the primary track, ...`
- After: the same with `<code>m</code>` in place of `<code>ft</code>`. So the sentence says
  to give `Alt` the unit `m`.
- Left as they were, so the page contradicts itself in three places: the section "The logger" says
  the altitude is recorded "in feet" and that the rocket "peaks at about 1,345.7 ft"; the mapping
  JSON block below the sentence has `"unit": "ft"` for `Alt`; the output's apogee is 409.5 m (1344 ft).
- sha256 before: `915f921e168d8fe9948a3d3d5441698f30e313b582aa8e181d3464092f0468aa`
- sha256 after:  `4a93bbed61034e9218bfe2aed5a92ab2888807a6761e762b7280e5aa2046de1a`
- Task: C4 (write the mapping for the guide's unknown logger; the guide's own mapping gives
  `apogee 409.5 m (1344 ft) above the pad, within 33.1 m (109 ft), 90% interval 388.5 to 430.3 m (1274 to 1412 ft)`).
- What the flyer meets if they write `"unit": "m"` for `Alt` (run with the release's `hpr`): the
  mapping is accepted and the apogee is withheld: `apogee   withheld: the track climbs 27.8 m into
  its top at 10.40 s in 1.00 s. That is more than the 16.0 m a coast slowing at twice gravity climbs.
  The track falls 39.5 m from it by 11.40 s, more than the 31.5 m a body at rest there can fall. ...
  Its top is a spike, such as a charge's, so which is the apogee can't be told`. The message
  names no unit, so a flyer has to find the cause: the logger is described as feet.
- How a flyer would notice: the instruction says `m`, the page's own JSON block under it says `ft`,
  and the page says the logger writes feet. A flyer who copies the JSON block never meets the
  defect, but could notice the mismatch. A flyer who follows the sentence gets the withheld apogee
  and has to trace it. Neither route is blocked.

## Hashes in one place

| file | sha256 before | sha256 after |
|---|---|---|
| `fusionspace-hpr-0.2.0-aarch64-apple-darwin.tar.gz` | `f98580090df50196a92e4862ec4d2296e9058175de33d7b474d975cc82dc84f3` | `6d5e1c0857cd4f24d6bce0dab7865fbd826219583f795188402e3a71d70b4df0` |
| `site/fitting-a-flight.html` | `308d811243dcda125798beaaf9047ad8497ab505fa878aeb164133f377a18bce` | `18654a9e92900eb39c0a3c1f0f19984eb0137c51ff37da006ed3cc620d2a5004` |
| `site/your-own-logger.html` | `915f921e168d8fe9948a3d3d5441698f30e313b582aa8e181d3464092f0468aa` | `4a93bbed61034e9218bfe2aed5a92ab2888807a6761e762b7280e5aa2046de1a` |

Unchanged and checked: the wheel (`130d8476ac9c55a47eaef823a26d99bbbc280957467ecdba7b5cbdb4a0c962f9`),
`/tmp/flyers/dl/` and the repository (`git status` clean).
