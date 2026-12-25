# ADR-464: A delay typed after a motor's name (2026-12-24)

- **Status:** accepted; amends [ADR-302][adr-302] §1's comparison of names; changes no motor, file, model, tolerance or reference
- **Summary:** The catalog dropped every hyphen from a motor's name, so `hpr sim --motor "AeroTech G12-5"`, a G12 with a 5 s delay, flew the G125T. A hyphen or a space between two digits now counts, in every lookup. A name typed with its delay is refused with the motors it means and the delay to give apart (`--motor H128W --delay 14`, not `H128W-14`), not flown with the delay dropped. `A8-3`, Quest's designation and an Estes A8 with a 3 s delay, is refused as ambiguous.

[adr-302]: 0302-every-motor-by-name.md

**Context.** Flyers write a motor with its delay after it: `G12-5`. [ADR-302][adr-302] compares names
with every space and hyphen left out, so that `J-360` finds the J360 and `K 940` the K940. The
delay's digits then join the thrust's, and `G12-5` is the G125T, a motor of about twelve times the
thrust.

A sweep typed every designation and common name in the catalog with each delay from 0 to 30 s, and
`P`. 37 names found a motor that isn't of that name. 31 of the 37 found it alone, so `hpr sim --motor` took
it and said nothing: `H14-8` the H148R, `I59-9` the I599N. With the maker's name first, 11 found a
wrong motor, `AeroTech G12-5` among them.

**Decision.**

1. **A hyphen or a space between two digits counts.** Case, and every other space and hyphen, still
   don't. `J-360`, `K 940` and `1266j760 19a` find what they did. `hpr_motor::catalog::same_motor_name`
   is the one comparison, and every lookup uses it: by hand, by maker, for a design file, for a
   mount's bore, and in the smaller catalog a design is read with.
2. **A name with its delay is refused, not flown.** `Catalog::find_less_delay` takes the delay off a
   name that finds nothing, and names every motor that is left. `J360-15A` names both of Cesaroni's
   J360s, as the 38 mm one, which `J360` alone finds, has no such delay. The refusals of `hpr sim --motor`,
   `hpr motors show` and `hpr convert` list them, `hpr sim`'s with the command to type. So does the
   library's new error, `Error::DelayInName`. Flying the motor at once would be shorter. But a lookup
   returns a motor with no delay set. A delay dropped with nothing said is a charge that never fires.
   Where the catalog lists no such delay, `hpr sim` says so, as the command it gives would fly a charge
   that a plugged motor hasn't got. It doesn't refuse the delay, since a file can list fewer than are sold.
3. **It is refused before ThrustCurve.org is asked.** Its search leaves a delay off too, and answers
   `H14-8` with the H14ST. The motor would fly with no charge, and only with a network connection.
4. **A designation that ends as a delay does is no reason to pick a maker.** Quest's catalog has an
   `A8-3`. It is also how a flyer names the Estes A8 with a 3 s delay. ADR-302 never picks one maker
   over another, so `A8-3` now names Quest's A8-3, the Estes A8 and Southern Cross's SCR-A8, and is
   refused as ambiguous. Another maker's motor counts only where its file lists that delay. `B4-4` is
   the one other such name today.

**Consequences.**

- A designation that ends with its own delay, such as `168H54-10A`, still finds its motor and flies with
  no charge until `--delay` is given, as before.
- Two selectors change: `Quest A8-3` and `Quest B4-4`, where the designation alone was enough.
- `Quest B4-4` is Quest's motor of that designation, though Quest also has a `B4` listed with a 4 s
  delay. No other name finds the first, so it keeps its own.
- A designation typed without a hyphen it has between two digits, such as `1266J76019A`, is no longer
  found. 242 designations have one.
- No motor in a `.ork` file changes. The 22 motors of the repository's 20 files, and those of every
  public file checked outside it, find what they did.
- `S`, `M` and `L`, the short, medium and long delays of some older motors, are read as delays too.
  One after a common name can still be another motor's designation: `G75-M` is AeroTech's G75M, as it
  was. 24 common names do this with an `S` or an `M`, mostly where the letter is the propellant's.
