# ADR-434: M10.2b17 in three, and the motors a file names (2026-12-16)

- **Status:** accepted; splits [M10.2b17][m10-2b17] ([ADR-414][adr-414] decision 1) into M10.2b17, M10.2b26 and M10.2b27, each with its own *done when*; meets M10.2b17; amends [ADR-161][adr-161] decision 2 (what the table covers) and [ADR-337][adr-337] (the masses Macie XL's first flight flies); changes no sort, tolerance or reference
- **Summary:** M10.2b17's twelve issues bear on three places that share little code: the motor a file names, a design file as it is read, and a design written back with its inertia. So it is cut in three. The first, motors, is met here. A `.ork` motor now flies the bundled file its digest names for 1,142 of the 1,228 solid digests in OpenRocket 24.12's database, with that file's own masses, and says so when none matches (#1412). A fetched file's burnout and loaded masses are held to ThrustCurve.org's record, as a bundled motor's are (#994). Each warning of a mass off its record's says which way each part of the mass moves the apogee (#1314).

[m10-2b17]: ../decisions-and-roadmap.md#m10-2b17
[adr-154]: 0154-motors-fetched-from-thrustcurve-by-name.md
[adr-161]: 0161-openrocket-curves-by-digest.md
[adr-288]: 0288-every-solid-motor-ships-in-the-package.md
[adr-328]: 0328-the-2026-11-08-review-twelve-public-flights-predictions-first.md
[adr-337]: 0337-the-macie-xl-predictions-each-flight-s-stored-simulation-flown-as-saved.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-430]: 0430-m10-2b16-in-three-and-the-flutter-readings-warnings.md
[page]: ../physics/motor.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[survey]: ../research/fetched-mass-survey.md
[amw]: ../research/amw-retests.md

**Context.** [ADR-414][adr-414] gives M10.2b17 twelve issues. Each needs one of
[ADR-412][adr-412]'s three outcomes: a warning naming it wherever HPR Sim prints the number it
bears on, a merged fix meeting the issue's own *done when*, or a cited source showing its sign
safe. A survey on December 16, 2026 read where each one's number comes from:

- **The motor a file names** (3): a fetched file's burnout mass (#994), the apogee's side in the
  mass warnings (#1314), and which curve a `.ork` motor's digest flies (#1412). All three are in
  the motor catalog and the fetch.
- **A design file as it is read** (5): whole-rocket aero tables (#879), a nozzle exit diameter
  (#1353), a mass component's override (#916), a fin tab placed twice (#1067), and a parts file's
  material a thousand times too heavy (#1552). Two of them need a file only OpenRocket's
  development line writes, and two a probe design run in OpenRocket 24.12.
- **A design written back, and its inertia** (4): an edited design converted to `.ork` (#1240,
  #1479), and the rocket's inertia beside a stage's override (#1424, #1432).

[ADR-430][adr-430] cut M10.2b16's fourteen issues in three by the same rule. These twelve are more
than a session holds too.

**Decision.**

1. **Three increments.** Each *done when* is [ADR-414][adr-414] decision 1's rule over its own
   issues, and each fails on the tree as it stood on December 16, 2026: no issue below was warned
   of by name ([the record][record] marks each `warned = false`), and none was fixed.

   - **M10.2b17, the motors a file names:** #994, #1314, #1412.
   - **M10.2b26, design files as they are read:** #879, #916, #1067, #1353, #1552.
   - **M10.2b27, a design written back, and its inertia:** #1240, #1424, #1432, #1479.

   M10.2b26 and M10.2b27 come after M10.2b17 and before M10.2b18, which still holds M10.2b3's own
   *done when*, whole.

2. **#1412: the table covers OpenRocket's whole database.** [ADR-161][adr-161]'s table held 30
   digests, those of OpenRocket's examples and of two public flights. `cargo xtask ork-curves` now
   compares the curve of every solid motor of OpenRocket 24.12's database with every bundled file
   of that maker and designation, by ADR-161's rule: under 1% of the peak thrust, then the nearest
   masses. It needs no network, since every solid motor's files ship in the package
   ([ADR-288][adr-288]). On December 16, 2026:

   - **1,142 of 1,228 digests match a file.** The largest difference in thrust is 0.76% of the
     peak, and all but two are within 0.001%. Of the motors' 1,097 other files, 717 are within 1%
     too, the farthest at 0.95%; the nearest beyond is at 1.15%. So the bound falls in a gap, a
     narrow one.
   - **Two of them name two motors each,** the AeroTech G78G/L and G80T, and Animal Motor Works's
     K475 and WT-54-1400. Each motor gets its own file, so the table holds 1,144.
   - **86 don't:** the catalog has no motor of the name for 47, none of the motor's files is within
     1% for 32, and of the last 7, two motors share each of 6 and HPR Sim refuses the other's curve. The table lists
     each, with why.
   - **274 of the files aren't their motor's default,** which flew for all but a few of them before.
     151 of them have a default whose thrust is 1% of the peak or more from the curve the design names.

3. **A file the digest names flies its own masses.** The catalog keeps one pair of masses a motor,
   its default file's, and every file of the motor flew with them. OpenRocket flies each file's
   own. The named file's header gives OpenRocket's masses to a millionth of the loaded mass on
   1,143 of the 1,144. The catalog's pair is over 0.1% of the loaded mass away on 121, over 1% on
   95 and over 5% on 42, with the largest, 67%, on the AeroTech L1500T. So the thrust and the masses now
   come from the one file the design names, and the mass warnings are held to the masses flown. The
   case's size stays the catalog entry's, which sets where the mass sits
   ([#2067](https://github.com/nrdptel/fusionspace-eridanus/issues/2067)). A
   motor named by hand, or a design's motor with no match, still flies the default file and its
   masses.

4. **A digest with no match says so.** The `.ork` reader warns that the motor flies the catalog's own
   choice of file, whose thrust and masses may not be the ones OpenRocket flies. It is one of the
   reader's warnings, so it goes where they go; a test pins it on `hpr sim`. A motor
   with no digest draws none, as the design names no curve for it.

5. **#994: one mass rule for fetched and bundled files.** `hpr_motor::catalog::file_mass_warnings`
   holds a fetched file's header to the record's `propWeightG` and `totalWeightG`: the propellant
   more than 5% light, the loaded mass more than 5% off either way, else the burnout mass more than 5% off
   either way, and a propellant share no record has. A loaded-mass warning now gives both burnout
   masses too, and how far off the propellant is, where the record states them. The issue's example, Cesaroni's 273H225-14A,
   is a burnout mass of 169 g against 69 g.

6. **#1314: the side depends on which part is wrong, and on the rocket.** A heavier burnout mass
   costs speed during the burn and saves it in the coast. The [survey][survey] §5 and the [AMW
   retests][amw] §3 found the sign turning on light airframes for a light propellant mass at a right
   loaded one, which is a heavy burnout mass. A heavier propellant mass costs speed in the burn and
   saves none after it, so it reads the apogee low on either rocket. A loaded mass can be off by
   either part, so every warning of a mass off its record's gives each part's side, and a loaded-mass warning says how far
   off each part is. HPR Sim's own flights show it, for a 41 mm rocket on an H128W whose propellant is
   29% of the liftoff mass, and for the same with ballast, at 5%:

   | the motor's masses | at 29% | at 5% |
   |---|---:|---:|
   | loaded mass 10% heavy, the propellant right | +1.9% | −2.1% |
   | loaded mass 10% light, the propellant right | −2.2% | +2.1% |
   | propellant 12% heavy, the burnout mass right | −0.8% | −0.6% |
   | propellant 12% light, the burnout mass right | +0.9% | +0.6% |
   | propellant 5% light, the loaded mass right | +0.8% | −0.2% |

   `a_wrong_motor_mass_moves_the_apogee_by_the_rocket` pins all ten.

7. **A heavy propellant mass draws no warning of its own.** This settles #1314's optional question. At
   a right loaded mass it leaves a light burnout mass, which the burnout check now holds to the
   record either way. Warning of the propellant itself would also flag files whose propellant is
   the mass expended, half of those more than 2% heavy, which fly the burnout mass CAR measured.

**What moved.** One prediction. Macie XL's first flight names an I284W file whose own masses are
310.016 g of propellant and 555.072 g loaded, where the catalog's pair is 313.6 g and 555.52 g. Its
predicted apogee goes from 706.2 m to 706.0 m, and OpenRocket's stored run reads 704.6 m. By
[ADR-328][adr-328]'s rule the merged number stays beside it, as a revision with this reason. Its
error against the log goes from −16.20% to −16.23%. Its row moves in each report that flies it: the
predictions, the real flights, the tip-off flights and [the accuracy census](../accuracy.md), which
records it as 0.03 points worse. The collection's boost report tests its correction on the public
flights too, and one of that test's mean absolute errors goes from 12.94% to 12.95%; the test failed
before and still does. The other public flights don't move. The reports of the private collection
and of OpenRocket's examples fly OpenRocket's own curves, not the bundled ones.

**Alternatives considered.**

- **M10.2b17 whole in one increment.** Rejected: its three places share little code, and five of the
  issues need new probe files.
- **Only warn of a digest outside the 30.** It would meet ADR-414's rule. Rejected: the match needs no
  network, so a warning would name an error HPR Sim can fix.
- **Keep the catalog's masses for a named file.** Rejected: it flies one file's thrust with
  another's masses, a motor no file describes.
- **Look for a nameless motor's curve among every bundled file.** For the 47 digests whose maker and
  designation the catalog lacks. Rejected here: those motors are fetched by name
  ([ADR-154][adr-154]), or refused, so none flies a wrong curve without a word.
- **Give the side for the rocket at hand.** The warning is drawn when the file is read, before the
  rocket is flown, and the turning point moves with the airframe's width and speed. Rejected here;
  the warning gives each side.

**Consequences.** The roadmap names M10.2b26 and M10.2b27 under M10.2b3 and points here for each *done
when*; M10.2b17's line is archived with this record. [The record][record] lists #994, #1314 and
#1412 as closed by a fix, and [its note][note]'s counts follow. The table grows from 11 kB to
214 kB in the crate. It carries the catalog's date, and a test fails if the catalog is updated
without it. `CatalogMotor::curve_for_digest` returns a `DesignCurve`, which flies the file and
gives its warnings, in place of a tuple.

**Amended 2026-12-21: a record with no loaded mass.** Decision 7 rests on the burnout check, which
needs a loaded mass on the record. 125 of the 1,004 bundled records have none, 84 of them for a
motor with a curve to fly. On those a heavy propellant mass flew a light burnout mass, the side that
reads the margin high, with no word. The file's own loaded mass less the record's propellant now
stands in for the record's burnout mass, on the light side only and with the same bound. Six of the
84 meet it: the G20, G35, G37 and H50 of Ellis Mountain, and the SK-38-640 and SK-75-3500 of Animal
Motor Works, whose files give the mass after firing as propellant.
