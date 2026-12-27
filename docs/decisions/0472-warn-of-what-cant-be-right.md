# ADR-472: Warn of what can't be right in weather, motors and designs, and refuse what can't be told (2026-12-27)

- **Status:** accepted; goes on from [ADR-462][adr-462], which bounds the work and memory a file may ask for
- **Summary:** Weather files, motor files and designs could hold numbers that can't be right, and `hpr` flew several of them with nothing said. Such a number in a weather or motor file you choose is now flown with a warning, and a weather source's level that no air on Earth has is left out and listed. A weather source's file is refused where its ground is wrong, and a forecast or a reanalysis where half its levels are, and a design isn't flown where `hpr` can't tell what it means.

[adr-061]: 0061-what-a-ork-leaves-unsaid-read-as-openrocket.md
[adr-063]: 0063-packed-parts-read-and-weighed-as-openrocket.md
[adr-462]: 0462-what-a-file-from-outside-may-ask-for.md
[column]: ../physics/atmosphere.md#could-these-levels-be-air-on-earth
[elevation]: ../elevation.md#what-it-reads
[left-out]: ../format/ork.md#a-size-or-a-count-the-file-leaves-out
[i141]: https://github.com/nrdptel/fusionspace-eridanus/issues/141
[i1813]: https://github.com/nrdptel/fusionspace-eridanus/issues/1813

**Context.** Files arrive cut short, edited by hand or written in another unit. The readers were tried on
files damaged on purpose. Some read as another rocket or other weather, with no word of it:

- One changed bit in a forecast gave a wind of 18,882 m/s (42,238 mph).
- A point of a thrust curve that lost its digits, inside the burn, took its share of the impulse
  away.
- A nose weight in a part's second list of parts read as none.

Some of these make the apogee read low, the flattering side for a waiver.

**Decision.**

1. **Numbers that can't be right are flown with a warning, where a person chose the file.** `hpr`
   can't tell which number is the wrong one, and a judgment that refused a true file would be worse.
   So a `--weather` profile no air on Earth has, a thrust curve that falls to zero and rises again,
   a late start that adds over 5% of the impulse, masses that clash and a motor balanced outside its
   case are read as they stand, and said.
2. **Where a `.ork` leaves out a size or a count and `hpr` reads another than OpenRocket, it says so and
   doesn't fly the design** ([the table][left-out]). Shroud lines, a shock cord and the ends of a rail
   button are read as OpenRocket reads them, with nothing said, as [ADR-061][adr-061] has it. A packed length left out is read as
   OpenRocket's 25 mm, as [ADR-063][adr-063] has it, and flown. It is now said, since it moves the
   margin.
3. **A weather source's levels are held to what the Earth's air has shown.** One check,
   `hpr_atmos::column`, serves Open-Meteo, the soundings, GFS, RAP and ERA5, and a `--weather`
   profile. A source's bad level is left out and listed, and a
   profile's is warned of. A column whose ground no air on Earth has is refused, and so
   is a forecast's or a reanalysis's with half its levels wrong. A forecast's or a reanalysis's
   refusal names a mistaken unit where one explains it. The numbers' limits are records or judgments, and
   [the page][column] says which. A temperature wrong by enough shows as air denser than the air under it, or
   far warmer. One 20 K out can still pass, and the page lists what else can.
4. **A `.hpr` design that says a thing twice is refused.** One that gives a key twice, or lists a
   parachute twice, may mean either copy, and a parachute listed twice opened twice.
5. **Where OpenRocket shows what a design means, `hpr` reads it that way.** A part's second
   `<subcomponents>` holds parts too, as OpenRocket 24.12 reads it.
6. **A GeoTIFF gives no height it doesn't hold** ([what it reads][elevation]). An uncompressed tile
   the file leaves out used to read as the file's own first bytes. A height no dry land on Earth
   has is refused where it is asked for.

**Not chosen.**

- **Converting a number that looks to be in another unit.** Where the guess is wrong, `hpr` would
  have changed a true file.
- **Refusing every file with an odd number.** `hpr` can't tell a true odd file from a wrong one.

**Consequences.**

- Zero points after a curve's burn still move burnout. [#1813][i1813] has when a curve's burn ends. What an `.rse`
  file's `m` column means is still open ([#141][i141]), so its clash with `propWt` is a warning.
- A script that matched the text of an old warning may need a change. `hpr weather --json` gains
  `notes`. No field is renamed or removed.
