# ADR-439: A digest-named file flies the catalog's case length, and warns where its own differs (2026-12-17)

- **Status:** accepted; closes [#2067][i2067]; amends [ADR-434][adr-434] decision 3 by saying which case length a file the digest names flies; changes no sort, tolerance or reference
- **Summary:** A `.ork` motor whose digest names a bundled file flies that file's curve and masses ([ADR-434][adr-434]) in the catalog entry's case, as before. For 45 of the digest table's 1,144 rows (44 files, one sitting under two digests), the file's own header gives a length 1 mm (0.039 in) or more from the entry's. Published figures side with the entry's length more often than the header's, so the entry's stays. A design that flies one of them now draws a warning that gives both lengths and which way the margin errs if the file is right. On the largest case, the AeroTech L1500T, the two lengths put a 115 mm (4.5 in) rocket's margin at launch 0.52 calibers apart.

[i2067]: https://github.com/nrdptel/fusionspace-eridanus/issues/2067
[adr-434]: 0434-m10-2b17-in-three-and-the-motors-a-file-names.md
[note]: ../research/digest-file-case-lengths.md
[page]: ../physics/motor.md#the-motor-a-design-file-names
[ork]: ../format/ork.md

**Context.** [ADR-434][adr-434] gave a `.ork` motor the bundled file its digest names, with that
file's own masses. Its case, diameter and length, stayed the catalog entry's, which is the motor's
default file's header (`every_bundled_size_mass_and_delay_is_the_header_s`). A file that isn't the
default can give another length in its own header. HPR Sim centers a motor's mass half its length
forward of the nozzle (`SolidMotor::from_envelope`), so the length decides where the mass sits.

[Issue #2067][i2067] compared half the entry's length with OpenRocket 24.12's launch center of
gravity over the 1,144 rows of the digest table. 46 were 0.5 mm or more apart, 29 one way and 17
the other. The largest was the AeroTech L1500T, 111 mm: its file gives 665 mm and the entry 443 mm.
In 45 of the 46 rows the file's header gives another length. In the 46th, the AeroTech F32T, the
lengths agree, and OpenRocket's own center of mass sits 2.5 mm from mid-case. That is
[ADR-067](0067-curves-come-from-openrockets-own-database-by.md)'s difference in where the weight
sits, which the [`.ork` page][ork] states.

**Evidence.** Each of the 46 was checked on 2026-12-17 against ThrustCurve.org's record, the
maker's figure and the certification record ([the length check][note]). Taking the maker's figure
first, and the certification record where the maker gives none:

| Side the figures take | Catalog | Header | Both | Neither | None found |
|---|--:|--:|--:|--:|--:|
| Verdict, 46 rows | 12 | 9 | 6 | 17 | 2 |
| Certification record alone, 45 rows | 19 | 11 | 7 | 5 | 3 |

Of the 43 rows with a certification figure, the catalog's length agrees in 27, the header's in 18,
and ThrustCurve's record in 34, taking the 1998 letter's 443 mm as the L1500T's figure; on the NAR
list's 665 mm instead, the catalog's agrees in 26 and the header's in 19. The L1500T's header is the likeliest error. The 1998 certification
letter measured 98 × 443 mm, and AeroTech's bare case is 443.9 mm. The NAR list gives 665 mm, the
header's figure. The file's total impulse is 71% of the certified one.

**Decision.**

1. **A file the digest names flies the catalog entry's case length**, as every bundled motor does.
   The entry's length agrees with more published figures than the header's, and the largest gap is
   most likely the header's error. `a_file_the_digest_names_flies_the_entrys_length_and_warns_which_way`
   (`hpr-motor`) pins it: the L1500T's file flies with its mass centered 221.5 mm forward of the
   nozzle, half of 443 mm.
2. **A file whose own header gives a length 1 mm or more from the entry's draws a warning**
   (`DesignCurve::length_warning`, among `DesignCurve::warnings`, which the `.ork` reader adds to
   the design's warnings). HPR Sim places a case of any length with its aft end at the nozzle
   (`PlacedMotor`), so if the file's length is right, the mass sits half the difference farther
   forward (a longer file) or aft (a shorter one) than it flies. The warning gives both lengths,
   that distance and which way the margin errs. Where the lengths differ by parts at the aft end,
   such as a closure one source counts and another doesn't, the mass moves otherwise; the length
   check finds no source that says where the mass sits. A longer file reads it low, the safe
   side; a shorter file reads it high, the side that flatters. The entry's length is the default
   file's header, so only a file the digest names can draw it. Of the 1,144 rows, 45 do: 29 longer
   and 16 shorter (`the_digest_rows_whose_file_gives_another_length_warn`, which also holds a row
   exactly 1 mm apart to warning). `a_digest_named_file_with_its_own_case_length_warns`
   (`hpr-io`) reads it from a design. OpenRocket records the L1500T as 98 × 443 mm, so the case
   check is quiet, and this warning alone says so.
3. **The margin's change, measured on the largest case.**
   `the_l1500ts_two_case_lengths_move_the_margin` (`hpr`) flies the L1500T's file on a 115 mm
   rocket with a 0.7 m motor tube, at its own 665 mm and at the entry's 443 mm, the same curve and
   masses, 4.27 kg loaded. The center of gravity moves 59.7 mm. The margin at launch, at Mach 0.3, is 1.05 calibers
   on the file's length and 0.53 on the entry's.

**OpenRocket.** OpenRocket 24.12 mixes the two lengths. For the L1500T its
database gives the entry's 443 mm case and a launch center of gravity (`launch_cg_x_m`) of
332.5 mm, half the file's 665 mm. In all 45 rows its center of gravity is half the file's length.
Its case length is the file's in 15 of them, the entry's in 24 and neither in 6 ([the length
check][note], read from the motor oracle's record of its database). Measured from either end of its case, that center of
gravity is 0.5 mm or more from HPR Sim's in all 45. So on these motors HPR Sim and OpenRocket print
different margins whichever length is right, and the warning says OpenRocket's differs too.

**What moved.** No flight's numbers: the flown length is the one flown before. A design that flies
one of these files gains one warning. The public predictions' first Macie XL flight flies one, the
AeroTech I284W's file 1 mm short of its entry, so its row keeps two reader warnings where it kept
one; its predicted numbers are unchanged ([ADR-328](0328-the-2026-11-08-review-twelve-public-flights-predictions-first.md) §1b).

**Alternatives considered.**

- **Fly the header's length.** It agrees with fewer published figures, 18 or 19 of 43 against 27
  or 26. On the
  L1500T it would center the mass 111 mm forward of where the certified case puts it, reading the
  margin high, the side that flatters.
- **Fly ThrustCurve.org's record length.** It agrees with the most figures, 34 of 43. The
  records file (`records.json`) holds it, but the catalog's length is the default file's header,
  and the two are 0.5 mm or more apart on 172 of the 1,004 bundled motors, not only these 45 rows.
  It is a change to the catalog of its own.
- **No warning.** The difference stays either way, and #2067's *done when* asks for a warning
  where it does.

**Consequences.** The [motor page][page] says where a digest-named motor's mass is placed, with the
L1500T as its example, and the [`.ork` page][ork] says which case such a file flies. The record
length, and OpenRocket's own mix of the two lengths, are left to a follow-up issue.
