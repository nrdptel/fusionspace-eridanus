# ADR-389: M0.9g in seven: the command line's words, then the digits (2026-11-29)

- **Status:** accepted; splits [M0.9g][m0-9g] into M0.9g1 to M0.9g7, each with its own *done when*, M0.9g's own *done when* whole across the seven, as [ADR-296][adr-296] §2 allows; M0.9g1 is built with it; moves one row of the design audit from "not met" to "met"
- **Summary:** A survey found M0.9g bigger than a session: #973 needs three checks on what `hpr` prints and draws, and #966 needs a check that knows each figure's kind, then every page brought under it. M0.9g1 holds what `hpr` says to the pages' rules for dates and joined names, in the code's messages, in real output and on the plots. M0.9g2 holds its sentences to one colon and role names to being spelled out, M0.9g3 its tables' heads, and M0.9g4 to M0.9g7 build the digits check and bring the pages under it, group by group.

[m0-9g]: ../decisions-and-roadmap.md#m0-9g
[m0-9f]: ../decisions-and-roadmap.md#m0-9f
[adr-292]: 0292-the-programs-words-in-four.md
[adr-295]: 0295-the-rest-of-the-words-in-four.md
[adr-296]: 0296-what-the-words-leave-digits-and-the-command-lines-words.md
[digits]: ../research/figure-digits-by-kind.md
[cg]: ../research/cg-known-to.md
[audit]: ../research/design-conformance.md
[writing]: ../writing.md
[i966]: https://github.com/nrdptel/fusionspace-eridanus/issues/966
[i973]: https://github.com/nrdptel/fusionspace-eridanus/issues/973
[i1681]: https://github.com/nrdptel/fusionspace-eridanus/issues/1681
[i1682]: https://github.com/nrdptel/fusionspace-eridanus/issues/1682

