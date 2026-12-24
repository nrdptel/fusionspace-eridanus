# ADR-462: What a file from outside may ask for (2026-12-24)

- **Status:** accepted; goes on from [#1234][i1234] and [#1237][i1237], which bounded what one part of a file may do
- **Summary:** A file of a few kilobytes could hold `hpr` for minutes or fill its memory, and a fetched motor file with a fault flew with nothing said. Work that grew with the square of a file now grows with the file. Where it can't, one limit, set far above every real file at hand, refuses the file with the reason. The 1,000 scattered flights behind the apogee's ranges have a limit on their steps. A motor file's warnings now reach whoever flies it, and a fetched motor's curve is held to ThrustCurve.org's record.

[adr-391]: 0391-the-ranges-scattered-flights-stop-at-their-apogee.md
[i1234]: https://github.com/nrdptel/fusionspace-eridanus/issues/1234
[i1237]: https://github.com/nrdptel/fusionspace-eridanus/issues/1237
[i2206]: https://github.com/nrdptel/fusionspace-eridanus/issues/2206
[i2207]: https://github.com/nrdptel/fusionspace-eridanus/issues/2207
[i2208]: https://github.com/nrdptel/fusionspace-eridanus/issues/2208
[i2209]: https://github.com/nrdptel/fusionspace-eridanus/issues/2209
[i2210]: https://github.com/nrdptel/fusionspace-eridanus/issues/2210
[i2211]: https://github.com/nrdptel/fusionspace-eridanus/issues/2211

**Context.** People fly designs, motors, weather and logs that other people's programs wrote. Such a
file may be cut short, edited by hand or made to do harm. Six issues came from files built to test
that: XML tags with many attributes ([#2206][i2206]), a design of 1,000 fin sets
([#2207][i2207]), a weather file of empty fields ([#2208][i2208]), a damaged motor file
([#2209][i2209]), workbooks and KML files of empty entries ([#2210][i2210]), and designs that repeat
themselves ([#2211][i2211]).

**Decision.**

1. **Work that grows with the square of a file is made to grow with the file, before a limit is
   added.** A workbook's sheets, a KML placemark's name, a design's configurations, a mount's motors
   and the parts kept for a new `.ork` were each searched for in a list, once for every entry of
   another. They're looked up now. A limit is for work that can't be made linear.
2. **A limit is one constant. Its doc comment gives the most any real file at hand asks for, and
   passing it is said with the reason.**
   - The XML parser checks a tag's attributes against each other, and searches the namespaces in
     scope for each tag's. [`hpr_core::xml`][xml] adds that work up from the text first and refuses
     past 100 million comparisons, naming the line. Of 2,038 real files and parts, none asks for
     200,000. One rule serves `.ork`, `.orc`, `.rse`, KML and GPX files, a workbook's parts and the
     metadata of a GeoTIFF.
   - A workbook may leave 16,777,216 cells empty, a full sheet of the old `.xls` format.
   - A `.ork` design has [limits on what it holds and repeats][ork-limits]: elements, paths, ids and
     samples of thrust curves. All its freeform fins have 8,192 points between them. It is written,
     as a `.ork` or a `.hpr`, with at most 50,000 things HPR Sim keeps unread.
   - A `.hpr` design holds at most [12 million JSON values][hpr-limits], about twice the most that
     any of 312 `.ork` designs makes, counted before any is kept.
   - The fields read from one GRIB2 file hold at most 300 million grid points. A whole GFS file holds
     219 million.
3. **The scattered flights' work is bounded apart from the flight's own.** `hpr sim` flies 1,000
   scattered copies ([ADR-391][adr-391]). None is flown for a design of over 256 parts and motors.
   A copy stops at 50,000 integrator steps, or at 1,000,000 divided by the design's parts and motors
   if that is fewer, and none is flown where the flight itself needs more. The flight is still given,
   its ranges are "not given", and the line says why. The limits count parts and steps, not seconds,
   so a result doesn't depend on the machine. A stopped copy counts as one with no apogee, which
   widens the ranges at both ends and never narrows them. The largest of 301 `.ork` designs holds 71
   parts. Of 981 flights of 252 designs, those of one design took over 5,000 steps to the apogee,
   18,377 at most.
4. **What a reader warned of reaches whoever flies the file.** A motor's warnings go with it in the
   library, in Python and when `hpr` fetches it. A fetched motor's curve is held to
   ThrustCurve.org's record within the 1% a bundled motor's is.
5. **A fetched file that holds a second motor is passed over, even if that motor can't be read.** The
   one that reads may not be the one asked for, so the motor's next file is tried. A file the user
   names is still flown on the motor that reads, with a warning of the other.

[xml]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-core/src/xml.rs
[ork-limits]: ../format/ork.md#what-a-design-holds-and-repeats
[hpr-limits]: ../format/hpr.md#the-schema

**Not chosen.**

- **A limit in seconds on the scattered flights.** The same design would then get its ranges on one
  machine and not on another.
- **Lower limits.** Two million JSON values would refuse a real design, which makes 6,135,922. A
  limit of 10,000 steps would take away the ranges of the design above.
- **A cut name.** A part's or a design's name is what a person typed, so it's read whole at any
  length. Only a warning that quotes it is cut.

**Consequences.**

- The limits bound steps, not what a step costs. By the times measured on small fin sets, about 3 µs
  a part and step, a design made to use them all could take some 50 minutes of processor time.
  `--no-spread` leaves the flights out.
- One real two-stage design that passes Mach 2 takes about 15 minutes of processor time for its 1,000
  flights, before this change and after it. A design made to fly that way could take longer.
- A `.ork` whose unread tags pass the limit still reads and flies, but can't be converted.
- `hpr mc` flies as many flights as it is asked for, each to the full million steps.
