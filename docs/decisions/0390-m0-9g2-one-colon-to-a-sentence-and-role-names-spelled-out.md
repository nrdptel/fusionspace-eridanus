# ADR-390: M0.9g2: one colon to a sentence, and role names spelled out (2026-11-29)

- **Status:** accepted; builds [M0.9g2][m0-9g2] by [ADR-389][adr-389] decisions 1 and 4; moves two rows of the design audit from "not met" to "met"
- **Summary:** What `hpr` says holds one colon to a sentence, in its messages, its examples' output and its plots' words. A role's short name is spelled out where a page, a README or an example's output first uses it. This record gives the readings the checks use beyond ADR-389 §4 and how the messages were brought under the rule.

[m0-9g2]: ../decisions-and-roadmap.md#m0-9g2
[adr-389]: 0389-m0-9g-in-seven-the-command-lines-words-then-the-digits.md
[writing]: ../writing.md
[audit]: ../research/design-conformance.md
[i973]: https://github.com/nrdptel/fusionspace-eridanus/issues/973
[i1681]: https://github.com/nrdptel/fusionspace-eridanus/issues/1681
[i1682]: https://github.com/nrdptel/fusionspace-eridanus/issues/1682
[i1684]: https://github.com/nrdptel/fusionspace-eridanus/issues/1684

**Context.** [ADR-389][adr-389] §4 says what a sentence is for the colon rule ([#973][i973]): a
diagnostic's label isn't part of it, a clock time's and an address's colons aren't punctuation,
and everything else counts. A survey run by hand (not committed) on November 29, 2026, with that
reading, found 41 lines of the census of `hpr`'s messages with two or more colons in a sentence,
and more in the examples' output. Nine of the 41 were no sentence's colons: a Rust path (`f64::MAX`), a time
format (`{h:02}:{m:02}`, which the census reads as two placeholders), a URL's query
(`type=TEXT:CSV`). The rest were real, and most came from one habit: context put first and set
off by a colon (`{path}: not a weather profile: {error}`, `drag: issue #67: …`), so that a
message whose own words hold a colon carries two.

[#1681][i1681] found the role names spelled out by hand on two pages, left short on three, and
short in seven of `hpr`'s trust notes, which every example that ends in a note prints.

**Decision.**

1. **A name's colon isn't punctuation.** Beyond ADR-389 §4, a colon with no space after it and a
   letter, a digit, a colon or a slash against it on each side is part of a name: `arXiv:1109`,
   `f64::MAX`, `hh:mm:ss`, `TEXT:CSV`. A colon that ends a clause has a space or the line's end
   after it. A colon with a placeholder on each side, as the census reads a literal, is a time
   the code formats. The census sets each placeholder off with spaces, so it can't tell
   `{h}:{m}` from `{a}: {b}`. One literal of the 41 had a real colon between two placeholders
   (`… doesn't settle their unit, {why}: {evidence}`): this reading counts it one short and passes
   it. The survey's first reading found it, and it is reworded. A message that a run prints is read
   with its values in it, so an example's output still shows such a colon. The larger gap is a
   colon a placeholder's value brings (`{name}: {error}`, where the error holds one): the census
   can't see it, and only the paths the examples run show it. A review found two such messages on
   paths no example runs, and both are reworded: a motor name that matches several motors no
   longer puts the name before the message with a colon, and a design that doesn't hold together
   gives its error first and the refusal after a comma (`… is outside its domain: -0.5 (in
   `Booster`), so the design doesn't hold together`). [#1684][i1684] tracks the rest.

2. **A sentence ends at a line's end, or at a `.`, `?` or `!` with a space after it.** A point
   inside a figure has no space after it. An abbreviation's point ends a sentence here too: that
   can split one sentence in two and miss a colon, never add one. A line of JSON is data: its
   strings are read, each as a line, and its keys aren't.

3. **How the messages hold the rule.** Context moves out of a leading colon:
   - an error's part or stage goes in a bracket at its end, `… is outside its domain: -0.03909
     (in 00000000-…)`, in `hpr-design`'s and `hpr-aero`'s errors and in `hpr sim`'s;
   - in `hpr convert` and `hpr motors show`, a note on a motor in a file, or on a line of it,
     opens with `in` or `on` and a comma, `in F15, the comments' blank lines … were left out: …`,
     and so does `hpr convert`'s note on a part of a design, `in openrocket/rocket/…, …`;
   - `hpr sim` joins a place to its note with a comma alone, the other form the design system
     gives context (`design checks, …`, `<file>, line 3, …`);
   - a warning's subject joins its issue with a comma, `drag, issue #67: …`;
   - a reading withheld for another withheld reading gives that one's reason in brackets,
     `needs the top speed, which is withheld (…)`;
   - the rest were reworded one by one: a clause after `since`, `so` or `as`, or a sentence of its
     own. A plot's marker reads `liftoff at … s; rail exit at … s`.

   The words of a JSON field change where they held such a message (an error's text, a note), and
   no field's name or kind does.

4. **Spelled out is the full name beside the short one, at its first use.** The name in full with
   the short one in brackets after it (`range safety officer (RSO)`, `(the RSO)`, `officer's
   (RSO's)`), or the short one with the name in full right after it, in brackets or after a comma
   (`RSO (range safety officer)`, `the RSO, the range safety officer`). The name in full matches
   in any case, across a line break, with either apostrophe. A page that names the officer in full
   earlier but not beside the first short use fails: the reader can't be sure the two are one
   role. The name in full alone always passes, and so does a page that never uses the short name.

5. **Where the role rule reads.** Every page the site's contents list and both READMEs, as their
   prose renders (code isn't read), and each example's output whole, as a page is. Each output
   is read alone, as a reader sees it, so `hpr`'s trust notes now say "the range safety officer
   decides" in full. The census and the plots aren't read for roles: a message reaches a reader
   inside an output, and that is where the rule reads it. As in ADR-389 §3, a message on a path
   no example runs, and the help text ([#1682][i1682]), aren't read for either rule.

6. **Two audit rows are met.** The [audit][audit]'s *Voice* row was "not met" because no check
   read `hpr`'s colons, and *Names* because no check held the role names. Both now name their
   tests, and the count moves from 34 met and 24 not to 36 and 22. The [writing page][writing]
   states both rules.

**Consequences.** A script that matched one of the reworded messages, such as
`warning: drag: issue #67:` (now `warning: drag, issue #67:`) or `the motor's set delay: 10 s`
(now `the motor's delay is 10 s`), needs its new words. The log-import report's table of unit
decisions keys a note by its words before its first colon or full stop, so a note that now gives its reason
there (`kept as written, since …: …`) counts in a row of its own: three rows split in two, with
their sums unchanged (8 as 1 and 7, 4 as 1 and 3, 2 as 1 and 1). No measured figure moves. The
pages aren't held to the colon rule; ADR-389 asks it of `hpr`'s words only, and a page with two
colons in a sentence still passes.