**Context.** [ADR-296][adr-296] made M0.9g from what [M0.9f][m0-9f] left: the figures' digits
([#966][i966]) and the words `hpr` prints and draws ([#973][i973]). It said M0.9g can split, as
M0.9f did, if a survey finds it bigger than a session. A survey made on November 29, 2026
found:

- **#973 is three checks, each with its own fixes.** The site's rules read Markdown. What `hpr`
  says is somewhere else: in the string literals of the crates, which the message census reads
  ([ADR-292][adr-292]); in what a run prints, where a placeholder has its value; and in the words
  of the plots. The rule on colons is in no writing rule yet, only in the issue and the
  milestone's text, and the terminal's tables need a reader of their own, since nothing marks a
  head row in piped output.
- **#966 is a check that doesn't exist yet, and then most of the site.** The [digits
  note][digits] gives the rule and a table of what each kind of figure is known to. A check by
  kind has to tell a logged apogee from a simulated one and an error from a share, to leave
  constants and worked examples alone, and to hold a code-to-code bound to a rule of its own
  (decision 5). The note counts 2,045 figures with
  four or more decimals or five or more significant digits on 67 of the 79 pages it read, and
  estimates from a sample that some 130 to 480 figures are a physical value quoted past its
  uncertainty. The accuracy page's cells can't be rounded until the check that
  holds them to the report lets them.

**Decision.**

1. **M0.9g in seven.** M0.9g is met when all seven are. The first three close #973, the last
   four #966. Each *done when* fails on the tree as it stands before its increment.

   - **M0.9g1, dates in words and no joined names in what `hpr` says.** *Done when:* a test
     fails an ISO date in prose and an en dash between two words in three places: every line of
     the message census; the output of every example `cargo xtask cli` runs for the README, the
     command-line page and the guides; and the words of the plots it draws, `hpr sim --plot`'s
     and `hpr compare --plot`'s, outside their title blocks. The command line and the plot pass.
     The audit's *On screens* and *Names* rows name the tests.
   - **M0.9g2, one colon to a sentence in what `hpr` says, and role names spelled out.** *Done
     when:* [the writing page][writing] states the colon rule and what it counts as a sentence
     (decision 4); a test fails a sentence with two or more colons in `hpr`'s messages and the
     plot's words, in the same three places, by decision 4's reading of a sentence; the command
     line and the plot pass it; the audit's *Voice* row names the test. And [#1681][i1681]: a
     test fails a page, a README or an example's output that uses a role's short name (RSO,
     LCO) without spelling it out at or before its first use; the site, both READMEs and the
     command line pass it; the audit's *Names* row names the test.
   - **M0.9g3, the heads of the tables `hpr` prints.** *Done when:* a test fails a column head
     without a label and a unit in a table `hpr` prints, by the rule the site's tables are held
     to ([ADR-295][adr-295]), on every table the examples print and the plots draw; the command
     line and the plot pass it; the audit's *Tables* row names the test; #973 is closed.
   - **M0.9g4, the digits check, on the READMEs and the guides.** *Done when:* the site check
     fails a figure, with a unit or without, that is quoted to more digits than its kind is
     known to, and a figure whose kind it can't tell, by decision 5's rule, in both READMEs and
     on every page the site's contents list outside `physics/` and `format/`, except the
     accuracy page, the validation plan, the evidence page and the records page; those pages
     pass it; the check prints how many figures it read, how many it left alone and why, and
     how many are of a kind with no sourced uncertainty; the writing page gives the rule and
     its table.
   - **M0.9g5, the digits of the pages that quote the report.** *Done when:* the check holds the
     accuracy page, the validation plan and the evidence page; it fails a code-to-code bound (how
     far two codes agree, such as "within 1e-9") quoted to more than one significant digit, on
     every page it holds; a results cell may be the report's figure rounded to its kind's place
     (0.1 point for an error, one digit outward for a code-to-code bound), and a figure rounded
     that way still traces to its report; the three pages pass.
   - **M0.9g6, the digits of the model pages.** *Done when:* the check holds every page under
     `physics/`, and they pass it.
   - **M0.9g7, the digits of the format pages and the records page.** *Done when:* #966 is
     closed: the check holds every page the site's contents list and both READMEs, with no page
     left out and no figure's kind untold, and they pass it; the audit's rows that name #966
     name the check.

2. **What M0.9g1 reads, and what it leaves in ISO form.** The rule is the design system's
   ("`October 4, 2026` in prose; `2026-10-04` in tables, file names, title blocks and data"),
   read by the function that reads the site's pages for it.
   - **Prose:** a message, a note, a readout line and a sentence carried in a JSON string. A day
     named there is in words.
   - **Data:** a JSON string that is the date and nothing else, on a line of JSON, the plot's
     title block, and a file `hpr` exports (the comment it writes into a motor file, a KML
     description). The rule itself says logs and exports use ISO 8601.
   - **A time of day with its zone** (`2025-06-21T15:30:00Z`) stays as it is. It is the form
     `--time` takes, so a reader can paste it back, and the site's rule doesn't match it either.
     This is a choice, not a measurement: the system's rule on clock times is written for a
     device's screen, and a terminal that echoes a UTC time in the flag's own form reads as data.
   - **The command as typed** (`$ hpr …` in an example) is the reader's input, not `hpr`'s words.

3. **What M0.9g1's check can't see.** The census reads literals, so a date reaches it only where
   the code spells one out; it found one such message, in the workbook reader's notes. A date a
   message takes from the catalog shows only in a run. The examples' output found five more
   places, and reading the code beside them found a sixth, on a path no example runs (a check
   for updates that fails). All six print the bundled catalog's date. A date that reaches a
   sentence on another path no example runs would pass unseen. Each of the six now goes through
   one function, which has its own tests. The help text isn't read either: it comes from doc
   comments and attributes, which the census doesn't read, and no example prints it. Its
   snapshots hold no en dash, and no date but a time of day with its zone ([#1682][i1682]).

4. **M0.9g2's sentence.** The label a diagnostic opens with (`error:`, `warning:`, `note:`,
   `help:`) is not part of its sentence: the terminal sets it apart in weight and color, as a
   table sets a head apart. A clock time's colons and an address's aren't punctuation. Everything
   else counts, the prefix that names an input (`flight.csv: line 3: …`) included: the design
   system's rule for output is that context follows "a comma or a colon", one of them.

5. **The digits rule.** The check is built on the [digits note][digits]'s Rule G, with the
   note's table of kinds as its data, each row with its source, and the CG and margin rows as
   the [CG note][cg] sources them.
   - **A figure of a known kind** fails when it has more decimals than the GUM's ceiling allows
     for its kind's uncertainty (Rule G: with u the uncertainty and k the floor of its base-10
     logarithm, more than 1 − k decimals). A unit isn't needed: a drag coefficient and a Mach
     number carry none, and the table has a row for each.
   - **A code-to-code bound** has the note's §3 for its rule, as [#966][i966] asks: one
     significant digit, rounded outward. A bound quoted to more fails. The agreeing values, if
     shown, are code output in code formatting.
   - **A figure whose kind the check can't tell** fails too, until it is given a kind or the
     committed list of what is left alone covers it, with the reason. A line of that list names
     its figures one by one or by a pattern a reader can check (a count of things, a version, a
     page number), never "the rest". The note suggests printing such a figure. Failing it is
     this record's choice, so that no increment passes on figures the check never placed.
   - **A kind with no sourced uncertainty** can't fail on its digits. The check prints each
     such kind and how many figures it holds, and each names an open issue for its source, so
     the gap stays in sight.
   - **Left alone, each counted:** code, constants on a sourced list, worked examples and
     identifiers.

6. **The order.** The command line's words go first because they are small and ship in release
   0.2's binary. The digits check goes before its pages because the pages can't be fixed against
   a rule no tool applies. The pages that quote the report go before the model pages because
   they hold the numbers a reader is most likely to act on.

7. **One audit row is met.** *On screens* was "not met" for one reason: no check read `hpr`'s
   words for dates. M0.9g1's tests read them on the command line and the plot, so the row now
   reads "met" and names the tests. *Names* names its tests too, for joined names, and stays
   "not met": its section also asks that a role's name be spelled out once per page, and three
   pages and `hpr`'s notes say "RSO" without that ([#1681][i1681], in M0.9g2). *Names* also
   lists the README's banners, which are pictures no test reads: their words (the designation,
   the name and one line, from `.github/brand/project.json`) were read for this record and
   hold hyphens and middle dots, and no en dash. The audit's count moves from 33 met and 25
   not to 34 and 24.

**Consequences.** `hpr` writes the bundled catalog's date as `October 28, 2026` in its motor
line, its motor list, its notes and `hpr motors update`, and the workbook reader's note names its
two limits in words. A script that read the date out of those sentences should read a JSON
field instead, and those are unchanged: `as_of` in the `source` of each motor that came from
the catalog, in `hpr sim --json`; `catalog_as_of` in the `.meta.json` file `hpr sim` writes
beside an export; and `captured` in `hpr motors list --json` and `hpr motors update --json`.
`hpr motors show --json` has no field for the date, only its note's sentence. `cargo xtask cli`
draws `hpr compare --plot`'s figure too, so its words are read. The roadmap's queue keeps one
line for M0.9g, and release 0.2 follows its seventh increment.
