# ADR-396: M0.9g5: a code-to-code bound to one digit, and a difference between codes apart from it (2026-12-01)

- **Status:** accepted; builds [M0.9g5][m0-9g5]'s rule from [ADR-389][adr-389] decision 5 and the [digits note][digits]'s section 3; amends [ADR-393][adr-393] decision 3, which placed every difference taken against another code with the code-to-code agreements; adds a kind with no sourced uncertainty to the table, for [#1694][i1694]
- **Summary:** A bound on how far two codes, or two runs of one code, agree ("within 0.019 m (0.062 ft)", "at most 3.5e-6") is now held to one significant digit, rounded outward, as the digits note asks. A signed difference between two codes' results ("apogee −37.93% to +13.80%" against OpenRocket) is not a bound, and rounding it outward to one digit would write +20% for +13.80%. So the check tells the two apart by the words before the figure, holds the bound, and gives the difference a kind of its own with no sourced uncertainty yet.

[m0-9g5]: ../decisions-and-roadmap.md#m0-9g5
[adr-389]: 0389-m0-9g-in-seven-the-command-lines-words-then-the-digits.md
[adr-393]: 0393-m0-9g4-the-digits-check-and-the-pages-in-seventeen.md
[digits]: ../research/figure-digits-by-kind.md
[i1694]: https://github.com/nrdptel/fusionspace-eridanus/issues/1694

**Context.** M0.9g5's *done when* (ADR-393 decision 1): the check fails a code-to-code bound
quoted to more than one significant digit on every page it holds, it holds the validation plan
and the evidence page, and every page it holds passes. The digits note's section 3 gives the
rule: agreement between codes is a verification result, which says the codes compute alike, not
how far either is from a flight, so "agrees with OpenRocket within 1e-9 relative" is a bound,
one significant digit, rounded outward (ISO's rule B.5).

ADR-393 decision 3 placed a difference taken against "another code or run" in the same kind.
Built that way first, on main's pages before this increment's edits, the rule read 239 figures
as agreements on the nine files already held and the two this increment brings in, and failed
65 of them on the nine. Many were not bounds. The README's census table gives the apogee's
spread against OpenRocket as "−37.93% to +13.80%", and the stability page said HPR Sim's margin
reads 0.07 calibers above OpenRocket's on two examples. Those are
results: how far one code's answer is from another's, each on its own model. Rounded outward
to one digit, +13.80% becomes +20% and +10.30% becomes +20%: a wrong number, not a rounder one.
Section 3's rule is for a bound, which outward rounding keeps true.

**Decision.**

1. **A bound and a difference, told apart by words.** A code-to-code figure is a bound when the
   word before it is `within`, `most` (`at most`), `under`, `below` or `tolerance`; `to` after
   `up`, `agree`, `agrees` or `agreed` (`up to 4%`, `agrees to 1e-12`); `than` after `less`,
   `fewer`, `smaller` or `lower`, or after a denied `more` or `greater` (`no more than 1%`), but
   never `more than 1%` or `no less than 1%`, which bound from below; `of` after `tolerance`; or `≤` or `<`. In a
   range the first figure's word carries to the second. A figure in exponent form (`1e-9`) is a
   bound. A figure written with a sign is never one. Every other figure the check places as
   taken against another code is a difference.
2. **A bound keeps one significant digit, rounded outward.** A bound with more fails, and the
   message gives it rounded away from zero to its first digit: `0.019 m` allows `0.02 m`,
   `105.0 mm` allows `200 mm`, `2.5e-9` allows `3e-9`. A bound of zero holds no digit and is
   counted with the zeros.
3. **A difference between two codes' results is a kind of its own,** "a difference between two
   codes' or two runs' results, not a bound", with no sourced uncertainty, as the difference
   from a tunnel's or a published figure already is. The check counts and prints it on every
   run, and #1694 asks for its source. A candidate is the GUM's ceiling of two significant
   digits for a statement of uncertainty (JCGM 100:2008 §7.2.6), since the spread between two
   models is one indication of how uncertain either is; no note sizes it yet.
4. **The trace allows the bound's rounding, and only outward.** A page's figure must trace to
   the report its paragraph links. The trace now accepts a bound written as the source's
   figure rounded outward to one significant digit, and it no longer accepts a bound rounded
   toward agreement: the old rule, one rounding half away from zero keeping a decimal, let
   `within 0.1%` trace to a report's `0.12%`, which claims a closer agreement than the report
   shows. A figure with no bound's word before it keeps the old rule.
5. **The two pages come in.** The validation plan and the evidence page leave the check's list
   of pages held later. A count tied to a bound ("within 0.016 calibers on 41 of 53 flights")
   is recomputed at the rounded bound from the report's data, or the sentence is reworded so
   that no count rests on the old threshold.

**Consequences.**

- After the split, and before the pages were edited, 13 bounds failed on the nine files held
  before this increment. Once every page passes, `cargo xtask site --digits` holds 78 bounds to
  one digit on the 11 files it reads and counts 172 differences between codes with the kinds
  #1694 asks sources for.
- The writing page's *Digits* section gives the bound's rule, the words that make a bound, and
  the new row of its table.
- **Unsure:** the words decide, not the meaning. A bound written as "by 0.02 m" reads as a
  difference and escapes the one-digit rule, and a difference written after "within" is held
  as a bound. The second errs toward fewer digits. The first is the flattering side for a bound
  and a review's to catch, as `docs/writing.md` says of every check.
- **Unsure:** "up to" reads as a bound, but a page often uses it for the largest of several
  measured differences. One digit outward can then double the figure: the start page's largest
  difference from a kept code on a dragged sphere, 105.0 mm, would read "up to 200 mm". Where
  the figure reports the largest difference measured, the page says "by as much as 105.0 mm", and the turn rate's 0.01633 deg/s the same
  way. Where the page gives the largest move as a limit a reader can plan by, such as the
  validation plan's tip-off costs, it stays a bound and is rounded outward: 3.765% of the apogee
  reads "up to 4%". The line between the two is a writer's call.
