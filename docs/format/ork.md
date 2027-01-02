# OpenRocket `.ork` design files

This page explains how HPR Sim reads an OpenRocket `.ork` design into a rocket it can fly, part by
part, and writes one back out.

A `.ork` file is an OpenRocket design. It holds the tree of parts a rocket is built from and the
materials they are made of. It also holds the motors flown in it and the results of the simulations
OpenRocket last ran. Hobby designs are most often shared in this format, so reading it is how a
design gets into HPR Sim without being typed again.

**What works today:** HPR Sim reads the three `.ork` container forms and turns the XML into a design
tree. It keeps what it doesn't model. It writes a design back out as a `.ork` that reads back as the
same design ([writing a `.ork` back out](#writing-a-ork-back-out)). OpenRocket 24.12 opens each
written file whose original it opens. OpenRocket flies each one to the original's apogee within
0.002% ([checked in OpenRocket](#checked-in-openrocket)). Layout is normalized; comments, processing
instructions and XML namespaces are dropped.

It currently builds supported stages, body components, tubes, rings, fins, lugs, rail buttons,
pods, recovery gear, motor configurations, recovery settings and stored simulations. Staged,
clustered and air-start configurations fly, with each stage separation under power, one or several
in turn ([staged, clustered and air-start flights](#staged-clustered-and-air-start-flights)). Two
more cases fly. One is a payload dropped with nothing left to burn, when its own device opens at
the split. The
other is boosters strapped beside the core on a rocket of one stage on the axis
([Parallel stages](#parallel-stages)). Unsupported shapes and recovery behavior are not fully
modeled. The trust limits below are measured against OpenRocket 24.12 and the current reference
corpus. A Rust program reads a file with `hpr_io::ork`. From a terminal,
[`hpr sim`](../cli.md#hpr-sim) flies one, with its parachutes and streamers. It refuses what it
can't fly as written, such as a payload that would coast with no drag after its split.

> **How far to trust it.** The airframe's key geometry is within the survey's 1-in-$10^9$ tolerance
> of OpenRocket's for all 1,171 numbers over 71 designs. With the files' own curves and the bundled
> catalog, 154 of 170 motor configurations fly. OpenRocket's 53 example flights land within 0.2% of its
> landing speed, and 46 of their apogees are within 5%. Five of the other 7 have a named
> cause. Two have none: a three-stage example reads 5.39% low, and an unstable one with pods 53.82% high. On private designs, 30 of 35
> are within 5%, the rest 6.09% to 7.43% low. Most read low, flattering
> a waiver's ceiling. The pod examples' stability margin reads 0.070 to 0.076
> calibers high, flattering too.

**The details, one claim at a time.**

- **The shape is cross-checked.** The airframe's key geometry was compared with a second program
  that reads `.ork` files, RocketSerializer, and with OpenRocket itself. That geometry is the nose
  cone, the transitions, the fin sets, where each sits, and the body radius. Over 71 designs in
  the current scratch-excluding survey, HPR Sim's value is within the survey's 1-in-$10^9$
  comparison tolerance of OpenRocket's for all 1,171 numbers. The survey found 75 files, 73
  readable and 72 with a design that lays out; two readable designs are not opened by OpenRocket.
  Where parts sit is checked against OpenRocket alone. Mass and the center of gravity are checked
  in [Mass properties](../physics/mass.md#checked-against-openrocket)
  ([checked against RocketSerializer](#checked-against-rocketserializer)).
- **Most motor configurations fly with HPR Sim alone.** Motors are read. A configuration flies only
  when every motor in it has a thrust curve and lights at a moment HPR Sim can fly. Its stages
  must also come apart in a way HPR Sim flies, and the airframe must have been read without a
  warning. Most designs don't carry their curves. With the file's own curves and HPR Sim's
  bundled catalog, **154 of the 170 motor configurations** in the reference library and
  OpenRocket's examples fly. When a caller also supplies OpenRocket's own motor database, as the
  validation survey does, **161** fly. HPR Sim doesn't ship that database
  ([motors in the reference library](#motors-in-the-reference-library)). The `hpr sim` command
  fetches a curve still missing from ThrustCurve.org by the file's manufacturer and designation, and
  caches it, as [motors from ThrustCurve.org](../cli.md#motors-from-thrustcurveorg) describes.
  With those curves `hpr sim` flies **116** of the 170 as saved, and 45 more with
  `--accept-design-errors` ([the count](#how-many-configurations-hpr-sim-flies)).
- **Parachutes and streamers fly as OpenRocket flies them.** HPR Sim lands within 0.03% of
  OpenRocket's landing speed on 50 of its 53 example flights and within 0.2% on all 53. On 52 of
  them HPR Sim's flight time is −5.14% to +2.90% off. On the other, whose
  [unstable sustainer climbs](#flights-openrocket-aborted) higher in HPR Sim, it is +65.02% off
  ([flown as OpenRocket flies them](#flown-as-openrocket-flies-them)). Stage separations are flown as
  [described below](#when-parachutes-open-and-stages-separate). A lone
  separation with nothing left to burn, such as a payload's, is flown under one condition. The
  part that keeps the nose must have a device of its own open by then
  ([a payload's split](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0165-an-unpowered-separation-in-hpr-sim.md)).
  A Rust program and `hpr sim` fly such powered separations, each device on the part its stage is
  in ([powered separation in `hpr sim`](../decisions-and-roadmap.md#m4-5g1);
  [several separations](../decisions-and-roadmap.md#m4-5g2)). A dropped stage's own flight is not
  validated ([the evidence row](../evidence.md#g13)). `hpr sim` flies a configuration whose
  separation can only come after apogee as one stack, with a note.
- **Whole flights are compared with OpenRocket's on its own examples.** Both programs fly 53
  configurations of OpenRocket's examples to the end. On 41 of them the stability margin off the
  rod agrees within 0.02 calibers, taken with the air along the rocket's axis as OpenRocket's is. On the *Tube fin rocket* it is 1.08 calibers below
  OpenRocket's ([tube fins](../physics/aero.md#tube-fins)), on the three-stage example's three
  configurations 0.039 to 0.058 below, and on the five flights of *Pods-\-airframes and winglets*
  0.071 to 0.076 above, the flattering side
  ([#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325),
  [#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326)). Nothing named
  explains the difference on 38 flights. On 37 of them HPR Sim's apogee is from 5.39% low to 3.78%
  high, and 36 of those read low. Seven apogees are more than 5% off. OpenRocket's parachute opening
  before apogee explains
  five, all high. The sixth, *Three stage low power rocket* on C6-7, C6-0 and C6-0 motors, reads
  5.39% low with no cause the report can name. The seventh, 53.82% high, is the 38th flight,
  *Pods-\-powered with recovery deployment* on `[C6-7; B6-0]`. Its unstable sustainer turns over in
  OpenRocket and climbs in HPR Sim, and no logged flight checks either. OpenRocket aborts the same
  example's first configuration, `[C6-7; 2× A3-4, B6-0]`, which isn't among the 53. So HPR Sim's flight of that
  one is compared at two points up to the abort, weaker evidence than an apogee. At OpenRocket's
  last row, 1.81 s, its height is 1.96% below OpenRocket's and its speed 1.94% above
  ([flights OpenRocket aborted](#flights-openrocket-aborted)). The rest is in
  [HPR Sim's flights against OpenRocket's](#the-simulators-flights-against-openrockets).
- **One private design reads 6% to 8% low, and the supersonic one now agrees.** On the private
  designs, five apogees are more than 5% from OpenRocket's. They are the five flights of `C03` (an
  [anonymized id](#the-simulators-flights-of-the-private-designs)), from −7.43% to −6.09%. On
  OpenRocket's own drag all five come within 0.04%, so the gap is in the drag coefficient
  ([`C03`'s drag](#c03-and-a-cause-in-the-drag)). The only supersonic flight, `C06/1`, reads −0.53%.
  It read +13.60% until HPR Sim's supersonic drag and its base under power were held to measurements
  ([a supersonic flight](#a-supersonic-flight-and-a-cause-in-the-drag)).
- **Pods are read, weighed and flown** ([Pods](#pods)). Five small probe designs with pods of
  bodies, fins, a tail cone, winglets or motors are compared with OpenRocket. So is OpenRocket's
  *Pods-\-airframes and winglets*, whose stability margin reads 0.07 calibers above OpenRocket's,
  the flattering side ([below](#fins-on-a-nose-cone-or-a-transition)).
- **Parallel stages are read and flown on a rocket of one stage on the axis**
  ([Parallel stages](#parallel-stages)). OpenRocket's *Parallel booster staging* flies both its
  configurations, 3.12% and 2.45% below OpenRocket's apogee. A parallel stage HPR Sim can't read, such as
  one on a rocket of several stages, is kept whole. The design is marked *reduced*
  ([what HPR Sim keeps](#what-the-simulator-keeps-for-writing-the-file-back)).
- **Some parts are left out.** A part HPR Sim cannot give an honest shape, such as a launch lug on a
  nose cone, is left out. Each one is named in a warning rather than guessed at
  ([what is left out, and why](#what-is-left-out-and-why)). None in the reference library is. The
  warning says what the part carried and which way the numbers lean without it
  ([what a part left out does to the numbers](#what-a-part-left-out-does-to-the-numbers)).
- **Fins on a nose cone or a transition are read with their root along its surface**
  ([Fins on a nose cone or a transition](#fins-on-a-nose-cone-or-a-transition)).
- **Tube fins are read, weighed and flown**, each tube as a ring wing
  ([Tube fins sized from the body](#tube-fins-sized-from-the-body);
  [the aerodynamics](../physics/aero.md#tube-fins)). OpenRocket's example flies 3.78% higher in
  HPR Sim than in OpenRocket, a net gap in the drag.
- **Every one of the 72 designs in the current reference survey lays out**, meaning every part
  gets a position and a radius. A radius the file leaves with nothing to be worked out from gets
  OpenRocket's own default of 25 mm (0.98 in). It also gets a warning
  ([when an automatic radius has nothing to take](#when-an-automatic-radius-has-nothing-to-take)).
- **A written file flies in OpenRocket as its original does.** Of 151 configurations OpenRocket
  flies both ways, all 151 reach the original's apogee within 0.002%, and 143 exactly. This
  checks the file, not HPR Sim's physics ([checked in OpenRocket](#checked-in-openrocket)).

## Opening a file today

This is the doctest on `hpr_io::ork`, which CI runs. It stops at the document: the tree of
elements the file said, with nothing interpreted. To go one step further and get an
`hpr_design::Rocket` out of that tree, see
[opening a design, in full](#opening-a-design-in-full).

```rust
let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Sounder</name></rocket>
</openrocket>"#;

let read = hpr_io::ork::read(xml)?;
assert_eq!(read.value.container, hpr_io::ork::Container::Xml);
assert_eq!(read.value.document.version.to_string(), "1.10");
let rocket = read.value.document.root.child("rocket").expect("a rocket");
assert_eq!(rocket.child("name").expect("a name").text(), "Sounder");
assert!(read.warnings.is_empty());
```

`read` takes bytes, not a path: `hpr-io` does no file I/O, so that it can also run in a browser.
Hand it the bytes of a real `.ork` and the three containers are all the same call. What comes back
is an `OrkFile` (the container, the document, and the archive's other entries) beside the
warnings the read raised.

Code: `hpr_io::ork` ([API reference](../api/hpr_io/ork/index.html)), written for
[the milestone that reads the container and the document whole](../decisions-and-roadmap.md#m3-1a).
Rules below are from the format documentation unless marked **Observed** (seen in real files) or
**Policy** (HPR Sim's own choice).

## Reading the file

Where the format is described, how the reader unpacks and parses a file, and how it was checked on
real files.

### Sources

- **[F]** OpenRocket file format documentation,
  <https://openrocket.readthedocs.io/en/latest/dev_guide/file_specification.html>, and the
  `fileformat.txt` shipped with the program. There is **no XSD**: nothing machine-checkable
  describes a `.ork`, and every OpenRocket release has added tags.
- **Observed:** 75 `.ork` files, all cached under `refs/` and never committed. The private design
  corpus supplies 27. [Loft][loft] supplies 20 hand-authored fixtures and Debrief 1 (this project's
  two predecessors). The pinned `OpenRocket-24.12.jar` holds 17 example designs. The
  `openrocket-database` parts library supplies 9, and 1 was cached elsewhere. Generated files under
  `refs/scratch/` and sources cached for research notes under `refs/research/` are excluded from the
  default survey. So is the repository pinned under `refs/public-flights/` for
  [two predicted flights](../accuracy.md#predicted-before-compared)
  ([issue #1413](https://github.com/nrdptel/fusionspace-eridanus/issues/1413) asks for its designs
  to be surveyed). By the files' own `creator` attribute, 55 of the 73 readable files were written by
  OpenRocket and 18 were hand-authored. So where a count says what a real OpenRocket writes, it is
  given over those 55. Every count below is printed by `cargo xtask ork` unless it names another
  source.
- OpenRocket's own Java source is **not** consulted. It is GPL, so it can't be read
  ([the decision to keep the document whole][adr-051]), and this project is MIT OR Apache-2.0. The
  project is built from
  published documentation and real files, never from another program's source, which is what "clean
  room" means here.

### The three containers

Loft told the three apart by their magic bytes. A malformed file had to give an error rather than
crash ([the Loft lesson on that](../decisions-and-roadmap.md#l56)). The first bytes say which of the
three a file is in ([F]):

| container | first bytes | what it holds |
|---|---|---|
| zip | `50 4b 03 04` (`PK␃␄`) | an entry called `rocket.ork` (the design as XML) beside anything else the design carries |
| gzip | `1f 8b` | the design document, compressed on its own. What older OpenRocket versions wrote |
| XML | `<`, after an optional byte-order mark and blank lines | the design document itself |

**Observed:** of the 73 files that open, 71 are zip and 2 are plain XML. No gzip `.ork` survives in
the current scratch-excluding survey, so that path is held by a test rather than by a real file.

**Policy.** Inside a zip, the design is the entry named `rocket.ork`. If there is none, the first
entry whose name ends in `.ork` or `.xml` is read as the design and a warning says so. Every other
entry is kept byte for byte as an *attachment*: `thrustcurves/*.rse` motor curves (schema 1.11),
`preview.png`, lookup tables. **Observed:** 38 `.png`, 11 `.jpg`, 3 `.gif` and 3 `.rse` attachments
across the corpus. All three `.rse` curves come from the single schema 1.11 file. So the 1.11
attachments that
[the milestone that reads motors, recovery and stages](../decisions-and-roadmap.md#m3-1c) reads
are a sample of one. Loft threw such attachments away
([the Loft lesson](../decisions-and-roadmap.md#l57)). The motor reader takes a curve from them
first ([where the thrust curve comes from](#where-the-thrust-curve-comes-from)). They are kept
too, so an export can put them back.

### The schema version

The root element carries it: `<openrocket version="1.10" creator="OpenRocket 24.12">`. Version 1.9
is OpenRocket 23.09, and 1.10 is OpenRocket 24.12. Version 1.11 (26.xx, documented but not yet released) adds
embedded `.rse` curves, CSV lookup tables, a gravity model and `preview.png`.

**Observed**, across the corpus:

| version | files | written by |
|---|--:|---|
| 1.4 | 2 | OpenRocket 13.05 and 15.03 |
| 1.5 | 9 | OpenRocket 15.03 |
| 1.8 | 5 | OpenRocket 22.02 |
| 1.9 | 3 | OpenRocket 23.09 |
| 1.10 | 53 | OpenRocket 24.12, and hand-written fixtures |
| 1.11 | 1 | an OpenRocket 26.xx snapshot |

**Policy.** A schema newer than version 1.11 is read anyway, with a warning. A newer file is mostly an older file
with tags added, and refusing it outright would help nobody. A version that is not `major.minor` is
an error.

### The document

The design document is read into a tree of elements and text, and nothing is interpreted. That is
deliberate. There is no schema to check against. So the only way to be sure a later step has not
quietly dropped something is to keep the whole file. It must also be possible to write it back.

**Policy**, and what the tree keeps:

- Every element, in document order, with its attributes in the order they were written.
- The text of a leaf element exactly as written, including leading and trailing spaces.
  `<name> Sounder </name>` is not the same as `<name>Sounder</name>` until something decides to trim
  it.
- Text an element holds *beside* child elements. **Observed:** OpenRocket writes this, and only
  here. A simulation's `<warning>` prints its own message after its fields, in 48 elements of 19
  files. `cargo xtask ork` finds no other tag that does it.
- The blank text that only lays the file out (the indentation between child elements) is **not**
  kept. This keeps writing the document out again free to lay it out afresh.
- An XML comment or processing instruction is dropped, and counted as a warning. No `.ork` tag
  carries meaning in one. A comment, a processing instruction or a CDATA section splits a run of
  text in two as it is parsed. The pieces are joined back, because dropping the comment leaves the
  writer nowhere to put the split.

The one thing the tree does **not** keep is XML namespaces. A prefix and its declaration are
dropped, and two attributes differing only by prefix become one. No `.ork` OpenRocket writes uses
them, and a document that declares any says so in a warning.

Writing the document back out uses one fixed style. It isn't W3C Canonical XML, which is a different
thing. It indents by two spaces and writes `<tag/>` for an empty element. It uses character
references for characters that would otherwise change when read again. These are a carriage return
in text, and a tab, newline or return in an attribute. **Reading a document, writing it, and reading
it again gives the same document**. That is what "keeps everything" means here. **Invariant
(tested):** `parse(to_xml(parse(x))) == parse(x)`: by
`hpr_io::ork::tests::any_document_written_and_read_again_is_unchanged` over generated trees, by
`reading_writing_and_reading_again_gives_the_same_document` and
`awkward_text_and_attributes_survive_being_written` on awkward text, and by `cargo xtask ork` over
every real file in the corpus.

### The values inside the tags

A component's numbers sit in leaf elements, and three things about them are not obvious. All three
are mistakes [Loft][loft] made. Each is settled here by what the corpus shows rather than by a
specification, because `.ork` has none. Code: `hpr_io::ork::value`
([API reference](../api/hpr_io/ork/value/index.html)), decided in
[the decision on what a value means][adr-052].

**A dimension may be automatic.** `<aftradius>auto 0.025</aftradius>` means "OpenRocket works this
out from the neighboring components, and 0.025 m (0.082 ft) is what it last worked out". This form is
how OpenRocket 24.12 writes it; older releases may differ
([see below](#checked-against-the-answers-openrocket-cached)). A bare `auto`
(`<outerradius>auto</outerradius>`) is the same with nothing worked out yet. It is the commoner
form: at least 290 of the 407 automatic dimensions in the corpus cache no number. Those are all the
`cd`, `innerradius` and `outerradius` ones. So a reader that resolves them cannot treat the cached
value as a shortcut. HPR Sim keeps both halves: which it is, and the cached number. Keeping only
the number is [a Loft lesson](../decisions-and-roadmap.md#l58): it turned automatic dimensions into
hand-typed ones the next time the design was saved. **Observed:** 407 automatic dimensions across
the corpus, on seven tags.

| tag | Automatic dimensions |
|---|--:|
| `outerradius` | 131 |
| `innerradius` | 80 |
| `cd` | 79 |
| `radius` | 37 |
| `packedradius` | 36 |
| `aftradius` | 30 |
| `foreradius` | 14 |

**A tag may be written under two names.** OpenRocket renamed several and writes both, so an older
reader still finds one. Two of those renames are that and nothing more, and HPR Sim reads either
name, taking the newer. **Observed:** on every element that carries both, the two agree. They agree
on the text, and on the `type`/`method` attribute that says what the number is measured from.

| newer | older | elements with both | Elements agreeing on text | Elements differing on frame |
|---|---|--:|--:|--:|
| `axialoffset` | `position` | 642 | 642 | 0 |
| `instancecount` | `fincount` | 109 | 109 | 0 |

Two that disagree is not something OpenRocket writes, so HPR Sim raises a warning. It does so
whether they disagree on the number or on where the number is measured from.

**Three more pairs look the same and are not.** The newer name of each carries a `method`
attribute (the frame the number is measured in) that the older name never carries:

| newer | older | elements with both | Elements agreeing on text | Elements differing on frame |
|---|---|--:|--:|--:|
| `angleoffset` | `rotation` | 95 | 95 | **95** |
| `angleoffset` | `radialdirection` | 26 | 26 | **26** |
| `radiusoffset` | `radialposition` | 0 | n/a | n/a |

For a long time HPR Sim read neither name of any of them. The two angle pairs agree on the number
every time and differ on the frame every time. `radiusoffset` (on 106 elements) and `radialposition`
(on 536) are never written together at all, so nothing about *them* had been measured. Reading one
as the other would move a component without saying so.

[The step that read all three](../decisions-and-roadmap.md#m3-1b3) settled them without ever having
to say what the older name's frame is. See
[how far off the axis](#the-parts-on-and-inside-the-body), below.

**A stated zero is a value.** `<overridecd>0.0</overridecd>` means no drag at all, not "no
override". Reading it as missing is [a Loft lesson](../decisions-and-roadmap.md#l63), which charged
a zero-drag part full drag. A component declares its own mass, center of gravity and drag
coefficient with three tags. Three more say whether each covers the components inside it. All are
read independently. A part's or a stage's drag coefficient goes into the design as its
`drag_override`, with its own flag. It flies as OpenRocket 24.12 flies it: on the reference area,
once per fin, lug or button, in place of all the part's own drag. See
[A part's stated drag coefficient](../physics/aero.md#a-parts-stated-drag-coefficient) and
[the decision on drag overrides](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0167-a-part-s-drag-override-as-openrocket-flies-it.md).
One on the `<rocket>` element itself has no place in the design and is not applied. No file seen has
one.

**Observed** override tags: `overridemass` 108, `overridesubcomponentsmass` 95,
`overridesubcomponents` 10, `overridecg` 14, `overridesubcomponentscg` 9, `overridecd` 2,
`overridesubcomponentscd` 2. The third of those is the single flag that files before schema 1.9 use
in place of the three per-quantity ones. **Policy:** it is read as OpenRocket 24.12 reads it, as
setting all three, in files of schema 1.4, 1.8 and 1.10 alike. Where a part writes both forms, the
one written later wins, quantity by quantity. `<overridesubcomponents>true</overridesubcomponents>`
then `<overridesubcomponentsmass>false</overridesubcomponentsmass>` covers the parts inside for the
center of gravity and the drag but not the mass. No element in the corpus carries both forms. Eleven
[probe designs](../glossary.md#probe-design) measured this
([the old override flag](../decisions-and-roadmap.md#m2-2e6)), and the tests in
`hpr_validate::openrocket` hold HPR Sim to them. HPR Sim no longer warns about the flag's form. Not
measured: a value other than `true` or `false`, which is dropped with a warning (so the design is
not flown). Also not measured: a flag tag written twice on one part, which is read at its first
copy, with a warning too.

**An override OpenRocket saved into the part's own mass.** OpenRocket 24.12 saves a mass
component under a mass override with the override's figure in its `<mass>` too
([openrocket/openrocket#3398](https://github.com/openrocket/openrocket/issues/3398)). A 0.1 kg
part under a 0.5 kg override is saved as `<overridemass>0.5</overridemass>`, then
`<mass>0.5</mass>`, so its own 0.1 kg is gone from the file. HPR Sim reads `<mass>` as the part's
own mass and `<overridemass>` as the override, as OpenRocket does. So the part weighs what
OpenRocket gives it: 0.5 kg under the override, and 0.5 kg too once the override is cleared in the
saved file. Clear it before saving and OpenRocket's part weighs 0.1 kg again. A file can't say
which mass was meant, so a design saved this way and then cleared weighs the override's figure in
both programs. Check such a part's mass. Three [probe designs](../glossary.md#probe-design) (the
part, it as saved, and it saved with the override cleared) record what OpenRocket saves and
weighs, and `a_mass_override_saved_into_the_mass_is_read_as_openrocket_reads_it` in
`hpr_validate::openrocket` holds HPR Sim to all three (issue
[#916](https://github.com/nrdptel/fusionspace-eridanus/issues/916)).

#### A stage's mass and center of gravity overrides

**A stage's override** is read as OpenRocket 24.12 weighs it, and that depends on the override's
flag. A mass override that doesn't cover the stage's parts is added to them and flies. An
override that covers the parts leaves them where the design puts them, as OpenRocket does
(**The inertia where an override covers the parts**, below). What is still refused is in the
last bullet below. A flag of `true` says the override covers the stage's parts: in OpenRocket, the override's
box for all subcomponents is ticked ("override for all subcomponents", in its user guide's words).
The override is then the whole stage's. With the box unticked the flag is `false`, and the guide
says the value "is added to the calculated value". The guide says so of the center of gravity
too, but OpenRocket 24.12 itself changes nothing for a center alone (the table's second row). A
flag that isn't written reads as `false`, even when the other flag is written. The older single
flag saying `false` reads as `false` too. The probes measured this in schema 1.10 files, and the
older flag in schema 1.4. The reader applies it to every schema.

[Probe designs](../glossary.md#probe-design) measured where the
[added mass](../glossary.md#added-mass-a-stages) goes. The table is for the one-stage probes'
stage: parts that weigh 0.40 kg, centered 0.470 m (1.54 ft) aft of the tip,
with a 2 kg mass override, a center of gravity override at 0.4 m (1.3 ft), or both.

| The stage's override | OpenRocket's stage | In the design |
|---|---|---|
| mass, flag `false` or not written | 2.40 kg at 0.470 m (1.54 ft): the 2 kg sits at the parts' center | an `added_mass` of 2 kg |
| center alone, flag `false` or not written | 0.40 kg at 0.470 m (1.54 ft): no effect | nothing |
| both, flags `false` or not written | 2.40 kg at 0.412 m (1.35 ft): the 2 kg sits at 0.4 m (1.3 ft) | an `added_mass` of 2 kg at 0.4 m (1.3 ft) |
| mass flag `false` or not written, center flag `true` | 2.40 kg at 0.4 m (1.3 ft): the parts stay, the 2 kg sits at 0.4 m (1.3 ft) | an `added_mass` of 2 kg, under the stage's center override, its parts in place |
| both, mass flag `true`, center flag `false` or not written | 2.00 kg at 0.4 m (1.3 ft), exactly as with both `true` | the stage's mass and center overrides, its parts in place |
| center alone, flag `true` | 0.40 kg at 0.4 m (1.3 ft): the parts stay | the stage's center override, its parts in place |

**Policy:** the reader follows the table for a stage on the axis and for a
[parallel stage](../glossary.md#parallel-stage) alike, and raises no warning for any row, so it
no longer holds such a design back.
[A stage's added mass](../physics/design.md#a-stages-added-mass) gives the rule and a worked
example, and the decision records give the measurements: [a stage on the axis][adr-335] and
[a parallel stage][adr-341].

- **Where the mass sits.** With no center stated it sits at the center of that stage's own parts,
  and moves neither the center nor the inertia about it. On a rocket of two stages, the lower
  stage's added mass sits at the lower stage's parts' center, not the rocket's. A stage's pods
  are among its parts. A center that doesn't cover the parts is a
  [station](../glossary.md#station) measured from the stage's forward end, and the mass sits
  there, as far off the axis as the parts' center is: on it, unless the parts' center is off
  it, as one pod alone puts it.
- **On a parallel stage** the table holds on each pairing probed there: eight pairings with
  each flag written (four of both overrides, four of one), with three boosters and with one,
  and the mass alone and both overrides with no flag written, with three. A flag left out beside one that is written, and the older single
  flag, weren't probed on a parallel stage. One piece of code reads both kinds of stage, so they
  are read as on a stage on the axis. The record holds 49 probes in all, four of them with no override as baselines: 40 with three boosters
  beside the core or with one, and 9 of two stages on the axis, one or both weighing nothing.
  The mass is added once to the set of boosters, not to each. With no center
  stated it sits at the boosters' center. A center that doesn't cover the
  parts is a station from the parallel stage's forward end, and the mass sits there as far off
  the axis as the boosters' center: 52 mm (2.0 in) off with one booster. The boosters carry the
  mass away when they drop. On the 25 of those probes with boosters that HPR Sim lays out
  (places every part and weighs each stage), the
  parallel stage alone matches OpenRocket's mass within 5 parts in 10 million, its center within
  0.2 µm and both inertias within 3 parts in a million. OpenRocket gives one inertia across the
  axis, the one about its y axis. One booster hangs off the axis along that axis, so how far
  off it is adds nothing to OpenRocket's figure. With one booster, then, the parallel stage's
  and the rocket's inertias across the axis are compared about the body axis the booster lies
  along, where HPR Sim's has no such term either.
- **On the stage a parallel stage hangs on,** an added mass at a station flies. With three
  boosters, that stage and the whole rocket match OpenRocket's mass and center within the same
  bounds. Their inertias are held by what the override adds to them: within 5 parts in 10
  million of what it adds in OpenRocket, or within 1e-9 kg·m² where it adds less than
  0.002 kg·m². The smallest addition across the axis, 0.000061 kg·m² to the rocket, is held to
  1e-9 kg·m², which is 16.4 parts in a million of it.
  About the axis it adds nothing in either tool. The cases still refused there are in the last
  bullet.
- **A motor doesn't move it.** OpenRocket's rocket at launch and at burnout is the motor added to
  the structure above, with the added mass where the structure put it (four more probes, on an
  airframe with an AeroTech H128W aboard).
- **The inertia where an override covers the parts** is OpenRocket's rule: the parts stay where
  the design puts them, and the stage's inertia is theirs about the stage's center. The mass an
  override adds, and an added mass with no station, sit at that center and add no inertia. The
  reader gives such a stage `"override_rule": "parts_in_place"`
  ([Overrides](../physics/design.md#overrides)). On the one-stage probes HPR Sim's inertias match
  OpenRocket's within 3 parts in a million, and on the motor's airframe the inertia the override
  adds to the structure is within 1e-9 kg·m² of OpenRocket's. On the two probes of a rocket of two
  stages with the override on the lower, OpenRocket's figure is below what the stage's tube alone
  has about the stage's center, so no stage that keeps its parts in place gives it: the rocket's
  inertia across the axis is now 4.95% over OpenRocket's (a center beside an added mass) and 3.33%
  over (a mass that covers the parts, beside a center that doesn't), where it was 1.5% and 18.5%
  (worse on the first, better on the second); about the axis the two agree. That difference
  stands: HPR Sim won't close it, and a test pins both figures
  ([the decision that it stands][adr-342]). With a motor aboard OpenRocket sums the same way: on the motor's
  airframe, under an added mass beside a center that covers the parts, HPR Sim's rule gives an
  inertia across the axis 1.6% under OpenRocket's at launch and 1.1% under at burnout, worked by
  hand from OpenRocket's records, its motor's term in both. Closing that gap is open work:
  [M2.3d9, the inertia with a motor aboard](../decisions-and-roadmap.md#m2-3d9).
  [The decision record][adr-340] gives the measurements.
- **A parallel stage's override that covers its parts** leaves the boosters in place too, and
  the reader gives it the same rule. Until this was measured it was read as a pod set's override:
  one body, scaled and moved whole, whose inertia across the axis is more than 37% off
  OpenRocket's on each such probe. The parallel stage alone now matches OpenRocket's within the
  bounds above. The whole rocket's inertia across the axis doesn't. OpenRocket sums each
  booster from where the design puts it, with its own mass, and adds a point at the parallel
  stage's center, the stated one where the override states one. Under a mass that covers the boosters that point is the whole stated mass, so
  the boosters' own is counted beside it. It takes the rocket's center from the stage as
  overridden. A stage weighed as one body can't give that sum and OpenRocket's inertia for the
  stage alone. `openrockets_sum_with_a_parallel_stages_covering_center_is_no_bodys` works the
  sum from OpenRocket's records on all ten such probes. With an added mass beside a center that covers the boosters,
  the override adds 0.63% of OpenRocket's inertia less with three boosters and 0.22% less with
  one. With a center that doesn't cover the boosters beside a mass that does, it adds 0.79% and
  0.27% less, and about the axis 0.103% less with one booster. Closing those is open work:
  [M2.3d14, the rocket's inertia beside a parallel stage's covering override](../decisions-and-roadmap.md#m2-3d14).
  Where every override covers the boosters (a mass, a center, or both), the shortfall is
  0.070% to 4.673%, and about the axis, with one booster under a covering mass, 0.103%.
  No increment is planned for this yet;
  [#1432](https://github.com/nrdptel/fusionspace-eridanus/issues/1432) records it, and a flight
  of such a design warns of it, as one whose stage on the axis states its mass or its center
  with the box ticked warns of [#1424](https://github.com/nrdptel/fusionspace-eridanus/issues/1424)
  ([the flight-path warnings](../VALIDATION.md#the-flight-path-warnings)).
- **A center alone that doesn't cover the parts** changes nothing in OpenRocket. It is left out
  of the design and kept as the file wrote it, so an export writes it back. If you edit the
  stage to give it a mass, a center or an added mass, the export writes your values and drops
  the kept center tag and the flags kept with it, so the stage reads back as you edited it
  ([#1479](https://github.com/nrdptel/fusionspace-eridanus/issues/1479)). A center kept because
  it isn't a number goes back beside an edited mass, and gives way only to an edited center.
- **A flag that says neither `true` nor `false`** is warned of where it is read, which holds the
  design back, and is taken as not written.
- **An export** writes an added mass back as a mass override whose flag is `false`. One with a
  station is written beside a center override whose flag is `false` too. So an added mass read
  from a file that wrote no flag, or the older single flag, comes back with the per-quantity
  flags, which read the same. A design built in the library can hold what a `.ork` can't say: an
  added mass beside a whole-stage mass, or a station beside a whole-stage center. The added mass
  is then left out, with a warning. A stage under HPR Sim's default rule with a mass or center
  override and no stated inertia is written with a warning too: OpenRocket, and the reader, weigh it with its parts in
  place.
- **Not flown yet,** each refused by name, never guessed:
  - *On the stage a parallel stage hangs on,* an added mass above zero with no station, and one at a
    station where the parallel stage is one booster off the axis. OpenRocket weighs that stage with its
    boosters while they hang there. With a mass and no center stated, and no override on the
    parallel stage, OpenRocket puts the added mass 39 mm (1.5 in) aft of where it sits once three
    boosters are gone, and 14.4 mm (0.57 in) aft with one. At a station beside one booster, the
    added mass sits 2.7 mm (0.11 in) off the axis, and on the axis once the booster is gone.
    Either way it moves when they drop. HPR Sim's stage is one body that keeps its center
    ([M2.3d11, the stage a parallel stage hangs on](../decisions-and-roadmap.md#m2-3d11)).
    An override that covers that stage's parts is refused there as before
    ([Parallel stages](#parallel-stages)).
  - *An added mass above zero with no station, on parts that weigh nothing.* On the six probes
    with no center stated, OpenRocket puts it at the rocket's tip, even for a lower stage that
    starts 0.8 m (2.6 ft) aft of it. The tip is as far forward as a mass can sit, so no
    placement reads the stability margin higher, and HPR Sim doesn't take it without saying so. On the two with a center that covers the parts beside
    it, OpenRocket puts it at that center
    ([M2.3d12, an added mass on parts that weigh nothing](../decisions-and-roadmap.md#m2-3d12)).
  - *A flight with a mass that moves, a mass that is released, or a parting through a stage,*
    where that stage carries an added mass
    ([M2.3d13, flights that move, release or part](../decisions-and-roadmap.md#m2-3d13)).

The tests `a_stage_override_not_covering_its_parts_adds_to_them` (19 probes),
`a_stage_override_covering_its_parts_beside_one_that_does_not` (10 probes),
`a_motor_aboard_does_not_move_a_stages_added_mass` and
`a_stages_added_mass_sits_among_its_pods_and_level_with_their_center` (6 probes with pods) in
`hpr_validate::openrocket` hold HPR Sim to
OpenRocket's mass, center and both inertias, but for two cases: on the probes with pods or a motor
aboard they hold the inertia the override adds, and the two lower-stage probes hold mass, center
and roll and pin the inertia across the axis at 4.95% and 3.33% over. And `a_stage_override_not_covering_its_parts_is_read_and_written_back` in
the `.ork` writer holds the export. `openrockets_lower_stage_sum_is_below_its_parts_in_place` and
`openrockets_inertia_with_a_motor_aboard_is_the_same_sum` reproduce OpenRocket's own sums from
its records: the first checks why no stage that keeps its parts in place gives its figures, and
the second pins the 1.6% and 1.1%. The command line's test
`sim_flies_a_ork_stage_whose_override_adds_to_its_parts` flies one of the probes through
`hpr sim`, with no warning. For a parallel stage,
`a_parallel_stages_override_not_covering_its_parts_adds_to_them` and
`a_parallel_stages_override_covering_its_parts_leaves_them_in_place` hold the parallel stage
alone and the rocket and pin the rocket's shortfalls,
`an_added_mass_at_a_station_on_the_stage_boosters_hang_on` holds the stage the boosters hang on,
and `every_placement_probe_is_checked` counts the 49 probes: 27 laid out and 22 refused, each
refusal pinned beside what OpenRocket does there.
`sim_flies_a_ork_parallel_stage_whose_override_adds_to_its_parts` flies two of them through
`hpr sim`, their boosters dropping with the added mass. It flies the same airframe with the
mass at a station on the stage the boosters hang on too, and they drop as light as they were. Until this was read, such a stage was held back
([#1225](https://github.com/nrdptel/fusionspace-eridanus/issues/1225)): taking the override as
the whole stage's would be the flattering side. A stage whose override adds 300 g of paint would
weigh 300 g in all: far too light, so its descent rate would read low.

[adr-335]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0335-a-stage-s-added-mass-as-openrocket-weighs-it.md
[adr-340]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0340-a-stage-s-overrides-leave-its-parts-in-place-as-openrocket-weighs-them.md
[adr-341]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0341-m2-3d8-in-five-a-parallel-stage-s-added-mass-first.md
[adr-342]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0342-the-errors-before-the-remaining-openrocket-parity-probes.md

### Warnings, not failures

A design written by an older OpenRocket, or by another program, should still open. Everything that
departs from [F] but leaves the file readable is a warning that travels with the result
(`hpr_io::ork::Warning`), not an error:

| kind | means | raised for |
|---|---|---|
| `Skipped` | a whole part was left out | a **component** this reader cannot give an honest shape ([below](#what-is-left-out-and-why)), its warning saying [what that does to the numbers](#what-a-part-left-out-does-to-the-numbers); an **attachment** entry that could not be decompressed, or one that would pass the unpacking limit; a second `<rocket>` in a file, or a second `<motormount>` in a part, since the first is the one read; a damaged *design* entry is an error, not a warning |
| `Dropped` | a value was left out | a comment or processing instruction; an XML namespace; a tag whose text is not the number, count or flag it should be; two names for one value that disagree; a [size or a count the file does not give](#a-size-or-a-count-the-file-leaves-out), read as zero or one |
| `Unusual` | read as it stands | a schema version past 1.11; no `creator` attribute; a design entry not called `rocket.ork`; a surface finish or an axial-offset method this reader has no rule for; an automatic radius with nothing to take, given OpenRocket's 25 mm (0.98 in) default; a part inside an inner tube set off the body's axis, placed from the body's axis ([below](#clusters)); a packed part with [no packed length](#a-size-or-a-count-the-file-leaves-out); a `<rocket>` holding nothing |

**Observed:** reading the corpus's containers and documents raises **no warnings at all**: every
file that opens is ordinary. Building a *rocket* from those documents raises 10 warnings over 73
readable files: 1 skipped and 9 unusual ([what they are](#what-the-warnings-are)). Every kind of
warning the container and document readers
can raise is therefore exercised by a test rather than by a file anyone shipped.

Only these stop a read:

- bytes that are none of the three containers;
- a damaged zip or gzip;
- a zip with no entry that could be the design;
- a design that is not UTF-8, or not well-formed XML;
- a root element that is not `<openrocket>`;
- a `version` attribute that is missing or is not `major.minor`;
- a document that nests more than 64 elements deep;
- a tag that holds, with the tags up to it, more attributes and XML namespaces than can be checked
  against each other quickly. The limit is 100 million comparisons, and no real file seen asks for 200,000
  ([`hpr_core::xml`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-core/src/xml.rs));
- a design of more than 4,096 components, every element inside a `<subcomponents>` counted, its
  stages too ([the design model: the tree](../physics/design.md#the-tree));
- a gzip, or a zip's design entry, that unpacks to more than 256 MiB. Another entry of a zip that
  would pass that limit is left out, with a warning.
- a document that [holds or repeats more than any design does](#what-a-design-holds-and-repeats):
  over 2,000,000 elements and pieces of text, a path of element names over 1,024 bytes, or a
  `configid`, `<id>` or event word over 256 bytes.

#### A size or a count the file leaves out

In the first six rows of this table, HPR Sim reads a missing size as zero and a missing count as one,
and warns, naming the tag. OpenRocket 24.12 reads a value of its own there instead. So the design
HPR Sim reads isn't the one OpenRocket shows, and no configuration of it is flown, as of any rocket
[not read as written](#which-configurations-the-rocket-flies). To fly it, open the design in
OpenRocket, set the size to your rocket's real one, and save the design again. The other rows are read as
OpenRocket reads them, and fly. A fin's root chord or height, or a tube's length, is read as zero
when it's left out, and the design is then refused.

OpenRocket's values were measured by running it on small designs, each with one tag taken out
([the script][left-out-tags]):

| tag left out | the default OpenRocket 24.12 reads | HPR Sim reads |
|---|---|---|
| a fin's tip chord and its sweep, `<tipchord>`, `<sweeplength>` | 0.05 m (2.0 in), 0.025 m (0.98 in) | 0 m (0 in) |
| the length of a fin's tab, `<tablength>` | 0.05 m (2.0 in) | none, so no tab |
| how far apart two or more launch lugs or rail buttons sit, `<instanceseparation>` | 0.06 m (2.4 in) for lugs, 0.0582 m (2.29 in) for buttons | 0 m (0 in) |
| a parachute's `<diameter>` | 0.3 m (12 in) | 0 m (0 in) |
| how long and wide a streamer's strip is, `<striplength>`, `<stripwidth>` | 0.5 m (20 in), 0.05 m (2.0 in) | 0 m (0 in) |
| `<instancecount>` of fins, tube fins, a pod set or a parallel stage | 3 fins, 6 tube fins, 2 pods, 2 stages | 1 of each |
| a parachute's `<linecount>`, `<linelength>` | 6 lines, 0.3 m (12 in) long | the same |
| a shock cord's `<cordlength>` | 0.4 m (16 in) | the same |
| `<instancecount>` of a launch lug or a rail button | 1 lug or button | the same |
| a rail button's `<baseheight>` and `<flangeheight>` | 0.002 m (0.079 in) each | the same |
| a fin tab's height, `<tabheight>` | a height of 0 m (0 in) | the same |
| a motor mount's `<overhang>` | 0 m (0 in) | the same |
| `<packedlength>` of a mass, a parachute, a streamer or a shock cord | 0.025 m (0.98 in) | the same, with a warning |
| `<packedradius>` of any of those | 0.0125 m (0.492 in) | the same |

[left-out-tags]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/left_out_tags.py

Where both programs read the same, nothing is said, but for a packed length. Shroud lines and a shock
cord do nothing but weigh, so HPR Sim takes OpenRocket's own: six parachute lines 0.3 m (12 in) long, and
a shock cord 0.4 m (16 in) long. The test
`hpr_io::ork::tests::a_size_or_a_count_left_out_is_said` holds every row but
the last two to OpenRocket's value. Those two were measured on
[probes of their own](../physics/mass.md#packed-parts).

**A packed length left out can make the margin read high.** The length sets where the part balances.
Take a part 0.35 m (14 in) long whose front end is held in place. With the tag taken out it is
0.025 m (0.98 in) long, so it balances 0.16 m (6.4 in) further forward, and the rocket with it.
OpenRocket shows such a rocket the same way, so HPR Sim flies it, and a warning says what the length
was read as.

#### Why the size and the depth are limited

A deflate stream can expand by about a thousand to one. A `.ork` of a megabyte can therefore ask for
more than a gigabyte of memory. One of forty megabytes can ask for more than a machine has. Running
out is an abort, not an error. So a read decompresses at most 256 MiB out of one archive (the
largest in the corpus unpacks to 2,052,024 bytes, document and attachments together). An entry that
would pass the limit is left out with a warning. If the entry left out was the design, the read
fails rather than returning half a file. `hpr_io::ork::container::unpack_within` takes another
limit, for a caller with less memory to spend.



Reading descends the tree, and so does the XML parser underneath. A file written to nest deeply
enough exhausts the stack. That is a crash rather than an error, and
[the Loft lesson on malformed files](../decisions-and-roadmap.md#l56) asks for an error. Feeding
`roxmltree` documents of increasing nesting in a debug test build, on a 2 MiB test-thread stack, it
read 120 levels and died on 130. The process aborts, so this one measurement cannot itself be a
committed test. The figure also moves with the stack a platform gives a thread. That is the argument
for not relying on it.

So HPR Sim counts the nesting **before** the text reaches the parser. The scan skips comments, CDATA
and processing instructions and tracks quotes. HPR Sim refuses anything past 64 levels. The scan can
only ever count *more* levels than a parser will descend. XML forbids a raw `<` in an attribute
value, so every element start it sees is a real one. A test,
`hpr_io::ork::tests::the_depth_scan_never_undercounts`, holds the scan to that over generated
documents.

**Observed** for the depth, over the 73 files that open: 53 nest 11 deep. The distribution runs 4,
7, 9, 10, 11, 12, 13, 14 and 17. An ordinary single-stage design reaches 11. The deepest, at 17, is
OpenRocket's own parallel-booster example, where each nested stage or inner tube costs two levels
and a component's appearance three. So 64 leaves about three more levels of nesting than anything
anyone has written.

#### What a design holds and repeats

A small file can also ask for memory by repeating itself. A mount's id stands in every
configuration, a motor's curve in every configuration that flies it, and an element's path in every
warning about it. A `.ork` of 0.6 to 14 kB took 0.45 to 1.2 GB that way. So HPR Sim holds each of
these to a limit far above any design at hand:

| what | limit | most in the designs at hand | past it |
|---|---|---:|---|
| elements and pieces of text (`MAX_NODES`) | 2,000,000 | 331,812 | the read stops |
| a path of element names (`MAX_PATH_BYTES`) | 1,024 bytes | 185 | the read stops |
| a `configid`, `<id>` or event word (`MAX_WORD_BYTES`) | 256 bytes | 36 | the read stops |
| thrust-curve samples of all a design's motors, each configuration's counted (`MAX_CURVE_SAMPLES`) | 250,000 | 2,587 | the motor has no curve, and its configuration says why it isn't flown |
| comments named one by one (`MAX_LISTED_COMMENTS`) | 1,000 | 1 | one warning counts the rest |
| a warning's message (`MAX_MESSAGE_CHARS`) | 2,000 characters | 657 | the message is cut and ends in `…` |
| the reason a configuration keeps for not being flown (`MAX_REASON_CHARS`) | 400 characters | 313 | the reason is cut the same way; the warning keeps up to 2,000 characters |
| elements, attributes and pieces of text kept unread (`MAX_KEPT`) | 50,000 | 1,894 | the design is read and flown, but not written as a `.ork`, `.hpr` or `.hprz` |

The designs at hand are 312 different `.ork` files: the repository's own and those of the reference
checkouts, which aren't in the repository. The limits are constants of `hpr_io::ork`.

- **Too many elements.** Nearly all of a large design's elements are the rows of its stored flights.
  To make one smaller, delete simulations in OpenRocket, or save the design without their data.
- **Names are never refused.** A name is what a person typed. A part's, a design's or a
  configuration's is read whole, however long, and cut only where a warning quotes it.
- **A long tag name is refused, not shortened.** A tag's name is the program's word, not the
  person's, and no program that writes designs has one near the limit.

### Checked against real files

`cargo xtask ork` reads every `.ork` in the reference library and in the OpenRocket jar's example
set, writes them back out, reads them again, and reports counts. The private corpus stays private:
the per-file detail goes to a gitignored `corpus-out/`, and only counts are published. On
September 23, 2026, excluding generated `refs/scratch/` files:

| | |
|---|---|
| files found | 75 |
| opened | 73 |
| written and read back unchanged | 73 |
| warnings raised reading the container and the document | 0 (building a *rocket* from them raises 10; see [below](#what-the-warnings-are)) |
| refused, not well-formed XML | 2 |
| deepest nesting | 17 |
| elements holding text beside children | 48, in 19 files |
| largest unpacked (document and attachments) | 2,052,024 bytes |

The two that do not open are hand-written fixtures for Loft's browser tests, and neither is XML: a
`<databranch>` is closed with `</flightdata>`. Python's `expat` refuses both at the same lines
HPR Sim does, so this is the files' fault and not the reader's. They are listed by name in the
survey, which fails if either one ever behaves differently.

Here the *reference library* is every `.ork` under `refs/`, fetched by `cargo xtask refs fetch`. It
leaves out the private flight collection's own designs (two older repositories copied into it are
read). The 17 example designs inside the OpenRocket jar (also under `refs/`) are counted with it
unless a table lists them apart.

**Apart from the two Loft fixtures, every file imports without an error.** An import error is a file
that does not read, or a
design that reads but does not lay out. Warnings are not errors, because a warning never stops an
import. The survey counts both kinds of error for each source. On October 23, 2026, excluding generated
`scratch/` files from the default scan:

| source | files | Files read | Files laid out | errors |
|---|--:|--:|--:|---|
| the private design library (`loft-fixtures`, now copied into the private flight collection) | 27 | 27 | 27 | 0 |
| the OpenRocket 24.12 jar's examples | 17 | 17 | 17 | 0 |
| everything else under `refs/` | 31 | 29 | 28 | 2 (the two Loft fixtures that are not XML) |

One file in the last row reads but holds no design, so it has nothing to lay out.

**What you can check yourself.** The corpus is not public, so these counts are not reproducible on a
fresh clone. `cargo xtask ork` needs `cargo xtask refs fetch` first, and stops with "no .ork files
found" without it. What *is* reproducible anywhere is everything the tests cover:
`cargo test -p fusionspace-hpr-io`, and the same command on any `.ork` files you have, with
`cargo xtask ork --dir <path>`.

[api]: https://hpr.fusionspace.co/api/hpr_design/tree/struct.Rocket.html
[adr-309]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0309-a-fin-tab-weighed-as-stated.md
[adr-051]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0051-m3-1-split-and-the-ork-document-kept-whole.md
[adr-052]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0052-what-a-ork-value-means-automatic-dimensions-two.md
[loft]: https://github.com/nrdptel/fusionspace-loft
[debrief]: https://github.com/nrdptel/fusionspace-debrief

#### Snapshots of public designs

Seven small designs from [Loft][loft], the project owner's earlier tool, are committed in
`validation/fixtures/ork/loft-demo/` (MIT). The test
`hpr_io::ork::tests::loft_demo_designs_read_as_snapshotted` reads each with `hpr_io::ork::design`.
It also reads a synthetic design whose motor flies from the bundled catalog. It compares a summary
of what it reads with a committed [`insta`](https://insta.rs) snapshot. A snapshot is a saved copy
of the output that the next run must match. Each summary records:

- the stages and body components;
- the structure's mass and center of mass, to nine significant figures;
- the motor configurations, and which of them fly;
- the recovery settings and the stored simulations;
- what is kept in [`x-openrocket`](#what-the-simulator-keeps-for-writing-the-file-back), and every
  warning.

**A snapshot shows that the reading has not changed, not that it is right.** None of these numbers
is compared with another program here. The geometry is, in
[the next section](#checked-against-rocketserializer). For example, `demo-stable.ork` is a 38 mm
(1.5 in) trainer on an AeroTech H128W. Its snapshot says the structure weighs 0.540 kg and that its
one configuration flies (`"flown": ["cfg-38-stable-h128"]`). It warns that the motor's bundled
curve file is more than 1% from ThrustCurve.org's figures
([motors](#motors-and-their-configurations)). Each field's meaning is in the section of this page
that reads it.

**When a snapshot changes,** the test fails and shows the old and new output. Run
`cargo insta review` (from `cargo install cargo-insta`) to see them side by side, and accept only a
change you can explain. You can also rerun with
`INSTA_UPDATE=always cargo test -p fusionspace-hpr-io` and read the diff in git. The new `.snap`
file goes in the same pull request. The private reference library is never snapshotted.
`cargo xtask ork` reports it only as counts, as above.

#### Checked against RocketSerializer

**In short.** [RocketSerializer][rocketserializer] is a second program that reads `.ork` files.
RocketPy's team wrote it to turn an OpenRocket design into RocketPy's inputs. This check compares
HPR Sim's reading of each design's shape with RocketSerializer's. Where the two differ, OpenRocket
itself, run on the same file, decides which is right.

On September 23, 2026 the current scratch-excluding check covered 71 designs. Of 1,171 numbers:
- HPR Sim matched RocketSerializer on 1,061;
- on the other 110, OpenRocket gave HPR Sim's number, not RocketSerializer's;
- HPR Sim never differed from both.

**Every one of HPR Sim's 1,171 numbers is also OpenRocket's.** That includes the 1,061 where it
matched RocketSerializer. So no agreement here is a mistake the two readers happen to share.

This checks the *reading*: the dimensions in the file, and where each part sits. It does not check
mass, the center of gravity, or any physics. The ongoing [M2.2](../decisions-and-roadmap.md#m2-2)
work compares those properties, motors, stored results and flights with OpenRocket; completed
mass-property results are in [Mass properties](../physics/mass.md).
The check was added by [M3.1d2](../decisions-and-roadmap.md#m3-1d2), the roadmap step that finished
reading `.ork` files, and [ADR-059][adr-059] records how it was decided.

**What is compared.** What RocketSerializer reports about the airframe's shape:

| part | numbers |
|---|---|
| the nose cone | its shape, length and base radius, and, for a Haack series nose, its shape parameter (0 for a Von Kármán nose) |
| each transition | its length, and its radius at each end |
| each trapezoidal or elliptical fin set | the number of fins, root chord, tip chord, span, sweep, [cant](../glossary.md#cant) and cross-section (square, rounded or airfoil edges) |
| each of those parts | its [station](../glossary.md#station): where its front sits, in meters aft of the nose tip |
| the rocket | its body radius: the largest radius the file writes as a number |

RocketSerializer also reports each part's name. It reports a fin set's sweep angle when the file
writes one (the files here write the sweep as a length). Those are not compared.

**How a difference is settled.** A script, `validation/oracles/rocketserializer/geometry.py`, runs
RocketSerializer's *extractors*, the functions it uses to pull each part out of a file, on every
design. It also asks OpenRocket 24.12, loaded on the same file, for each of the same numbers. It
writes what both programs read to a JSON file, the *record*. `cargo xtask ork` then compares
HPR Sim's reading with the record. Two numbers count as the same when they differ by less than 1
part in $10^9$:

- If HPR Sim's number is RocketSerializer's, they **agree**.
- If it is not, but it is OpenRocket's, then **RocketSerializer differs**.
- Otherwise **HPR Sim differs**, and the survey fails.

Whatever RocketSerializer says, the survey also fails when one of HPR Sim's numbers is not
OpenRocket's. Otherwise a mistake HPR Sim and RocketSerializer made together would pass as
agreement. One such case is known. OpenRocket limits a fin's cant to 15°. HPR Sim and
RocketSerializer take a larger cant as written, so the survey would fail on such a file.
[Issue #148](https://github.com/nrdptel/fusionspace-eridanus/issues/148) tracks what HPR Sim should do. No file here
cants a fin past 15°.

**A worked example.** Loft's public `demo-dual-deploy.ork` puts its fin set at the bottom of the
booster tube. The same tube also holds the drogue parachute, packed 0.08 m (0.26 ft) long, listed before the
fins in the file. The parachute sits inside the tube, so it adds nothing to where the fins are.
The file places the fins relative to the tube's aft end. OpenRocket and HPR Sim both put the
fins' front 1.45 m (4.8 ft) aft of the nose tip. RocketSerializer adds
up the lengths of every part listed before the fins in the same tube, the parachute's 0.08 m (0.26 ft)
included. So it puts them at 1.45 + 0.08 = 1.53 m. The record keeps that sum of earlier lengths
for every part, so this cause is checked, not assumed.

**The results.** From `cargo xtask ork` on September 23, 2026, over the 75 files it finds. They are the
reference library under `refs/` (excluding generated `refs/scratch/`) and the 17 examples inside
the OpenRocket jar:

| | all designs | Counts, each file once |
|---|--:|--:|
| designs compared (files OpenRocket opens) | 71 | 51 |
| numbers compared | 1,171 | 855 |
| HPR Sim agrees with RocketSerializer | 1,061 | 772 |
| RocketSerializer differs, and HPR Sim's number is OpenRocket's | 110 | 83 |
| HPR Sim differs from both | **0** | **0** |
| HPR Sim's number is OpenRocket's | 1,171 | 855 |

Some files are in the library more than once: 13 of Loft's private designs are copies of the jar's
examples, for one. The second column counts each file's content once.

The 110 differences, by cause:

| cause | count |
|---|--:|
| a fin set's station: RocketSerializer adds the lengths of the parts before it in its parent, as in the worked example | 75 |
| a transition's radius: RocketSerializer looks transitions up in OpenRocket by name, and takes the first of that name | 15 |
| no cause shown | 20 |

**Stations rest on OpenRocket.** RocketSerializer does not read a station, or a transition's
radius, from the file. It loads the design into OpenRocket and walks OpenRocket's tree, adding up
lengths as it goes. That is where the worked example's extra 0.08 m (0.26 ft) comes from. So its
stations are not an independent reading. It agrees with HPR Sim on 5 of the 93 fin sets' stations
and 18 of the 22 transitions'. The rest are among the 110 above, where HPR Sim's station is
OpenRocket's. For stations this is really a check against OpenRocket alone. For lengths, chords, spans, counts and
cant, which RocketSerializer reads from the file, it agrees with HPR Sim every time.

For the 20 with no cause shown, the reason RocketSerializer's number differs has not been traced.
In each of them HPR Sim's number is OpenRocket's, and the per-file record holds all three programs'
numbers:
- 17 are stations, 13 of fin sets and 4 of transitions.
- 1 is a nose cone's base radius, and 1 is the body radius.
- 1 is a nose cone's shape: a nose written as an `ogive` of shape parameter 0. OpenRocket draws it
  as a cone, and so does HPR Sim, while RocketSerializer passes on the word `ogive`.

**Four things OpenRocket does that the check allows for.**

- **A design worked out again.** OpenRocket's first reading of an automatic radius can differ from
  the answer it settles on. OpenRocket reaches that answer once it works the design out again
  ([when an automatic radius has nothing to take](#when-an-automatic-radius-has-nothing-to-take)).
  The script saves each design once, to a throwaway, before it reads anything. So every number in
  the record, RocketSerializer's included, comes from the settled design.

- **A canted fin.** OpenRocket turns a canted fin about the middle of its root chord. That moves
  the front of the root aft by half the chord times $(1 - \cos\delta)$, where $\delta$ is the cant.
  For a 0.495 m (1.62 ft) root at 1°, as in the OpenRocket jar's *Simulation extensions* example,
  that is 38 µm. The file places the root before it is turned, and so does HPR Sim. So the script
  reads OpenRocket's station with the cant set to zero, then puts the cant back. It keeps the
  turned station too. For all 10 canted fin sets, the turned station is aft of the unturned one by
  exactly that amount, and `cargo xtask ork` checks it.
- **A shape word.** An ogive of shape parameter 0 is a cone
  ([the spine](#the-spine-stages-and-body-components) says why). To tell which shape OpenRocket
  really draws, the script records OpenRocket's radius a quarter, a half and three quarters of the
  way along the nose. HPR Sim's profile is compared with those three radii: all 69 noses
  RocketSerializer reports match. So a
  nose's shape counts as OpenRocket's when OpenRocket draws HPR Sim's profile, whatever word it
  uses.
- **A leading comment.** OpenRocket 24.12 refuses a file that begins with a long enough comment. For
  3 files, the script removes the comment from the copy OpenRocket reads, and the record says so.

**What it leaves out.**
- RocketSerializer reports no body tube, inner part, mass, fin thickness, freeform fins or tube
  fins. None of those is compared here.
- 6 parts inside pods or parallel stages are not compared. HPR Sim reads pods since
  [M1.13b](../decisions-and-roadmap.md#m1-13b) and parallel stages inside a body tube since
  [M4.5m](../decisions-and-roadmap.md#m4-5m), but the cross-check still leaves their parts out
  ([issue #211](https://github.com/nrdptel/fusionspace-eridanus/issues/211)).
- 3 values RocketSerializer gives nothing for are not compared. 1 is a body radius, in a file
  that writes every radius as `auto`. 2 are fin cross-sections, in a file that writes none.
- 4 files are not compared, because OpenRocket 24.12 does not open them. One is Loft's
  `demo-quirks.ork`, whose parallel stage sits directly under the rocket. Two are the Loft fixtures
  above that are not XML. The fourth holds no design.

**Run it yourself.** CI does not run RocketSerializer or OpenRocket. It holds HPR Sim to their saved
output for the seven public Loft designs, `validation/fixtures/ork/rocketserializer-loft-demo.json`,
with `cargo test -p xtask rocketserializer`. OpenRocket opens six of the seven. Of their 80
numbers, 74 agree, and the other 6 are fin stations that RocketSerializer adds earlier lengths to,
as in the worked example.

To make a record yourself you need Python 3.11, [`uv`](https://docs.astral.sh/uv/), Java 17 and
the OpenRocket 24.12 jar (`cargo xtask refs fetch` downloads the jar to `refs/openrocket/`). From
the repository root:

```sh
# Once: an environment of its own, with every package pinned.
uv venv -p 3.11 refs/venv-rs
uv pip install -p refs/venv-rs --no-deps -r validation/oracles/rocketserializer/requirements.txt

# The seven public designs, written over the committed record; nothing should change:
refs/venv-rs/bin/python validation/oracles/rocketserializer/geometry.py \
    validation/fixtures/ork/rocketserializer-loft-demo.json validation/fixtures/ork/loft-demo
git diff validation/fixtures/ork/

# The whole reference library and, with --jar, the jar's example designs; then compare:
refs/venv-rs/bin/python validation/oracles/rocketserializer/geometry.py \
    corpus-out/rocketserializer.json refs --jar
cargo xtask ork
```

For your own files, give the script their directory in place of `refs`: it writes what
RocketSerializer and OpenRocket read. Comparing HPR Sim's numbers with them is not automated yet;
`cargo xtask ork` compares HPR Sim with the record of the reference library only.

[rocketserializer]: https://github.com/RocketPy-Team/RocketSerializer
[adr-059]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0059-the-rocketserializer-cross-check-three-readers.md

## The rocket's parts

How the tree of elements becomes a rocket: the stages and body first, then everything on and inside them.

### The spine: stages and body components

The trunk of a design is its **spine**. It is the stages and, inside each, the nose cones, body
tubes and transitions that stack end to end along the axis. `hpr_io::ork::rocket` turns a
document's spine into an [`hpr_design::Rocket`][api], with its shapes, lengths, radii, walls,
materials and overrides. The rest is read too, as the next sections say
([its own milestone](../decisions-and-roadmap.md#m3-1b3)). That's the tubes and rings inside the body,
the fins and lugs on it, and the recovery gear.

**An automatic radius is marked, not filled in.** Where the file says `auto`, the component carries
the dimension's name. `Rocket::layout()` then works the radius out from the neighbors, including
across a stage boundary. So a booster's first component takes its radius from the stage ahead of
it. That is [Loft lesson L59](../decisions-and-roadmap.md#l59): Loft resolved within a stage only,
and a booster came out as whatever number happened to be cached. A stated wall is also kept when
the radius it sits in is automatic. Judging the wall against a radius that is not known yet threw
it away, which is half of [Loft lesson L61](../decisions-and-roadmap.md#l61).

**The shape parameter is not the same number.** HPR Sim reads OpenRocket's ogive parameter as
equation A.3 of OpenRocket's [technical documentation][techdoc] defines it, in Niskanen's
appendix A: $\kappa = \rho_{\mathrm{tangent}}/\rho$, a tangent ogive's radius of curvature over this
one's. So $\kappa = 1$ is a tangent ogive and $\kappa = 0$ an infinite radius, which is a cone.
`hpr-design` states the same shape the other way up, as $\rho/\rho_{\mathrm{tangent}}$, so reading
one as the other turns every secant ogive into a bulged one. The power, parabolic and Haack
parameters carry over unchanged, from the appendix's equations A.7 to A.9.

For a secant ogive, with $\kappa$ between 0 and 1, the A.3 reading isn't settled. The same
appendix's equations A.4 and A.5 draw another arc for the same $\kappa$: the first $L$ of a
tangent ogive $L/\kappa$ long. On a nose at least as long as its base radius, that arc passes
through the same tip and base rim. Its radius is larger, though, so it's a slimmer nose, nearer
the cone. No probe design has run a secant ogive through OpenRocket yet
([the table below](#not-settled)).

<a id="not-settled"></a>

**Readings this page is not sure of**, every one of them for the OpenRocket oracle
([M2.2](../decisions-and-roadmap.md#m2-2)) to settle. The first two are the spine's; the rest come
from the parts. Two readings this table held are settled. A shoulder, and a tube, of zero wall
thickness weigh nothing, as in OpenRocket 24.12. That was measured in
[M2.2b1](../decisions-and-roadmap.md#m2-2b1) ([ADR-061][adr-061]).

| what the file says | how it is read | why it is in doubt |
| --- | --- | --- |
| no `shapeclipped` on a transition | clipped | it is the shape that reaches both radii; only 1 of the 23 transitions in the corpus states it |
| an ogive's `shapeparameter` between 0 and 1 | as equation A.3 defines it: the arc's radius is the tangent ogive's over the parameter | for a nose of length $L$ and base radius $R$, the same appendix's equations A.4 and A.5 draw another arc for the same $\kappa$, slimmer wherever $L \ge R$. At $L = 4R$ and $\kappa = \tfrac12$ its radius is $24.8R$, where A.3 gives $17.0R$. No probe design has run a secant ogive through OpenRocket. One probe would settle it: a filled ogive with $\kappa = \tfrac12$, $L = 0.3\,\mathrm{m}$, $R = 0.05\,\mathrm{m}$ and a density of $1{,}000\,\mathrm{kg/m^3}$. Its mass is the volume each arc sweeps about the axis, times the density: 1.00 kg as A.3 reads it and 0.93 kg as A.4 and A.5 draw it ([the shapes page](../physics/shapes.md#profiles)) |
| an angle, **which way it turns** | the same way HPR Sim's own frames turn | HPR Sim measures a roll angle right-handed about an axis pointing at the **nose**; OpenRocket's technical documentation puts its own $x$ axis along the centerline pointing **aft** and leaves the rest unstated. If it means what that implies, every angle read here is mirrored; see [below](#which-way-round) |
| a `polished` finish | 2 µm | the number is the author's, from 2013; a newer OpenRocket may have moved it ([below](#the-surface-finish)) |

**Measured on the reference library** (`cargo xtask ork`, 73 readable files): 72 designs' spines lay
out. Across 92 stages they hold 274 body components: 178 body tubes, 73 nose cones, 23 transitions. Two
of the stages, and two nose cones and two body tubes, are parallel stages, read since
[M4.5m](../decisions-and-roadmap.md#m4-5m) ([Parallel stages](#parallel-stages)). The
survey marked 328 automatic dimensions, including 7 body radii that took OpenRocket's 25 mm (0.98 in) default.
The counts are what may be published; the per-file detail stays in the gitignored `corpus-out/`.

*(When this was written, 3 designs did not lay out, and they were thought to be waiting on parts that
were not read yet. Reading those parts, in [M3.1b3](../decisions-and-roadmap.md#m3-1b3), showed
otherwise. One document holds no design at all. Two have radii with nothing to take, which
[M3.1b4](../decisions-and-roadmap.md#m3-1b4) settled:
[when an automatic radius has nothing to take](#when-an-automatic-radius-has-nothing-to-take).
All 72 designs lay out now.)*


### The parts on and inside the body

Everything that is not the spine hangs off it, and HPR Sim reads it into the same
[`hpr_design::Rocket`][api]. Four families, with the words this page uses for them:

- **Tubes inside a body component**: an *inner tube*, usually the motor mount. A *coupler* is the
  short tube that joins two airframe sections. An *engine block* is the ring that stops a motor
  sliding forward. Each can hold parts of its own.
- **Rings that center them**: a *centering ring* is a disc with a hole (its **bore**) that holds a
  motor tube on the airframe's axis. A *bulkhead* is the same disc with no hole.
- **What sits on the outside**: fin sets, tube fins, *launch lugs* (the tubes a launch rod passes
  through) and *rail buttons*.
- **What is packed in the bore**: mass objects (an altimeter, a battery), parachutes, streamers
  and shock cords. HPR Sim reads the cylinder each takes up when packed, not what it does when it
  opens.

Code: [`hpr_io::ork::attached`](../api/hpr_io/ork/attached/index.html), decided in
[ADR-053: the parts on and inside a `.ork` body][adr-053].

#### Opening a design, in full

`rocket` reads the airframe alone. To get the motors as well, call `hpr_io::ork::design` instead
([motors and their configurations](#motors-and-their-configurations)).

This is the doctest on [`hpr_io::ork::rocket`](../api/hpr_io/ork/component/fn.rocket.html), which CI runs.
The snippet leaves out the lines before it, which set `xml` to a small design. To run it, use
`cargo test -p fusionspace-hpr-io --doc ork::component::rocket`. Hand it the bytes of a `.ork`,
and what comes back is a design and the warnings reading it raised:

```rust
let read = hpr_io::ork::read(xml)?;
let design = hpr_io::ork::rocket(&read.value.document);

// Anything the reader could not take at face value travels with the result. Nothing here did.
assert!(design.warnings.is_empty(), "{:?}", design.warnings);

// The ring's outer radius says `auto`, so the design carries the dimension, not a number...
use hpr_design::AutoDimension;
let ring = &design.value.stages[0].components[1].children[0];
assert!(ring.auto.contains(&AutoDimension::OuterRadius));

// ...and the layout works it out: the bore of the tube the ring sits in, 0.05 - 0.002.
let layout = design.value.layout()?;
let (_, placed) = layout.find("ring").expect("the ring");
let hpr_design::Part::CenteringRing(ring) = &placed.part else { panic!("a ring") };
assert!((ring.outer_radius_m - 0.048).abs() < 1e-12);
assert!(placed.own.mass_kg > 0.0);
```

**`design.warnings` is where a part that was left out is named.** It is a `Vec` of
[`Warning`](../api/hpr_io/ork/struct.Warning.html). Each holds where in the file it happened and
how much was lost (`Skipped`, `Dropped` or `Unusual`). It also holds a sentence saying what was
read and how, and for a part left out, what that does to the numbers. For example: "a launch lug
sits on a nose cone, and HPR Sim attaches one only to a body tube; it was left out. Its mass and
drag aren't counted, so the mass and drag read low. The stability margin reads high for a part aft
of the center of gravity, low for one ahead" ([what a part left out does to the
numbers](#what-a-part-left-out-does-to-the-numbers)). Read them. A design that opens cleanly
raises none. The 73 readable files of the reference library raise 10 between them, and this page
explains every one ([what the 10 warnings are](#what-the-warnings-are)).

| `.ork` tag | read as | notes |
| --- | --- | --- |
| `innertube`, `tubecoupler`, `engineblock` | [`InnerTube`][p-inner] | may hold parts of its own |
| `centeringring` | [`CenteringRing`][p-ring] | bore and outer radius may both be automatic |
| `bulkhead` | [`CenteringRing`][p-ring] with no bore | |
| `trapezoidfinset`, `ellipticalfinset`, `freeformfinset` | [`FinSet`][p-fins] | with its tab, its cant (the angle the fins are turned to induce roll) and its section (the shape along the chord: square, rounded or airfoil). The tab is read as stated, even where it starts ahead of the root or ends past it, as OpenRocket weighs it ([a tab weighed as stated][adr-309]) |
| `tubefinset` | [`TubeFinSet`][p-tubefins] | an `auto` radius closes the ring around the body, as OpenRocket works it out ([Tube fins sized from the body](#tube-fins-sized-from-the-body)); both sets in the corpus are written so |
| `launchlug`, `railbutton` | [`LaunchLug`][p-lug], [`RailButton`][p-button] | a row of them is one part with a count and a spacing; a rail button's `<screwheight>` is its screw head, weighed since [M4.5i](../decisions-and-roadmap.md#m4-5i) ([mass](../physics/mass.md#fins-rail-buttons-and-roll-inertia)) |
| `masscomponent` | [`MassComponent`][p-mass] | |
| `parachute`, `streamer`, `shockcord` | [`Parachute`][p-chute], [`Streamer`][p-streamer], [`ShockCord`][p-cord] | the packed shape, not the deployment |
| `podset` | [`PodSet`][p-podset] | the pod's nose cones, body tubes and transitions, and everything on them ([Pods](#pods)) |
| `parallelstage` | a [`Stage`][p-stage] with its [`ParallelStage`][p-parallel] layout | inside a body tube on a rocket of one stage on the axis: a stage of its own, laid out as a pod set on that tube ([Parallel stages](#parallel-stages)); anywhere else, kept whole ([what HPR Sim keeps](#what-the-simulator-keeps-for-writing-the-file-back)) |

**Angles in a `.ork` are degrees.** Nothing in the file says so, and every length beside them is in
meters, which invites reading an angle as radians. Read that way, `<angleoffset>180</angleoffset>`
would be more than twenty-eight turns instead of half of one.

**Observed:** of the **977** angles the corpus writes, **184** are not zero. **174 of those are
larger than $2\pi$**, more than a whole turn, which no component is written at. The values themselves
are 180, 90, 45, 30 and 120, carrying the float dust (`119.99999999999999`) of a conversion that
went through radians and came back. `cargo xtask ork` prints all three counts, and
`hpr_io::ork::tests::angles_are_degrees_not_radians` holds the reading.

A fin's **cant** is the same degrees. The corpus's two non-zero cants are 1.0 and −3.98. As
radians they would be 57° and 228°, a fin turned past half a turn from the airflow.

**Where a part sits** is one tag: `<axialoffset method="bottom">` on the newer name,
`<position type="bottom">` on the older. Both take the same five words (`top`, `middle`, `bottom`,
`after` and `absolute`). They are [`hpr_design::Position`][p-position] unchanged, but for a rail
button. OpenRocket gives a button no length. It puts a button's center at the position, with a
row's first button there and the rest aft. So HPR Sim moves the offset to where the button's
forward edge must be. The rule was measured on probes from the top, the middle and the bottom
([issue #151](https://github.com/nrdptel/fusionspace-eridanus/issues/151)).
**Observed:** one tube coupler in the corpus has neither
tag; it is read flush with its parent's forward end, with a warning.

**How far off the axis** a part sits is `radialposition` on some tags and `radiusoffset` on others.
[ADR-052][adr-052] read neither, for want of a source saying what the older name measures from.

That question need not be answered, because **the two never meet**. `radialposition` (536 elements)
is written on the parts *inside* a body. `radiusoffset` (106) is written on the parts *on* it and
on the pods. No element carries both. They are two tags on different components, not two names
for one. So
each is read where it is the only name its part has, and neither is ever read as the other.

<a id="which-way-round"></a>

**Which way round** a part sits is the angle, and there the two names do meet. `angleoffset` is the
newer one; the older is `rotation` on a fin set (95 elements carry both) and `radialdirection` on
everything else (26). On all 121, the two **agree on the number**, so which one is read cannot
change an angle. They differ on the *frame* (`relative` to the parent against `fixed` in the
rocket). Even so, the angle is the same for every parent HPR Sim builds. All of them sit on the
rocket's own axis. A pod set hangs from a body tube, which is on the axis too. OpenRocket 24.12
puts its pods in the same places whichever of its three frame words the file writes (`relative`,
`fixed`, or `mirror_xy`, mirrored) ([Pods](#pods)). Whether a part *inside* a pod measures its angle
from the pod or from the rocket has not been tested against OpenRocket.

**Which *direction* the angle turns is assumed, and is not settled.** HPR Sim measures a roll angle
from $x_B$ toward $y_B$, right-handed about $+z_B$, which points at the nose
([frames](../physics/frames.md)) ([evidence row G16](../evidence.md#g16)). OpenRocket's [technical
documentation][techdoc] (§3.1.4) puts its own $x$ axis along the centerline pointing **aft**, and
says nothing about the other two. A right-handed angle about an aft-pointing axis is a left-handed
one about HPR Sim's $+z_B$. If that is what OpenRocket means, every angle read here is
**mirrored**. A mass object at 90° sits on the other side of the airframe, and a canted fin set
rolls the other way. Nothing in the reference library can settle it, because a mirrored design is
still a perfectly valid design. One deliberately asymmetric design put through the [OpenRocket
oracle](../decisions-and-roadmap.md#m2-2) will. Until then HPR Sim takes the number unchanged, and
this is on the list of [readings that are not settled](#not-settled).

**An override that covers the parts inside a component** is read from the mass flag. A `.ork` says
"this figure covers the components inside this one". It says it once for the mass, once for the
center of gravity and once for the drag. `hpr-design` says it once for the mass and the center of
gravity together, and once for the drag. So the first two cannot always agree. Mass is the quantity
the flag is written for: 95 of the 104 written in the corpus are the mass flag. So where a component
overrides both, the mass flag decides, and a center-of-gravity flag that disagrees with it raises a
warning. A component that overrides only its center of gravity takes that flag. Nothing in the corpus disagrees. This matters from this milestone on and not
before: until a component had parts inside it, "covers the parts inside" covered nothing.

**What a part takes from its parent** is resolved by [`Rocket::layout()`][p-layout], never here. A coupler's or
a ring's automatic outer radius is its parent's bore. Inside a nose cone or a transition, that is
the bore at the part's narrower end ([below](#inside-a-nose-cone-or-a-transition)). A ring's
automatic bore is the widest motor tube beside it that overlaps it along the axis. A packed part
fills the room left in the bore.
Automatic **outer** radii resolve in a pass before any ring's automatic **bore**. So a ring's
answer cannot depend on whether the tube inside it was written first. In Loft, which resolved as it
walked, a bulkhead inside a coupler stayed `NaN` (not a number: no numeric value was available).
That is [Loft lesson L60](../decisions-and-roadmap.md#l60).

#### A fin tab's place

A fin's tab is the strip of the fin below its root that sits in a slot in the body tube. A `.ork`
places it with `<tabposition>`: a number, and a word, `relativeto`, saying what the number is
measured from. `hpr-design` holds one figure, how far the tab's leading edge sits aft of the
root's leading edge. Each word is read as OpenRocket 24.12 places the tab. The number is how far
aft of the root's point in the third column the tab's point in the second sits:

| word | the tab's | aft of the root's |
|---|---|---|
| `front`, `top` or `absolute` | leading edge | leading edge |
| `center` or `middle` | center | center |
| `end` or `bottom` | trailing edge | trailing edge |
| `after` | leading edge | trailing edge |

For a tab, `absolute` measures from the root's leading edge, as `front` does, not from the rocket's
tip.

**A place written twice.** OpenRocket 24.12 saves the place twice, with the same number: the
older word (`front`, `center` or `end`) first, then the newer (`top`, `middle`, `bottom`,
`absolute` or `after`). It applies the last, and so does HPR Sim. Mostly the two words agree, but
for a tab placed by `absolute` or `after` OpenRocket saves `center` first. On a 100 mm (3.9 in)
root, `center`, then `absolute`, place a 50 mm (2.0 in) tab 25 mm (0.98 in) apart. Read by its
first copy, as HPR Sim read it before
[issue #1067](https://github.com/nrdptel/fusionspace-eridanus/issues/1067) was fixed, the tab sat
that far aft of where OpenRocket puts it. A last copy whose number can't be read is dropped with a
warning, and the first is read, so the design isn't flown.

**Checked against OpenRocket.** Nine [probe designs](../glossary.md#probe-design) place the same
tab on the same root, 20 mm (0.79 in) from `center`, `end` and `absolute` alone, and from
`center` and `absolute`, and `front` and `center`, each pair written in both orders. The one by
`after` says −70 mm (−2.8 in), to keep the tab on the root. The ninth writes `front` at 10 mm
(0.39 in), then `top` at 20 mm (0.79 in), and OpenRocket applies the second copy's number.
OpenRocket 24.12 records the method
it applies, where the tab's leading edge sits, and the two copies it saves.
`a_fin_tab_is_where_openrocket_puts_it` in `hpr_validate::openrocket` holds HPR Sim's tab to that
edge, and the probe's mass and center of mass to OpenRocket's, all to 1e-12. Writing a file back,
the number is measured from the end the last copy names, so it reads back where the design puts
it (`a_tab_placed_twice_reads_back_where_the_design_puts_it`).

#### Inside a nose cone or a transition

A coupler, an engine block or a ring can sit inside a hollow nose cone or transition, with its outer
radius written `auto`. A nose's bore narrows toward the tip, so "the parent's bore" needs a place
along the nose. Since [M2.2e7](../decisions-and-roadmap.md#m2-2e7) HPR Sim takes it where OpenRocket
24.12 does ([ADR-096][adr-096], the decision on fillets and a nose's bore):

- The radius is the parent's outer radius at the part's narrower end, less the parent's wall. The
  nose's shoulder is left out, even when the part reaches into it.
- If the wall is thicker than that radius, the radius is zero.
- A filled (solid) nose cone has no bore. The part is left out with a `Skipped` warning.
- A packed part (a parachute, a mass component) inside a nose cone still takes no automatic radius.
  It is left out with a `Skipped` warning too.
- A coupler at the very tip, where the wall meets the axis, has no radius at all. OpenRocket weighs
  it as nothing; HPR Sim refuses to lay out the design.
- A tube whose own wall is thicker than the automatic radius it gets is a solid rod. This holds in
  a body tube too, and is here because two of the probes below measure it, one in each.

For example, take a conical nose cone 200 mm (7.9 in) long and 50 mm (2.0 in) in radius at its
base. Its wall is 2 mm (0.079 in). A coupler 30 mm (1.2 in) long has its aft end at the nose's
base. The coupler's narrower end is its forward end,
30 mm (1.2 in) ahead of the base, where the cone's radius is $50 \times 170/200 = 42.5\,\mathrm{mm}$. So its outer radius
is $42.5 - 2 = 40.5\,\mathrm{mm}$.

**An inner tube written `auto` keeps 9.5 mm (0.37 in).** OpenRocket 24.12 does not work out an automatic
radius for an `innertube`, the tag a motor mount is usually written with. It keeps the 9.5 mm (0.37 in) it
starts with, in a nose cone or a body tube alike. HPR Sim reads it the same way, with no warning, so
a design holding one flies as OpenRocket flies it. A `tubecoupler`
or an `engineblock` written `auto` fills its parent as above.

**Measured.** Fourteen probe designs in `validation/oracles/openrocket/conventions.py` ask
OpenRocket these questions. Ten hold a coupler of automatic radius. Two hold it at a nose's
bottom, in a plain and in an ogive nose. Two hold it past a nose's base, with and without a
shoulder. One holds a long coupler from a nose's middle, and one holds it at the tip. Two hold one
whose wall is thicker than its bore, in a nose and in a tube. One holds a mass inside it, and
one is in a transition. Of the other four, one holds an engine block, and one a centering ring and
a bulkhead. Two hold an inner tube written `auto`, in a nose and in a tube. HPR Sim flies 13 of the
14. Every part inside a nose cone, transition or tube but one weighs OpenRocket's mass at
OpenRocket's station. The test holds the mass to 1e-14 and the station to 1e-15. Three things are
pinned apart:

- One mass component, packed with an automatic radius inside the coupler, sits 20.75 mm (0.82 in) from
  OpenRocket's. OpenRocket shortens its packed length to keep its volume, and HPR Sim keeps the
  written length
  ([#186: OpenRocket repacks a part that does not fit](https://github.com/nrdptel/fusionspace-eridanus/issues/186)).
- The nose cones' and the transition's own walls keep the gaps they already had. These are up to 4e-5 of
  the mass and 3e-6 m in the center. The ogive's gap, under 4e-5, has no traced cause; the test
  holds all three to 5e-5 of mass. The transition's gap, under 3e-6, is the sliver OpenRocket's square-cut end adds
  ([Nose cones, transitions and solids of revolution](../physics/shapes.md#solids-of-revolution)).
- The coupler at the tip is the 14th probe. HPR Sim refuses it, and OpenRocket weighs it as nothing.

The test `an_automatic_radius_inside_a_nose_reads_as_openrocket_does` in `hpr-validate` holds
HPR Sim to these answers. Before, HPR Sim had no bore to give such a part, so it left the part out
with a warning. A design holding one did not fly.

#### Tube fins sized from the body

A *tube fin set* is a ring of short open tubes glued along the airframe in place of flat fins. In
OpenRocket, a tube fin set's radius can be written `auto`. OpenRocket then sizes the tubes from
the body tube they sit on. Since [M2.2e8](../decisions-and-roadmap.md#m2-2e8) HPR Sim works that
radius out as OpenRocket 24.12 does ([the decision on a tube fin set's automatic
radius][adr-098]). Before, HPR Sim left such a set out with a `Skipped` warning
([#133][issue-133]). HPR Sim reads and weighs tube fins now, and since
[M2.2e9](../decisions-and-roadmap.md#m2-2e9) a design that holds them flies
([below](#what-tube-fins-still-lack)).

**The rule.** With three tubes or more, each tube touches the body and its two neighbors, so the
ring closes:

- The tubes' axes sit on a circle of radius $R + r$ around the airframe's axis. Here $R$ is the
  body tube's outer radius and $r$ the tubes' radius.
- Neighboring axes are $2\pi/N$ apart around that circle, for $N$ tubes, so the straight line
  between them (the chord) is $2(R + r)\sin(\pi/N)$ long.
- Two tubes of radius $r$ touch when their axes are $2r$ apart. Setting the chord to $2r$ gives

  $$
  r = \frac{R \sin(\pi/N)}{1 - \sin(\pi/N)}.
  $$

One or two tubes can't close a ring. For those, OpenRocket gives the tubes the body's radius, and
so does HPR Sim. The rule is
[`TubeFinSet::closing_radius_m`](../api/hpr_design/fins/struct.TubeFinSet.html#method.closing_radius_m).
HPR Sim applies it when it lays the design out, the step that works out every automatic dimension
([Automatic dimensions](../physics/design.md#automatic-dimensions)).

For example, take four tubes on a body of 50 mm (2.0 in) radius. $\sin(\pi/4)$ is 0.7071, so
$r = 50 \times 0.7071/0.2929 = 120.7\,\mathrm{mm}$. The axes then sit 170.7 mm (6.7 in) from the airframe's axis, and
neighbors are $2 \times 170.7 \times 0.7071 = 241.4\,\mathrm{mm}$ apart, which is $2r$: they touch. Fewer tubes
must be wider to close the ring. Three to five tubes come out wider than the body, six exactly as
wide, and more than six narrower:

| tubes on a 50 mm (2.0 in) body | radius |
| --- | --- |
| 1 or 2 | 50 mm (2.0 in), the body's |
| 3 | 323.2 mm (13 in) |
| 4 | 120.7 mm (4.8 in) |
| 5 | 71.3 mm (2.8 in) |
| 6 | 50.0 mm (2.0 in), as wide as the body |
| 8 | 31.0 mm (1.2 in) |

Three more things are read as OpenRocket reads them:

- **A wall thicker than the radius** is cut to the radius, so the tubes are solid rods. OpenRocket
  weighs them that way, as it does an inner tube's ([above](#inside-a-nose-cone-or-a-transition)).
- **More than 8 tubes are read as 8,** with a `Dropped` warning, whether the radius is `auto` or
  stated. OpenRocket 24.12 reads 9, 12, 20 and 100 tubes as 8. HPR Sim caps the count before it
  checks its own limit of 64 parts in a row. So 100 tubes read as 8 rather than being refused.
  That cap is OpenRocket's reading of the file, not a limit of the physics: HPR Sim's own design
  files take any count.
- **A radial offset** (tubes standing off the body) changes none of OpenRocket's numbers. HPR Sim
  reads such a set sitting on the body, with a `Dropped` warning, as it did before.

**Measured.** Nineteen [probe designs](../glossary.md#probe-design), small designs made only to ask
OpenRocket one question each, are in `validation/oracles/openrocket/conventions.py`. Each carries
one tube fin set:

- on a 50 mm (2.0 in) tube:
  - `auto` sets of 1, 2, 3, 4, 5, 6, 8, 9, 12, 20 and 100 tubes;
  - six tubes of a stated 20 mm (0.79 in) radius, with and without a 10 mm (0.39 in) radial offset;
  - twelve tubes of a stated radius;
  - six `auto` tubes with a wall thicker than their radius;
  - four `auto` tubes on a tube whose own radius is `auto`, taken from the nose cone ahead of it;
- on a 20 mm (0.79 in) tube: 1, 2 and 5 `auto` tubes. One and two take the body's 20 mm (0.79 in);
  five take the closed form's 28.5 mm (1.1 in).

OpenRocket's answers are in `validation/fixtures/ork/openrocket-conventions.json`. The test
`a_tube_fin_sets_automatic_radius_reads_as_openrocket_does` in `hpr-validate` holds HPR Sim to them:

| quantity | HPR Sim against OpenRocket, on all 19 |
| --- | --- |
| the tubes' radius and wall | within 1e-15, relative, in the test (equal when the oracle script compares them in Python) |
| the number of tubes | the same |
| each part's mass | within 1e-14, relative; the one nose cone, on the probe whose tube takes its radius from it, within 5e-5, the gap nose walls already had ([above](#inside-a-nose-cone-or-a-transition)) |
| each part's center of mass, along the airframe | within 1e-15 m; that nose cone within 5e-6 m |

OpenRocket's *Tube fin rocket* example is the only design in the reference library with tube
fins, in two copies. It now reads with its tube fins. Its mass is within 6e-6 of OpenRocket's, and
its center of mass is within 3e-6 of its length
([Mass properties](../physics/mass.md#tube-fins)).

**What differs: the roll and pitch inertia.** HPR Sim keeps its own figure for both, each a
departure: a difference kept on purpose, measured and pinned by the same test.

- **Roll** (spin about the airframe's axis). For two tubes or more, OpenRocket's roll inertia for
  the set is larger than any mass inside the ring could have. For a single tube the two agree.
- **Pitch** (turning end over end). OpenRocket's figure has no term for how far the tubes sit from
  the airframe's axis. Per kilogram, it is the number of tubes times one tube's own figure about
  its own middle. On the probes it is 1.3 to 2.6 times HPR Sim's. Some mass inside the ring could
  have that much, but not tubes where both programs put them.

[Mass properties](../physics/mass.md#tube-fins) has the numbers. On the *Tube fin rocket*, HPR Sim's
roll inertia is 98.7% below OpenRocket's. Its pitch inertia is 1.98% below, almost all of it
OpenRocket's pitch rule.

<a id="what-tube-fins-still-lack"></a>**How they fly.** Since
[M2.2e9](../decisions-and-roadmap.md#m2-2e9), HPR Sim has tube fin aerodynamics, and a design with
tube fins flies. Its aerodynamics takes each tube as a ring wing. It uses a cited slope, a center
from Fletcher's measurements and HPR Sim's own derivation, and drag from the fin rules
([Tube fins](../physics/aero.md#tube-fins)). The *Tube fin rocket*'s apogee is 3.78% above
OpenRocket's. Flown on OpenRocket's own drag, HPR Sim's apogee came within 0.03%, so the net gap is the
drag's ([tube fins flown as ring wings][adr-099]). OpenRocket's tube-fin drag was refined
against measured flights, so HPR Sim's probably reads low
([#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228)).

#### The surface finish

A surface finish is a **roughness height** $R_s$: the size of the bumps a painted or bare surface
leaves. It sets skin friction ([drag](../physics/aero.md)). OpenRocket writes one of five words
for it. What each is worth in micrometers is **not in the file format documentation**. These are
the only numbers on this page that come from neither the documentation nor the corpus:

| `<finish>` | OpenRocket calls it | roughness | where that number comes from | components in the corpus |
| --- | --- | --- | --- | --: |
| `rough` | Rough | 500 µm | [the author][forum] | 8 |
| `unfinished` | Unfinished | 150 µm | [the author][forum] | 2 |
| `normal` | Regular paint | 60 µm | [technical documentation][techdoc] §6 **and** the [user guide's dialog][dialog] | 348 |
| `smooth` | Smooth paint | 20 µm | [the author][forum] | 88 |
| `polished` | Polished | 2 µm | [the author][forum]; **see the caveat below** | 14 |

Only the default is officially documented, and it twice over. Section 6 of the [technical
documentation][techdoc] describes its test design. It says "the 'regular paint' finish was
selected, which corresponds to an average surface roughness of 60 µm". The [user guide's body-tube
dialog][dialog] reads "Component finish: Regular paint (2.36 mil)", which is 59.9 µm. The
[user guide][finishes] gives **no** numbers. It names all five and their order: "Rough, Unfinished,
Regular paint, Smooth paint, and Polished, each with a decreasing (CD) from rough to polished".
The other four come from OpenRocket's author, in post #6 (22 August 2013) of [The Rocketry Forum
thread "Open Rocket Finishes"][forum]. The post reads: "Rough (500 µm) / Unfinished (150 µm) /
Regular paint (60 µm) / Smooth paint (20 µm) / Polished (2 µm)".

Each becomes a [`Finish::Custom`][finish-api] height (a roughness given as a number), not one of
HPR Sim's named finishes. Those names ("raw wood", "dip-galvanized metal") mean other surfaces that
happen to share a height.

**`polished` is the one to doubt.** Its 2 µm rests on a 2013 forum post and on nothing else. The
number also sits oddly. In Hoerner's table of surface roughness (*Fluid-Dynamic Drag*, 1965,
p. 5-3), 2 µm is *aircraft-type sheet-metal surfaces*. [Barrowman's 1967 thesis][barrowman-1967],
which the OpenRocket technical documentation cites for its center-of-pressure method, copies all
15 of Hoerner's rows in its Table 4-1, that one included. The [OpenRocket technical
documentation][techdoc] (version 13.05, p. 44) reprints the table as its Table 3.2 but keeps only
10 rows, and the 2 µm row is not one of them. All three put "finished and polished" surfaces at
**0.5 µm**. So OpenRocket's "Polished" is not the row its name points at, and a later version
could reasonably have moved it.

Rocketry-forum posts from 2023 onward list nine OpenRocket finishes rather than five, and neither
the release notes of OpenRocket 23.09 nor those of OpenRocket 24.12 mention a change. This page links none of those posts, so
take the count as unconfirmed here. That OpenRocket's list has grown is firmer: newer files, none
of them in this page's corpus, carry finish words beyond the five, `finishpolished` and
`roughunfinished` among them. HPR Sim does not read those yet ([issue #360][issue-360]).

What it would cost: skin friction in the fully-rough branch goes as $R_s^{0.2}$
([drag](../physics/aero.md)). So 0.5 µm instead of 2 µm is a **1.32×** change in the
skin-friction coefficient of whatever part says `polished`. In the corpus that is **14
components**. No file in the
corpus writes any word but the five, so nothing here can settle it; the
[OpenRocket oracle](../decisions-and-roadmap.md#m2-2) can. A word HPR Sim has no sourced roughness
for is read as OpenRocket reads it, regular paint on an outside part, and a warning says so.

**A part with no `<finish>`** is read as OpenRocket reads it. On the outside (a nose cone, body
tube, transition, fin set, tube fin set, launch lug or rail button) it is regular paint, 60 µm.
Inside the body (an inner tube, coupler, ring, bulkhead, mass, parachute or shock cord) it has no
finish, as in OpenRocket. With every finish taken out of its 17 example designs, or `gilt` put in
each, OpenRocket 24.12 reads all 134 outside parts so
([`finish.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/finish.py),
[#216](https://github.com/nrdptel/fusionspace-eridanus/issues/216)). Before, HPR Sim gave such a
part 20 µm and flew the pod probes 6.0% to 7.3% high. The 60 µm is OpenRocket's choice, not a
measured finish: painted and sanded surfaces measure smoother
([hobby finishes](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hobby-finish-roughness.md)).
HPR Sim reads it so that the two programs agree. When HPR Sim writes a file, an outside part at
its 20 µm default is written `smooth`; a finish none of the five words fits is left out with a
warning, and OpenRocket reads that part as 60 µm.

#### Clusters

An inner tube can be a [cluster](../glossary.md#cluster): several like tubes side by side, each
holding a motor. The file names a pattern in `clusterconfiguration`, spreads it with
`clusterscale` (1 unless written) and turns it with `clusterrotation` (degrees, as every `.ork`
angle). HPR Sim reads every tube into the inner tube's list of places,
[`cluster_m`](../api/hpr_design/parts/struct.InnerTube.html#structfield.cluster_m), and the
motor in it becomes one motor per tube ([Clusters](../physics/design.md#clusters)).

No published document gives the patterns, so OpenRocket 24.12 was asked, run as an outside program
through its public interface (`validation/oracles/openrocket/clusters.py`, [ADR-075][adr-075]).
Each pattern is a figure of points $\mathbf{p}_k$, one per tube, in units of $2Rs$ (defined below):

| pattern | tube count | figure |
|---|--:|---|
| `single` | 1 | one tube |
| `double`, `3-row`, `4-row` | 2 to 4 | a row, one apart |
| `3-ring`, `4-ring`, `5-ring` | 3 to 5 | a triangle, a square, a pentagon, each of side one |
| `6-ring` | 6 | a hexagon of side one |
| `3-star`, `4-star`, `5-star`, `6-star` | 4 to 7 | a center tube and a ring of radius one |
| `9-grid` | 9 | a 3 × 3 grid, 1.4 apart |
| `9-star` | 9 | a center tube and eight on a ring of radius 1.4 |

The unit is $2Rs$, for the tube's outer radius $R$ and the scale $s$. At scale 1 neighboring
tubes touch, except in `9-grid` and `9-star`. The rows and columns of `9-grid` are 1.4 diameters
apart. The ring of `9-star` is 1.4 diameters from its center tube. The pattern is
turned by the tube's roll angle $\theta$ less the rotation $\rho$ ($\mathrm{Rot}$ turns a point by that angle):

$$
[x, y]_k = 2Rs \cdot \mathrm{Rot}(\theta - \rho) \cdot \mathbf{p}_k
$$

measured from the tube's own radial offset. For example, a `3-ring` of 40 mm (1.6 in) tubes at scale 1 puts
the three axes 23.09 mm (0.91 in) from the center ($40\,\mathrm{mm}/\sqrt{3}$). OpenRocket's $(y, z)$ are read as HPR Sim's
$(x, y)$, the same assumption as for every roll angle ([above](#which-way-round)).
HPR Sim was checked on 25 probes: every pattern, a scale, a rotation, a radial offset, and all
three at once. It puts every tube within 1e-15 m of where OpenRocket does (the test
`every_tube_of_a_cluster_is_where_openrocket_puts_it` in `hpr-validate`). A pattern name OpenRocket
doesn't know (`4-square`), it reads as one tube; so does HPR Sim, with a warning.

A cluster's mass and center of mass agree with OpenRocket's. Its inertia does not: OpenRocket weighs
the tubes as if stacked on the cluster's axis, and HPR Sim weighs each where it sits
([Mass properties](../physics/mass.md#clusters-and-fillets)). Two more readings differ from what
a builder would expect:

- A centering ring with an automatic bore beside a cluster takes one tube's radius as its bore, as
  OpenRocket gives it. The tubes then run through the ring, and that mass counts twice. Take a
  3-ring of 40 mm (1.6 in) tubes in a ring 98 mm (3.9 in) across. The ring weighs about two thirds
  more than one with three holes would. The design checks warn of it (`ring_overlaps_inner_tube`).
- A part inside an inner tube set off the body's axis is read at its own offset from the body's
  axis. No parent's offset is added. OpenRocket places it from the tube's axis. An engine block
  in a tube 10 mm (0.39 in) off the axis sits on that tube's axis in OpenRocket. In HPR Sim it
  sits on the body's axis. The simulator warns of it (`Unusual`), and no file in the survey has one
  ([#181](https://github.com/nrdptel/fusionspace-eridanus/issues/181)). A cluster on the axis, the
  common case, is not affected. Neither is a motor in a mount that sits in the body tube, whose
  nozzle takes its mount's offset.

A configuration with a motor in a cluster flies with one motor in every tube. OpenRocket's
*Clustered motors* example has four motors in a 4-ring. On it, all five configurations are within
1% of OpenRocket's apogee and largest speed, with the parachute-opening cause removed
([HPR Sim's flights against OpenRocket's](#the-simulators-flights-against-openrockets)). The
[milestone for this check](../decisions-and-roadmap.md#m1-9c) set a 5% bar before measuring.

#### Pods

A [pod set](../physics/design.md#pods) hangs pods beside a body tube. Each pod is the stack of nose
cones, body tubes and transitions written inside the `podset`, with everything on and in them.
`instancecount` of them are spaced evenly around the axis. HPR Sim reads it into a
[`PodSet`][p-podset] ([M1.13b](../decisions-and-roadmap.md#m1-13b)). The first pod's roll angle is
`angleoffset`, read as every angle is ([which way round](#which-way-round)). Pods fly from
[M1.13c1](../decisions-and-roadmap.md#m1-13c1), each pod's parts with their own normal force and
drag ([aerodynamics: Pods](../physics/aero.md#pods)).

Five probe designs with pods peak 0.49% to 1.32% below OpenRocket's apogee, and the same airframe
without pods 0.70% below ([a pod design against OpenRocket](../decisions-and-roadmap.md#m1-13c2)). The pods
hold bodies, fins, a tail cone, winglets and motors. The probes are
listed apart from the designs, at the end of
[the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#pod-probes).

The one private design with pods, `C02`, has only a launch lug on each. So its flights, within
3% of OpenRocket's apogee
([HPR Sim's flights of the private designs](#the-simulators-flights-of-the-private-designs)), check
the pods' placement and weight, not their aerodynamics. Of OpenRocket's own two pod examples,
*Pods-\-airframes and winglets* flies since [M4.5g4](#fins-on-a-nose-cone-or-a-transition), the
milestone that reads its cockpit fin on the nose cone. *Pods-\-powered with recovery deployment*
flies since [M4.5i](../decisions-and-roadmap.md#m4-5i). That milestone weighs its rail buttons'
screw heads and flies motors in more than one pod set ([the decision behind it][adr-168]). Its
flights are [below](#the-simulators-flights-against-openrockets).

**How far from the axis** depends on the `method` written on `radiusoffset`, and no document says
how. OpenRocket 24.12 was asked, as an outside oracle, on probe designs
(`validation/oracles/openrocket/pods.py`, eighteen of them). It puts each pod's axis at this
distance from the body's (OpenRocket's own names for the methods in brackets):

| `radiusoffset` method | distance | tube 50 mm (2.0 in) in radius, pods 10 mm (0.39 in) in radius, number 20 mm (0.79 in) |
| --- | --- | --- |
| `relative` ("surface of the parent component") | tube radius + pod radius + the number | 80 mm (3.1 in) |
| `surface` ("… without offset") | tube radius + pod radius; the number is ignored | 60 mm (2.4 in) |
| `free` ("center of the parent component") | the number, from the axis | 20 mm (0.79 in), inside the tube |

The **pod radius** is the widest of the pod's own parts. One probe has a stated 10 mm (0.39 in)
nose. Its three tubes are 10 mm (0.39 in), 15 mm (0.59 in) and 10 mm (0.39 in). OpenRocket
puts the pod at the 15 mm (0.59 in) radius. That is not the first part's, the first tube's or the
last part's. HPR Sim's test
(`every_pod_is_where_openrocket_puts_it`, in `hpr-validate`) holds every part in every pod to
OpenRocket's place, to $10^{-15}\,\mathrm{m}$. An automatic radius inside a pod can only take a radius stated in
the pod, so HPR Sim takes the widest stated one.

HPR Sim fixes each pod's distance when it reads the file, so it cannot work out an automatic tube
radius later. When the tube's radius is automatic, HPR Sim uses the number OpenRocket cached for it
and warns that it did. With nothing cached, the pod set is left out. A method HPR Sim does not know
is read as `relative`, and a missing `radiusoffset` as touching the tube, each with a warning.

**A pod of no length.** OpenRocket's own example *Pods-\-airframes and winglets* hangs its
winglets from a pod. The pod's only part is a tube of no length, no wall and, usually, no radius.
OpenRocket names that tube "(phantom body)". HPR Sim reads such a pod as written:

- The tube weighs nothing.
- The pod's radius is the tube's, usually 0. The distance table above applies with it: for
  `relative`, the pod's axis is the body tube's radius plus the number out.
- Fins and a launch lug on the tube sit on its surface, as on any tube. With a radius of 0 that is
  the pod's own axis. The fins' roots meet there, and a lug's axis is the lug's own radius out
  from it, at the lug's angle. A lug 3 mm (0.12 in) in radius sits on a pod 62 mm (2.4 in) from
  the axis, turned to 180°. Its axis is 59 mm (2.3 in) from the body's.
- Everything turns with its pod, as in any pod.
- A tube of no length has no room inside and no wall. A pod set whose tube of no length holds a
  part inside it is left out, with a warning. A fin tab deeper than the tube's radius is dropped,
  also with a warning, and the fins are read without it.

OpenRocket 24.12 agrees on six probes:

- two fins at 90° on a tube of no radius;
- three fins on each of two pods, on a tube of no radius;
- two fins on a tube 10 mm (0.39 in) in radius;
- two pods at 30° on a tube 10 mm (0.39 in) in radius, three fins each at 20°, showing each fin
  turned with its pod;
- a lug turned to 180°, and two at 0°.

Each fin's root and each lug's axis is where OpenRocket puts it, to $10^{-15}\,\mathrm{m}$ (the test
`every_pod_is_where_openrocket_puts_it`, in `hpr-validate`).

**A pod set that holds nothing** is read too, and weighs nothing, in OpenRocket as in HPR Sim. A
mass override on one is dropped, with a warning. OpenRocket 24.12 puts that mass at the rocket's
tip, on its axis, where no design means it to be.

**What it weighs.** The test `pods_weigh_as_openrocket_s`, in `hpr-validate`, compares HPR Sim with
OpenRocket on every probe:

| quantity | how close to OpenRocket |
| --- | --- |
| each tube, fin set and lug in a pod: mass and center | 2 parts in $10^{15}$ |
| a pod's nose cone: mass, center | 9 parts in $10^8$, 5 parts in $10^9$ |
| the whole rocket: mass | 2 parts in $10^7$ |
| the whole rocket: center of mass | 1.10 parts in $10^7$ with pods that have a length, 1.13 parts in $10^7$ with pods of no length |
| roll inertia, with OpenRocket's fin shortcut in place of HPR Sim's | 2 parts in $10^9$ |
| pitch inertia about $x_B$, with no fins in the pods | 7 parts in $10^7$ |

OpenRocket weighs a nose cone a little differently from HPR Sim. The probes' own nose, on the
airframe, is 5.1 parts in $10^7$ apart in mass. That alone puts the bare airframe 1.17 parts in
$10^7$ from OpenRocket's. No probe with pods is further from OpenRocket than that.

HPR Sim works out a fin's roll inertia exactly, and OpenRocket takes a shortcut. The two differ by
up to 5% on a fin set ([mass: fins](../physics/mass.md#fins-rail-buttons-and-roll-inertia)).
The 2 parts in $10^9$ holds only once OpenRocket's shortcut is swapped in for HPR Sim's
([why fin roll inertia differs][adr-062]). OpenRocket's rule for a fin's pitch inertia is
not known. So where the pods hold fins the pitch gap is only pinned: 2.6 parts in $10^7$ to 3.4
parts in $10^5$.

OpenRocket gives one pitch inertia for both pitch axes. With one or two pods the rocket is not the
same both ways. So HPR Sim's inertia about $y_B$ differs from that one number, by 0.3% to 1.1% on
the probes of pods that have a length ([M1.13b1](../decisions-and-roadmap.md#m1-13b1)). HPR Sim's is
the true inertia about that axis. With three pods the two agree.

**A flipped nose cone**, anywhere in a design, is a tail cone. HPR Sim reads it as one: a
transition from the nose's base radius to a point. Its base is forward, so an automatic radius
takes the part ahead of it. With one end a point, a clipped and an unclipped transition are the
same whole nose shape ([shapes](../physics/shapes.md)). The only one in the corpus closes a pod.

**Left out, with a reason.** A pod set is left out with a `Skipped` warning when HPR Sim cannot lay
it out, in any of these cases:

- a pod holds a nose cone or transition of no length, or a part of negative length;
- a pod's tube of no length holds a part inside it;
- its pods' radii are all automatic;
- the tube's radius is automatic with nothing cached;
- the distance comes out negative;
- it hangs from anything but a body tube;
- it sits inside a pod.

The corpus has none of these. A part directly inside a pod set that is not a nose cone, body tube
or transition is left out on its own. An override on a pod set is its pods' total, since a pod set
weighs nothing of its own.

`cargo xtask ork` counts them. On the corpus, September 27, 2026:

| pod sets | count |
| --- | --- |
| written | 9 |
| read into `PodSet` | 9, holding 12 pods |
| left out | 0 |

`cargo xtask ork` on September 27, 2026 also weighs each design against OpenRocket 24.12:

- *Pods-\-powered with recovery deployment* (a public example): its mass is now within 1% of
  OpenRocket's. It was 12.5% light with its pods left out
  ([M1.13b1](../decisions-and-roadmap.md#m1-13b1)).
- *Pods-\-airframes and winglets*: with its winglet pod left out, its roll inertia was 1.78% below
  OpenRocket's, even with OpenRocket's fin shortcut. With the pod read, it is no longer among the
  designs `cargo xtask ork` lists outside 1% with that shortcut. Its freeform cockpit, on the nose
  cone, is read since [M4.5g4](../decisions-and-roadmap.md#m4-5g4)
  ([Fins on a nose cone or a transition](#fins-on-a-nose-cone-or-a-transition)).

#### Parallel stages

**A `<parallelstage>` inside a body tube, on a rocket of one stage on the axis, is read as a stage
of its own.** It is laid out as a pod set on that tube. OpenRocket uses a parallel stage for
boosters strapped beside the core. HPR Sim reads it since [M4.5m](../decisions-and-roadmap.md#m4-5m)
([a parallel stage is a pod set that separates][adr-171]). Its copies sit as a pod set's pods do
([Pods](#pods)). They number `instancecount`, sit `radiusoffset` from the axis, and the first is at
`angleoffset`, at its axial position along the tube. Its parts weigh to its own stage, not to the
tube's, and its own `separationevent` drops it, read as an axial stage's is. Its mass and center
of gravity overrides are read as a stage's too, not as a pod set's
([A stage's mass and center of gravity overrides](#a-stages-mass-and-center-of-gravity-overrides)).

The design's side is in [Parallel stages](../physics/design.md#parallel-stages), and the flight's
in [Boosters beside the core](../physics/staging.md#boosters-beside-the-core). When its motors
light, and why one with no motor that lights stays on, is in
[Delays and ignition](#delays-and-ignition). The writer puts a parallel stage it read back inside
its tube.

**Left out, with a `Skipped` warning naming the reason.** HPR Sim leaves out a parallel stage:

- on a rocket of more than one stage on the axis. OpenRocket numbers the parallel stages among the
  axial ones, and no example or library design has one to check a reading against;
- inside a pod or another parallel stage;
- with no nose cone, body tube or transition in it;
- placed `after` the part before it, since a parallel stage sits along its tube;
- in any case where a pod set would be left out ([Pods](#pods)).

One written directly under `<rocket>`, as in Loft's `demo-quirks.ork`, is not read there, and
stays in the tally of tags HPR Sim does not read. OpenRocket 24.12 refuses to open that file. Every
parallel stage left out is kept whole for writing the file back
([what HPR Sim keeps](#what-the-simulator-keeps-for-writing-the-file-back)).

**Measured.** OpenRocket's *Parallel booster staging* example flies both its configurations as
saved. They are flown under OpenRocket's stored conditions, with recovery as saved
([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md)).
A configuration is named by its motors, stage by stage with the sustainer first, the stages
separated by `;`. For example, `[I115W-10; 2× E12-0]` is an I115W-10 in the core above two E12-0s in
the boosters, and `None` is a stage with no motor.

| configuration | apogee, OpenRocket / HPR Sim (m) | apogee $\Delta$ | largest speed $\Delta$ |
|---|--:|---:|---:|
| `[I115W-10; 2× E12-0]` | 1,123.6 / 1,088.6 | −3.12% | −1.13% |
| `[I115W-10; None]` | 851.8 / 830.9 | −2.45% | −1.02% |

In the first, the boosters drop at 2.44 s, at the E12s' charge, as in OpenRocket. In the second,
they hold no motor and stay on. The survey's only other parallel stages are the library's copy of
the same example and `demo-quirks.ork`'s.

[adr-171]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0171-a-parallel-stage-is-a-pod-set-that-separates.md
[adr-172]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0172-a-stage-s-first-burnout.md

#### What is left out, and why

A part HPR Sim cannot give an honest shape is **left out with a `Skipped` warning**, not guessed at.
The warning names the part and the reason. The design still opens and still lays out; what is
missing is named, never silent. No part in the whole corpus is left out now, under these rules:

| rule | in the corpus |
| --- | --- |
| an external part other than a fin set on anything but a body tube: a lug's or a button's footing on a nose cone is not a straight line | none |
| a fin set on a nose cone or a transition whose root can't be read along the surface ([below](#fins-on-a-nose-cone-or-a-transition)) | none; the 2 fin sets it caught, the cockpit of *Pods-\-airframes and winglets* in the jar's copy and the corpus's, are read since [M4.5g4](../decisions-and-roadmap.md#m4-5g4) |
| a freeform outline on a body tube that does not end on the root, which would have to be closed along a body it never touches | none |
| a freeform outline of more than 4,033 points. The design allows 4,096 ([the design model: the tree](../physics/design.md#the-tree)), since its check that the outline doesn't cross itself tests every pair of edges, a time that grows as the square of the points; the reader may add 63 root points on a nose cone or a transition ([below](#fins-on-a-nose-cone-or-a-transition)) | none; the largest of the survey's 14 outlines has 27 points |
| a part whose automatic radius needs a bore its parent has not got: a filled nose cone, or a packed part inside a nose cone ([above](#inside-a-nose-cone-or-a-transition)) | none; the 1 coupler in a nose cone it caught is read since [M2.2e7](../decisions-and-roadmap.md#m2-2e7) |

Another rule left out the 2 tube fin sets whose radius OpenRocket sizes from the body. That held
until [the milestone on tube fins sized from the body](../decisions-and-roadmap.md#m2-2e8) worked
that radius out ([Tube fins sized from the body](#tube-fins-sized-from-the-body)).

##### What a part left out does to the numbers

Most warnings give a direction, not a size; some give none. The directions follow from the physics
below and are tested on invented designs, not real ones. A warning that leaves a part out says what
the part and the parts inside it carried. Then it says which way the rocket's numbers lean without them,
against the same rocket with them. `hpr sim` flies none of the file's configurations once a part is
left out ([which configurations fly](#motors-and-their-configurations)). So the leans matter where
the rocket is still used: the library, the Python package, and a design `hpr convert` writes.

What a part carried counts everything inside it too, so a pod set holding a parachute says both its
lift and its canopy:

| carried | by | which way the numbers lean without it |
| --- | --- | --- |
| mass | every part but a pod set or a parallel stage, whose parts carry it | the mass reads low |
| drag | a nose cone, body tube, transition, fin set, tube fin set, launch lug or rail button | the drag reads low |
| lift | a nose cone, body tube, transition, fin set or tube fin set | the stability margin can read high or low |
| mass, and no lift | a launch lug, a rail button, a parachute, a streamer, or a part inside the body: a tube, coupler, engine block, ring, bulkhead, mass component, shock cord or fin tab | the stability margin reads high for a part aft of the center of gravity, low for one ahead |
| drag under canopy | a parachute or a streamer | the descent rate reads high if it opens in flight, low if it doesn't |

A tag HPR Sim doesn't read may carry mass, drag or lift, so its warning says the mass and the drag
can read low. It names the descent rate only when a parachute or a streamer is written inside it.

A part's mass and drag are never negative, so without them both read low. A canopy that opens sets
the descent rate, so without it the rocket falls faster. One that never opens carried only mass,
and a lighter rocket falls slower. Take away a part of mass $m$ at station $x_p$, with $M$ the
rocket's mass with the part. The center of gravity moves away from where the part sat:

$$
x_{\mathrm{CG}}' - x_{\mathrm{CG}} = \frac{m\,(x_{\mathrm{CG}} - x_p)}{M - m}
$$

Say a 0.2 kg (7.1 oz) part 1.5 m (4.9 ft) aft of the tip is left out of a 2.0 kg (4.4 lb) rocket
whose center of gravity is 1.0 m (3.3 ft) aft of the tip. The center of gravity moves
0.2 × (1.0 − 1.5) / 1.8 = −0.056 m, 56 mm (2.2 in) forward. The margin is
$(x_{\mathrm{CP}} - x_{\mathrm{CG}})/d$, so on a rocket 100 mm (3.9 in) across it reads 0.56
calibers high.

A part with lift moves the center of pressure too. Light fins at the aft end then read the margin
low, and the same fins at the front read it high. Heavy fins at the aft end can read it high as
well: their mass moves the center of gravity further than their lift moves the center of pressure.

A warning gives no direction for a number that something else in the rocket changes with the part:

- **An override above it.** OpenRocket can set the mass, center of gravity or drag of a part and
  everything inside it. A number set that way stays as the override sets it. The warning says so:
  "The mass and center of gravity stay as the body tube's override sets them". An override that
  sets the mass but not the center of gravity, or the other way round, leaves the margin free to
  move either way.
- **A part sized or placed from it.** A centering ring with an automatic bore takes it from the
  inner tube beside it. Without the tube, the ring closes to a solid disc. A part placed after it
  moves to follow the part before it instead. In the tests' invented design, a 100 mm (3.9 in)
  tube sits aft of the center of gravity between two such rings. Without it the rocket weighs
  89.6 g (3.16 oz) instead of 87.7 g (3.09 oz), and the margin reads 5.38 calibers instead of
  5.48. That's low, where a tube alone aft of the center of gravity reads it high. So the warning
  says "The mass and stability margin can read high or low, as parts sized from it change too".
  In another, a heavy mass placed after a tube in the nose slides to the tip without it, and the
  margin reads high, where a tube alone ahead of the center of gravity reads it low.

The tests in
[`crates/hpr/src/tests/left_out.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/src/tests/left_out.rs)
read one invented design with each kind of part, then with it left out. They check each lean and
the warning's words.

Some warnings give no lean at all. A part written as none of itself, such as a fin set of none, has
nothing to count. Neither has an empty pod set. Their warnings say no number depends on them. An
override on a pod set that holds nothing is left out, and the pod set's own figures are used: no
mass and no drag.

##### Fins on a nose cone or a transition

This covers how HPR Sim reads a fin set that sits on a nose cone or a transition. There the body's
surface is not level along the fin's root (the edge where the fin meets the body). This reading is
checked on one fin on one design, against OpenRocket only, and no measured flight checks it.

OpenRocket gives a fin's outline as points $(x, h)$: $x$ aft of the root's leading edge and $h$
out from the body's surface there. The root runs along the surface. On a body tube the surface is
a straight line at $h = 0$; on a nose cone it curves. The cockpit of OpenRocket's *Pods-\-airframes
and winglets* is a single fin on the last 50 mm (2.0 in) of a
[tangent ogive](../glossary.md#tangent-ogive) nose. Its outline is `(0, 0)`, `(9.35, 6.96)` and
`(50, 2.23)` mm. The last point is 2.23 mm (0.088 in) up. That is because the ogive's surface rises
2.23 mm (0.088 in) over those 50 mm (2.0 in).

HPR Sim reads such a fin as it is written ([the decision on fins on a nose cone][adr-166]):

- The outline is kept as written. The root is drawn through 63 points on the parent's profile
  between its ends, 64 straight pieces in all. On the cockpit each piece sits at most 0.14 µm
  inside the curve (`a_root_along_a_nose_cone_stays_within_its_documented_sag`).
- The fin's heights are measured from the radius at its root leading edge. That radius is also
  the body radius for its mass and its fin-body interference.
- The design's layout checks that every root point is within a micron of the surface. It also checks
  that the straight pieces between them cut off or add no more than 0.1% of the fin's area.

**How well it matches.** Through OpenRocket's own 21 root points, HPR Sim's area, mass and center of
mass for the cockpit are OpenRocket's (1.44954e-4 m², 0.172 g). They agree to the six digits
OpenRocket printed (`a_root_along_a_nose_cone_is_openrockets`). HPR Sim's 64 pieces give 0.029% less
area, nearer the curve. Closed straight along its chord instead, the cockpit would have 12.8% more
area than the file's. All five configurations of the example fly in `hpr sim` as saved. Its
centering rings wrap its 18 mm motor tube and fit the airframe around it ([a ring around its
tube](../physics/design.md#wider-than-its-parent)):

| configuration | OpenRocket's apogee (m) | HPR Sim's apogee (m) | difference |
|---|---:|---:|---:|
| [A8-3] | 32.3 | 32.3 | −0.13% |
| [B6-4] | 91 | 91 | +0.18% |
| [C6-5] | 200 | 201 | +0.48% |
| [C12-6] | 208 | 208 | +0.10% |
| [D16-6] | 246 | 246 | +0.10% |

These come from the committed comparison ([HPR Sim's flights against
OpenRocket's](#the-simulators-flights-against-openrockets)), each difference worked from the
unrounded apogees. The cockpit's drag counts: without it the [C6-5] would fly higher.

**What disagrees.**

- **Stability margin.** As the rocket leaves the rod, HPR Sim's margin is 0.071 to 0.076 calibers
  above OpenRocket's on all five configurations. That is the flattering side, and it does not come
  from the cockpit. At the margin's wind direction the single fin lies in the airflow's plane, and
  neither code counts it. Probes put it on two older departures:
  - OpenRocket's fin-fin interference factor, taken across the airframe's fin sets
    ([#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325));
  - the freeform wings' own center of pressure and normal force
    ([#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326)).
- **Cockpit normal force.** Across the airflow, the cockpit's own normal force is 31.5% above
  OpenRocket's (0.2784 against 0.2117 per radian at Mach 0.3). The cockpit's center of pressure is
  0.13 mm (0.0051 in) from OpenRocket's. The curved root isn't the cause
  ([#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326)). HPR Sim's larger cockpit
  normal force acts forward of the center of mass. So it shortens HPR Sim's margin against
  OpenRocket's, the safe side.

A fin set there is left out, with its reason, when:

- it is trapezoidal or elliptical (HPR Sim reads the root along the surface only from a freeform
  outline);
- it carries a tab or a fillet, whose models take a body tube;
- it is placed after a sibling or at an absolute station, where the reader can't find the
  surface;
- the body's radius is automatic, which the layout settles only after the reader draws the root;
- its root runs past the body's ends;
- its outline ends off the surface;
- the body narrows along its root (a boattail).

A design built in code that puts such a fin on a nose cone gets the same checks from the layout.
They come as a `DesignError::Geometry`, where the reader leaves the fin out with a warning. On a
body tube an outline that ends off the root is still left out. Writing the design back, HPR Sim
writes the outline alone, as OpenRocket does. So a root drawn through other points than the reader's
comes back through the reader's.

[adr-166]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0166-a-fin-root-that-follows-the-body.md
[adr-168]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0168-pods-powered-flies.md

One more thing is read as the simpler part HPR Sim models: a **row** of more than one ring read as
one. A warning makes what is missing from a mass visible. It is a measured departure, not a silent
compatibility claim ([the decision on visible departures][adr-064]). A rail button's **screw head**
was another until [the screw head was weighed](../decisions-and-roadmap.md#m4-5i)
([Mass properties](../physics/mass.md#fins-rail-buttons-and-roll-inertia);
[its decision record][adr-168]). A **cluster** of motor tubes was a third until
[every tube was read](../decisions-and-roadmap.md#m1-9b) ([above](#clusters)). A fin's **fillets**
were another until [they were weighed](../decisions-and-roadmap.md#m2-2e7) as OpenRocket does
([Mass properties](../physics/mass.md#fin-fillets)).

**A tube of no wall thickness carries no mass**, among them couplers in two of OpenRocket's own
example designs. Reading those as solid would invent the mass. A solid coupler filling a 50 mm (2.0
in) airframe for 180 mm (7.1 in) is a few hundred grams the design never had. Since
[the milestone on what a `.ork` leaves unsaid](../decisions-and-roadmap.md#m2-2b1), the rule holds
for every part. Since [issue #1273](https://github.com/nrdptel/fusionspace-eridanus/issues/1273)
such a part gets a `weighs_nothing` note, as any part with length and no mass does. OpenRocket 24.12 gives an inner tube, coupler, lug, nose
cone, transition, body tube or shoulder of no wall no mass either. That was measured on probe
designs ([the decision on what a `.ork` leaves unsaid][adr-061]). A solid body component is written
`<thickness>filled</thickness>`. An inner tube, coupler or lug that writes no thickness at all is
still read as no wall, with a warning. OpenRocket gives it a wall of its own, and no file in the
library has one ([Mass properties](../physics/mass.md#what-a-ork-leaves-unsaid-and-overrides)).

#### Checked against the answers OpenRocket cached

`auto 0.0125` is more than a flag. The number is what OpenRocket itself last worked out (in
OpenRocket 24.12, at least; older releases may differ, as the note below explains). That makes an
oracle for the resolution rules that needs no OpenRocket. `cargo xtask ork` runs it over the corpus.
It covers every automatic dimension that caches a number and sits on a component the file gives an
`<id>`. On September 27, 2026, with pods read, **71 of 75 agree** to a part in $10^9$. The 4 added since
September 23, 2026 are the pods' nose cones, and all 4 agree. Of the 4 that disagree, the 2 body radii are
settled in HPR Sim's favor [below](#openrocket-settles-it). The 2 packed radii follow the bore of
that tube. So they are settled with it by the bore rule, not measured (the oracle reads body radii
only).

**What that number is, measured.** OpenRocket 24.12 writes the radius it resolved, not the number
it read. A tube that says `auto 0.04` and has nothing to take is saved again as `auto 0.025`. It
also ignores the number when it opens a file ([below](#when-an-automatic-radius-has-nothing-to-take)).
One older statement disagrees. The 2021 change that started writing the number,
[OpenRocket PR #998](https://github.com/openrocket/openrocket/pull/998), calls it the "manual
value", the last one typed in. So a file saved by some release between then and OpenRocket 24.12 may cache a
hand-typed number rather than an answer. Which releases wrote which is not settled. That is one
more reason HPR Sim never takes the number as the tube's own radius.

HPR Sim reads the number in two places, and a warning says so each time. One is where it places a pod
set or a parallel stage on a tube with an automatic radius ([Pods](#pods)). The other is the wall of a
`filled` tube whose radius is automatic but reachable. Such a tube has no other number to be solid
to. No file in the corpus has one. (A tube whose radius takes OpenRocket's default is solid to that default instead,
[below](#when-an-automatic-radius-has-nothing-to-take).)

**What the oracle does not reach.** A cached answer only exists where OpenRocket wrote one. It never
writes one for two of the tags that matter most here. Across the whole corpus, `outerradius` caches
a number **0 times out of 131** and `innerradius` **0 out of 80**. So the 71 comparisons are all
`aftradius`, `foreradius`, `radius` and `packedradius`. The two rules this milestone adds are **an
inner tube's automatic outer radius** and **a ring's automatic bore**. They have *no oracle coverage
in these files* ([the evidence row](../evidence.md#g18)). They rest on their unit tests and on the
argument for them, until an OpenRocket oracle reads those parts too. The one
[below](#held-against-openrocket-itself) reads body radii only. The rest belongs to
[the OpenRocket reference-program milestone](../decisions-and-roadmap.md#m2-2). `cargo xtask ork`
prints the per-tag denominators and names the tags nothing reaches, so the gap is in the report
rather than only here. Since [the fin-fillet and inner-tube milestone](../decisions-and-roadmap.md#m2-2e7),
fourteen probe designs run in OpenRocket do reach an inner tube's automatic outer radius, a ring's
and a bulkhead's. They do so inside a nose cone, a transition and a body tube
([above](#inside-a-nose-cone-or-a-transition)). The library's own files still cache no such number.

The four cached numbers that disagree (not the four inside a pod) are one body tube and the
parachute packed inside it. The parachute's radius follows the tube's bore. Both are in
**OpenRocket's own "Dual parachute deployment" example**, which the corpus holds twice: once inside
the jar and once cached beside it. Its spine is a nose cone and four body tubes. The third tube
*states* a radius of 0.028321 m (0.09292 ft). Every automatic radius caches 0.028321 m (0.09292 ft)
too, except that the first tube caches 0.025 m (0.082 ft). HPR Sim resolves them all to 0.028321 m
(0.09292 ft).

<a id="openrocket-settles-it"></a>

**OpenRocket itself settles it, and agrees with HPR Sim.** Run on that file
([below](#when-an-automatic-radius-has-nothing-to-take)), OpenRocket 24.12 first reads the first
tube as 0.025 m (0.082 ft), its default. Once it works the design out again, as it does when saving,
it reads 0.028321 m (0.09292 ft), and writes that. The first reading depends on an unrelated part,
the coupler inside the *second* tube, whose own radius is automatic. The tenth and eleventh rows of
the table below are the same small design without and with such a coupler. Only the one with it is
first read at the default. So the 0.025 m (0.082 ft) in the file is most likely a first reading that
an earlier save wrote out. The probe reads before and after a save, not twice without one. Nothing
yet checks which radius OpenRocket's own simulation uses after a plain open.
[The OpenRocket reference-program milestone](../decisions-and-roadmap.md#m2-2) will. HPR Sim is held
to the answer OpenRocket settles on.

<a id="held-against-openrocket-itself"></a>

**Held against OpenRocket itself.** `cargo xtask ork` also compares every body radius HPR Sim
resolves with the one OpenRocket 24.12 settles on for the same file. The settled radii are read from
the oracle's committed results in `validation/fixtures/ork/openrocket-automatic-radius.json`. The
command prints the result on its line "body radii against OpenRocket 24.12 run on the same file".
The comparison covers 18 of the 19 files OpenRocket was run on: the 17 examples in its jar, and the
parachute catalog below. OpenRocket refuses the 19th, below. **67 of 67
agree**: body radii this time, a different 67 from the cached numbers above. Unlike the cached
answers, this reaches every body radius, fixed or automatic, including the Dual parachute tube.

#### When an automatic radius has nothing to take

Sometimes a chain of automatic radii has no fixed radius anywhere along it, so the [neighbor
rule](../physics/design.md#automatic-dimensions) has nothing to work from. For example, a nose
cone's base follows the tube behind it, and that tube follows the nose cone. Two designs in the
reference library do this. HPR Sim gives each such radius **OpenRocket's own default, 25 mm (0.98
in)**, as a fixed radius. It raises a warning at the radius's tag, naming the radius. A document
whose `<rocket>` holds nothing at all is not a design, and is reported that way.

**If you see that warning,** the design has a radius its author never set. OpenRocket 24.12 shows a
tube there at 25 mm (0.98 in) too. It shows a nose cone's base or a transition's end that looks at
another automatic radius at −1 m (−3.3 ft). No shape can have such a radius. Neither is likely to be
the rocket that was built. Set the radius in the design (in OpenRocket, untick *Automatic* and type
the diameter) and open it again.

**Why 25 mm (0.98 in).** OpenRocket's user guide doesn't say what happens here. Its issue tracker
does:

- A maintainer: "OR returns the default radius"
  ([#1988](https://github.com/openrocket/openrocket/issues/1988#issuecomment-1397654629)).
- An open issue: a tube left with nothing to take "reverts to default diameter"
  ([#1992](https://github.com/openrocket/openrocket/issues/1992)).
- A user reports a nose cone that "may be retaining the default 1.969 in. base diameter"
  ([#871](https://github.com/openrocket/openrocket/issues/871)). That is 50.0 mm (2.0 in) across, or
  25 mm (0.98 in) of radius. It is a user's guess, so the number rests on the measurement below.

Since 2021, OpenRocket's dialogs gray out the checkbox where a radius would have nothing to take
([PR #998](https://github.com/openrocket/openrocket/pull/998)). Even so, #1988 shows a later version
still leaving one ticked. So chains like these come mostly from older or hand-written files.

**Measured.** `validation/oracles/openrocket/automatic_radius.py` runs the OpenRocket 24.12 program
on fifteen small designs of its own and records the radius it gives each body component. It
records it twice: when the file is first opened, and once OpenRocket has worked the design out
again, as saving makes it do. The results are committed in
`validation/fixtures/ork/openrocket-automatic-radius.json`, and the test
`hpr_io::ork::tests::a_radius_with_nothing_to_take_is_openrockets_default` holds HPR Sim to them.

In the table, radii are listed forward to aft. "30 to 20" is a transition's forward and aft
radius, and "\|" is a stage boundary. OpenRocket's column is the settled answer. **unset** is
OpenRocket's own mark for a radius it hasn't worked out. OpenRocket stores that mark as a radius of
`-1`.

| design | what the file says | OpenRocket 24.12 | HPR Sim |
|---|---|---|---|
| a tube | `auto` | 25 mm (0.98 in) | 25 mm (0.98 in) |
| a tube | `auto 0.04` | 25 mm (0.98 in) | 25 mm (0.98 in) |
| two tubes | `auto`, `auto 0.04` | 25, 25 mm (0.98 in) | 25, 25 mm (0.98 in) |
| a nose cone | `auto` | 25 mm (0.98 in) | 25 mm (0.98 in) |
| a nose cone | `auto 0.03` | 25 mm (0.98 in) | 25 mm (0.98 in) |
| a transition | `auto 0.03` to `auto 0.02` | 25 to 25 mm (0.98 to 0.98 in) | 25 to 25 mm (0.98 to 0.98 in) |
| a nose cone, a tube | `auto 0.03`, `auto 0.03` | **unset**, 25 mm (0.98 in) | 25, 25 mm (0.98 in) |
| a nose cone, a tube, a transition, a tube | `auto 0.033`, `auto`, `auto` to 22 mm (0.87 in), 22 mm (0.87 in) | **unset**, 25 mm (0.98 in), **unset** to 22 mm (0.87 in), 22 mm (0.87 in) | 25, 25, 25 to 22, 22 mm (0.87 in) |
| a nose cone, a tube (the control) | `auto`, 30 mm (1.2 in) | 30, 30 mm (1.2 in) | 30, 30 mm (1.2 in) |
| a nose cone, two tubes, a tube | `auto`, `auto`, `auto`, 30 mm (1.2 in) | 30, 30, 30, 30 mm (1.2 in) | 30, 30, 30, 30 mm (1.2 in) |
| the same, a coupler of automatic radius in the third component | as above | 30, 30, 30, 30 mm (1.2 in, first read: 30, **25**, 30, 30) | 30, 30, 30, 30 mm (1.2 in) |
| a tube, two tubes | 30 mm (1.2 in), `auto`, `auto` | 30, 30, 30 mm (1.2 in) | 30, 30, 30 mm (1.2 in) |
| a tube, a transition, a tube | 30 mm (1.2 in), 30 mm (1.2 in) to `auto`, `auto` | 30, 30 mm (1.2 in) to **unset**, 25 mm (0.98 in) | 30, 30 to 25, 25 mm (0.98 in) |
| a nose cone, a transition, a tube | `auto`, `auto` to 20 mm (0.79 in), 20 mm (0.79 in) | **unset**, **unset** to 20, 20 mm (0.79 in) | 25, 25 to 20, 20 mm (0.79 in) |
| a nose cone, a tube \| a tube | `auto`, `auto` \| 30 mm (1.2 in) | 30, 30 \| 30 mm (1.2 in) | 30, 30 \| 30 mm (1.2 in) |

What the table shows:

- **The number cached after `auto` is ignored.** OpenRocket gives the tube that caches 0.04 m (0.13
  ft) 25 mm (0.98 in), and HPR Sim does the same. The cache is an answer OpenRocket once wrote,
  never an input.
- **A chain that reaches a fixed radius takes it**, in every case probed. That holds with up to two
  automatic radii in between, and across a stage boundary too, in both programs. The default is only
  for a chain with nothing fixed on it.
- **HPR Sim departs from OpenRocket in one way, on purpose.** Where a nose cone's base or a
  transition's end looks at another automatic radius, OpenRocket gives it −1 m (−3.3 ft). No shape
  can have a negative radius, so HPR Sim gives it 25 mm (0.98 in) too. The chain is then one radius
  end to end. That is 6 of the 39 radii in the table.
- **OpenRocket's first reading can differ from its answer.** With a coupler of automatic radius in
  the third component, OpenRocket first reads the tube ahead of it at its default. It corrects it to
  30 mm (1.2 in) when it works the design out again. That is the Dual parachute example's cached 25
  mm (0.98 in) ([above](#checked-against-the-answers-openrocket-cached)).

**Worked example.** The eighth row is the chain in [Loft][loft]'s quirks fixture, on a small copy
the oracle script `automatic_radius.py` writes itself. It holds a nose cone whose base is automatic
(it caches 0.033 m (0.11 ft)) and an automatic tube. Then comes a transition whose forward end is
automatic and whose aft end is fixed at 22 mm (0.87 in). A 22 mm (0.87 in) tube follows. Each
automatic radius follows another automatic radius. A transition's two ends never follow each other.
So the fixed 22 mm (0.87 in) stops at the transition, and none of the three ever reaches it. (The
same is why, in the thirteenth row, a transition's fixed forward end doesn't reach its automatic aft
end.)

HPR Sim gives all three 25 mm (0.98 in). The nose cone ends at 25 mm (0.98 in) and the tube is 25 mm
(0.98 in). The transition narrows from 25 mm (0.98 in) to 22 mm (0.87 in). The cached 0.033 m (0.11
ft) is not used, and three warnings name the tags.

**A tube's wall is judged against the default.** A tube whose automatic radius takes the default
has its wall read again, now there is a radius to read it against. The rule is the one a stated
radius gets. A wall that is `filled`, or at least as thick as 25 mm (0.98 in), is solid to 25 mm
(0.98 in).
The test
`a_tube_given_the_default_has_its_wall_judged_against_it` holds that.

**The three files this settles** (`cargo xtask ork` prints the counts):

| file | what it holds | what happens |
|---|---|---|
| [Debrief][debrief]'s `sample-design.ork` | a `<rocket>` with a name, a comment and nothing else, plus a stored simulation | holds no design; counted apart, not as a failure. Its stored simulation is read ([stored simulations](#what-openrocket-last-did-stored-simulations)) |
| the `openrocket-database` parachute catalog | four tubes, every radius a bare `auto`, carrying the catalog's parachutes | lays out, four tubes at 25 mm (0.98 in), just as OpenRocket 24.12 opens it |
| [Loft][loft]'s `demo-quirks.ork` | the worked example's chain, and a parallel stage placed directly under the rocket | lays out as in the worked example. **OpenRocket 24.12 will not open this file**: it refuses a parallel stage there, so its answers for this chain come from the oracle script's copy. HPR Sim opens it and skips the parallel stage with a warning: HPR Sim reads a parallel stage only inside a body tube ([Parallel stages](#parallel-stages)) |

How it was decided, and the sources quoted in full, are in
[the decision on an automatic radius with nothing to take][adr-054].

#### Measured on the reference library

`cargo xtask ork`, over the 73 readable files, on October 24, 2026:

| | |
|---|---|
| designs whose `Rocket` lays out | 72 of the 72 files that hold a design |
| documents that hold no design | 1, among the 73 readable files |
| automatic radii given OpenRocket's default, 25 mm (0.98 in) | 7, in 2 designs: 5 on body tubes, 1 on a nose cone, 1 on a transition |
| body radii against OpenRocket 24.12 run on the same file | 67 of 67 agree, over 18 of the 19 files it was run on |
| body components | 274 |
| parts on and inside them | 802 |
| by kind | 198 centering rings, 161 inner tubes, 134 parachutes, 114 fin sets, 82 mass components, 42 shock cords, 28 launch lugs, 16 rail buttons, 9 pod sets, 8 body tubes, 4 nose cones, 2 streamers, 2 transitions, 2 tube fin sets |
| automatic dimensions marked for the layout to resolve | 321, plus the 7 above given the default: 328 in the files |
| parts left out, with a reason | none; 2 before [M4.5g4](../decisions-and-roadmap.md#m4-5g4) read a fin set on a nose cone, 4 before [M2.2e8](../decisions-and-roadmap.md#m2-2e8) read tube fins sized from the body, 5 before [M2.2e7](../decisions-and-roadmap.md#m2-2e7) read a coupler inside a nose cone |
| parts that lay out weighing nothing | 25, every one explained (below) |
| warnings raised | 10: 1 skipped, 9 unusual ([what they are, and how many there were before each milestone that cut them](#what-the-warnings-are)) |
| tags no milestone reads yet | none since parallel stages are read ([Parallel stages](#parallel-stages)); 3 `parallelstage` before, and 9 `podset` too before pods were read ([Pods](#pods)) |

**The 25 parts that weigh nothing** are worth checking. A structural part with no mass was silent until
[issue #1273](https://github.com/nrdptel/fusionspace-eridanus/issues/1273)'s `weighs_nothing` note: the design lays out, the report is written, and the mass is missing. All 25 are accounted
for:

- 11 are pod sets. A pod set weighs nothing of its own, and a parallel stage is laid out as one
  ([Pods](#pods), [Parallel stages](#parallel-stages)).
- 8 are inner tubes (couplers among them) whose wall the file states as zero. OpenRocket gives those
  no mass too ([the decision on what a `.ork` leaves unsaid][adr-061]).
- 3 are body tubes of no length, no wall and no radius. Each is the "phantom" tube that a pod's
  parts hang from ([A pod of no length](#pods)).
- 1 is a mass object the file says weighs 0 kg.
- 2 are transitions the designs *override* to zero mass. That override is OpenRocket's
  ["base drag hack"](https://openrocket.readthedocs.io/en/latest/): a massless, dragless transition
  added only to change the base geometry.

`cargo xtask ork` counts them by kind, so a new one would show up. Before
[the milestone on what a `.ork` leaves unsaid](../decisions-and-roadmap.md#m2-2b1) the survey
counted 21 here. The 7 extra (2 body tubes, 2 fin sets, 2 inner tubes and a nose cone) name no
material, and now take OpenRocket's default.

<a id="what-the-warnings-are"></a>**What the 10 warnings are.** Every one is a reading this page
explains, and none of them means a file is broken. Before
[parallel stages were read](../decisions-and-roadmap.md#m4-5m) there were 12. Before
[a rail button's screw head was weighed](../decisions-and-roadmap.md#m4-5i) there were 14.
Before [fins on a nose cone were read](../decisions-and-roadmap.md#m4-5g4) there were 16. Before
[tube fins sized from the body were read](../decisions-and-roadmap.md#m2-2e8) there were 18.
Before [fin fillets were weighed and an automatic radius inside a nose cone was
read](../decisions-and-roadmap.md#m2-2e7) there were 21. Before
[the old override flag was read as OpenRocket does](../decisions-and-roadmap.md#m2-2e6) there
were 31. Before [pods were read](../decisions-and-roadmap.md#m1-13b) there were 35, and before
[clusters were read](../decisions-and-roadmap.md#m1-9b) 39. Before
[the packed-radius change](../decisions-and-roadmap.md#m2-2b3) there were 57: 5 more for a
`packedradius` the file does not give, read as zero. HPR Sim now reads that as OpenRocket's 12.5 mm
(0.49 in) ([packed parts](../physics/mass.md#packed-parts)).

| kind | count | what raised it |
|---|--:|---|
| `Unusual` | 1 | a part with no axial offset |
| `Unusual` | 7 | automatic radii with nothing along their chains to take, given OpenRocket's default ([above](#when-an-automatic-radius-has-nothing-to-take)) |
| `Unusual` | 1 | a `<rocket>` holding nothing, so the document holds no design |
| `Skipped` | 1 | a tally of the tags HPR Sim does not read where they are written, kept in `x-openrocket`, one per design that has any: the parallel stage directly under the rocket in `demo-quirks.ork` ([Parallel stages](#parallel-stages)); 3 before parallel stages were read, 7 before pods were read |

Every design that holds a design lays out. The one readable document that doesn't is Debrief's
demonstration file. It holds no design at all: it is a stored simulation with a rocket's name on
it. The two designs that needed
a radius the file doesn't give are
[above](#when-an-automatic-radius-has-nothing-to-take).

[adr-054]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0054-an-automatic-radius-with-nothing-to-take-is.md
[adr-053]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0053-the-parts-on-and-inside-a-ork-body-degrees-what.md
[techdoc]: https://openrocket.sourceforge.net/techdoc.pdf
[barrowman-1967]: https://ntrs.nasa.gov/citations/20010047838
[issue-360]: https://github.com/nrdptel/fusionspace-eridanus/issues/360
[dialog]: https://openrocket.readthedocs.io/en/latest/_images/body_tube_config.png
[finishes]: https://openrocket.readthedocs.io/en/latest/user_guide/overrides_and_surface_finish.html
[forum]: https://www.rocketryforum.com/threads/open-rocket-finishes.57558/post-585716
[issue-133]: https://github.com/nrdptel/fusionspace-eridanus/issues/133
[finish-api]: https://hpr.fusionspace.co/api/hpr_design/finish/enum.Finish.html
[p-inner]: https://hpr.fusionspace.co/api/hpr_design/parts/struct.InnerTube.html
[p-podset]: https://hpr.fusionspace.co/api/hpr_design/parts/struct.PodSet.html
[p-stage]: https://hpr.fusionspace.co/api/hpr_design/tree/struct.Stage.html
[p-parallel]: https://hpr.fusionspace.co/api/hpr_design/tree/struct.ParallelStage.html
[p-ring]: https://hpr.fusionspace.co/api/hpr_design/parts/struct.CenteringRing.html
[p-fins]: https://hpr.fusionspace.co/api/hpr_design/fins/struct.FinSet.html
[p-tubefins]: https://hpr.fusionspace.co/api/hpr_design/fins/struct.TubeFinSet.html
[p-lug]: https://hpr.fusionspace.co/api/hpr_design/parts/struct.LaunchLug.html
[p-button]: https://hpr.fusionspace.co/api/hpr_design/parts/struct.RailButton.html
[p-mass]: https://hpr.fusionspace.co/api/hpr_design/parts/struct.MassComponent.html
[p-chute]: https://hpr.fusionspace.co/api/hpr_design/parts/struct.Parachute.html
[p-streamer]: https://hpr.fusionspace.co/api/hpr_design/parts/struct.Streamer.html
[p-cord]: https://hpr.fusionspace.co/api/hpr_design/parts/struct.ShockCord.html
[p-position]: https://hpr.fusionspace.co/api/hpr_design/tree/enum.Position.html
[p-layout]: https://hpr.fusionspace.co/api/hpr_design/tree/struct.Rocket.html#method.layout

## Motors and recovery

The motors each configuration flies, and when parachutes open and stages separate.

### Motors and their configurations

**In short.** HPR Sim reads every motor a design names, in every configuration, with when it lights
and its ejection delay. It finds the thrust curve in the file itself, in curves a caller supplies,
or in HPR Sim's bundled catalog. A configuration becomes one the rocket can fly only when every
motor in it has a curve. Each motor must also light at a moment HPR Sim can fly. Of the 170
configurations in the reference library and OpenRocket's examples, **154 fly** with HPR Sim alone,
and **161** with OpenRocket's motor database supplied (`cargo xtask ork` counts it). The rest are read, kept, and say why not.

A **configuration** is one set of motors to fly the design with. OpenRocket calls it a *flight
configuration*, and a design can have several, one per motor choice. The file keeps it in two
places:

- `<rocket>` declares each one: a `configid`, a name, whether it is the one OpenRocket opens with
  (`default="true"`), and which stages fly.
- Each **motor mount** (a body tube or inner tube holding a motor) holds a `<motor configid="…">`
  per configuration. It gives the manufacturer, the designation such as `H148R`, and a `digest`
  (OpenRocket's fingerprint of the thrust curve's data). It also gives the case diameter and
  length, and the ejection delay. The mount also says when its motor lights, and may say it
  differently for each configuration.

So HPR Sim collects each mount's motor into its configuration. A mount that names a configuration
the rocket never declares still gets one, with a warning ([a Loft
lesson](../decisions-and-roadmap.md#l65)).

#### Where the thrust curve comes from

A `<motor>` names a motor; it does not describe one. HPR Sim looks for its thrust curve in three
places, in this order:

1. **Inside the file.** From schema 1.11 (the `version` on the file's `<openrocket>` element),
   OpenRocket can save each motor's curve in the archive as `thrustcurves/<digest>.rse`. The file is
   named by the `digest` the `<motor>` gives ([a Loft lesson](../decisions-and-roadmap.md#l57)).
   That is exactly the curve the design was saved with. OpenRocket 24.12 still writes 1.10, so few
   files carry one yet: one file in the reference library does.
2. **Curves a caller supplies**, each for one digest, through
   [`design_with`](../api/hpr_io/ork/fn.design_with.html). A supplied curve is never matched by
   name, only by the digest. HPR Sim ships none: the validation survey supplies OpenRocket's own
   motor database ([motors in the reference library](#motors-in-the-reference-library)).
3. **HPR Sim's bundled catalog**: [ThrustCurve.org's 1,004 solid motors](../physics/motor.md#the-whole-catalog). The
   manufacturer and the designation must both match, ignoring case, spaces and hyphens, except a
   space or hyphen between two digits. Both are
   needed: an Estes `B4` is not a Quest `B4`. Where the motor has several files, the `digest`
   picks the one holding OpenRocket's curve, with that file's masses and the catalog's case. Where
   that file's own header gives a length 1 mm (0.039 in) or more from the catalog's, a warning
   gives both lengths and which way the margin errs
   ([where its mass is placed](../physics/motor.md#the-motor-a-design-file-names)). A digest with no match
   flies the motor's default file, with a warning; a motor with no digest flies it with none
   ([the motor a design file names](../physics/motor.md#the-motor-a-design-file-names)).

OpenRocket's own order is the other way round: its motor database first, then the curve in the
file. Its reason is that the database "may have more accurate or updated data" (its file
specification). The curve in the file is the exact one. So HPR Sim reads the file first. On a file that carries curves, HPR Sim and
OpenRocket can fly different curves for the same motor.

HPR Sim builds the motor from the curve file's header, as it does for any catalog motor. The header
holds the case size and the loaded and propellant masses; a bundled file the digest names takes the
catalog's case size instead. HPR Sim does not use the mass or
center-of-gravity column listed beside each thrust point. A warning says so where the design's case
size and the curve's differ by more than a millimeter. Then the design's size places the case's
forward end, and the curve's size places its mass, centered half that length forward of the
nozzle. A motor found in none of the three places is kept with its reason. Nothing
is invented for it. A hybrid motor (solid fuel burned with a liquid or gas oxidiser) never gets a
curve: HPR Sim flies commercial solid motors only.

**The nozzle exit.** OpenRocket 26.xx (its development line, schema 1.11) can save a motor's
nozzle exit diameter, in meters, as `<nozzleexitdiameter>` at the end of its `<motor>`, `0` for
none. HPR Sim reads it into the motor's nozzle, whichever of the three places gives the curve, and
corrects the thrust for the air's pressure with it, taking the curve as measured at standard
sea-level pressure, 101,325 Pa ([Thrust at altitude](../physics/motor.md#thrust-at-altitude)).
OpenRocket 26.xx's own flights agree with that: on a probe of an A8 given a 12.3 mm (0.48 in) exit
and flown from 1,400 m (4,593 ft), the exit adds 58.8 m (193 ft) to the apogee in both. An exit
that size is too wide for an A8, so the probe checks the correction and nothing else. The script
[`edge_probes.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/edge_probes.py)
flies both, run by hand, as the development build isn't in CI. Its record,
[`openrocket-edge-probes.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/openrocket-edge-probes.json),
is checked in CI by `a_nozzle_exit_and_aerodynamic_tables_from_openrocket_26_are_read_as_it_writes_them`,
and
[ADR-435](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0435-design-files-read-as-openrocket-applies-them.md)
gives its run.
A `.ork` motor with a nozzle exit still records no test stand, so its flight warns (issue
[#2073](https://github.com/nrdptel/fusionspace-eridanus/issues/2073)): from a stand in thinner air,
the rail-exit speed reads high, the side that flatters
([Thrust at altitude](../physics/motor.md#thrust-at-altitude) says why).
An exit that is negative or wider than the motor's case is dropped with a warning, so the
configuration isn't flown. A file written back keeps the exit
(`a_nozzle_exit_a_motor_states_is_flown`, `a_nozzle_exit_round_trips`; issue
[#1353](https://github.com/nrdptel/fusionspace-eridanus/issues/1353)).

To fly a motor none of the three places has, build the configuration yourself. Read its `.eng` or
`.rse` file with `hpr_motor` ([Solid motors](../physics/motor.md)) and put it in an
`hpr_design::Configuration`.

#### Delays and ignition

| the file says | it means | source |
|---|---|---|
| `<delay>6.0</delay>` | the ejection charge fires 6 s after the motor burns out. HPR Sim counts from the burn's end, where the thrust falls past a threshold, 5% of its peak; OpenRocket 24.12 counts from the curve's last point | OpenRocket's [technical documentation][techdoc], p. 8; [where the delay starts](../physics/motor.md#delays) |
| `<delay>0.0</delay>` | the charge fires at burnout | the same, p. 10: "zero-delay motors" |
| `<delay>none</delay>` | plugged: no ejection charge | the same, p. 8 ("P … stands for plugged"); OpenRocket [issue #2002](https://github.com/openrocket/openrocket/issues/2002) |
| `<ignitionevent>automatic</ignitionevent>` | the bottom stage lights at launch; a stage above lights at the ejection charge of the stage below | OpenRocket's [FAQ](https://wiki.openrocket.info/FAQ), "How do I create a staged rocket?" |
| `launch`, `burnout`, `ejectioncharge`, `never` | at launch; at the first burnout or ejection charge of the stage below; never | OpenRocket 24.12's labels, with every word measured by a committed probe ([below](#what-the-words-mean)). A word HPR Sim does not know is kept as written |
| `<ignitiondelay>1.5</ignitiondelay>` | 1.5 s after that event | the [technical documentation][techdoc], section 4.2.6 |

A `0` means something different here than in a motor file. An `.eng` file has no word for plugged,
so HPR Sim reads its `0` as "zero or plugged" ([ejection delay](../glossary.md#ejection-delay)). A
`.ork` has `none` for plugged, and OpenRocket flies a `0` as a charge at burnout. In its own
"Parallel booster staging" example, the E12-0's burnout and ejection charge are stored at the same
2.44 s. Until OpenRocket 23.09 put *plugged* in its delay list
([issue #2090](https://github.com/openrocket/openrocket/issues/2090)), few authors knew to type
`none`. Some used `0` to mean plugged, as OpenRocket's own examples did
([issue #2111](https://github.com/openrocket/openrocket/issues/2111)). So a `0` in an older design
may be meant as plugged; HPR Sim reads it as the file says, as OpenRocket does. 21 motors in the
reference library have one.

A configuration's own `<ignitionconfiguration>` replaces the mount's event and delay one at a time:
whichever it leaves out, the mount's own value stands.

HPR Sim flies each motor's ignition as the file says it. Here $d$ is the ignition delay, and a
missing delay is 0. "The stage below" is the next stage aft on the axis, since a parallel stage
hangs beside its stage, not below it. Its burnout is its first motor's. That is the first of its
motors to burn out, by each one's ignition time plus its curve's burn time, whichever mount holds
it. On a tie, the first in the file counts. The rules are also in the
[`hpr_io::ork::staging`](../api/hpr_io/ork/staging/index.html) module's documentation.

| the file says | HPR Sim lights the motor |
|---|---|
| `launch` plus $d$ | $d$ seconds after launch |
| `automatic` plus $d$, in the bottom stage | $d$ seconds after launch (an [air start](../glossary.md#air-start) when $d$ is more than 0) |
| `automatic` plus $d$, in a stage above | as `ejectioncharge` |
| `ejectioncharge` plus $d$ | where the stage below's motor ends its burn, plus that motor's ejection delay, plus $d$; refused when the stage below has motors in more than one mount |
| `burnout` plus $d$ | $d$ seconds after the stage below's first burnout: the first of its motors to burn out, by each one's ignition and curve |
| `never` | never: the motor rides loaded, with no thrust |
| `burnout` or `ejectioncharge`, in the bottom stage | never, since it has no stage below |
| `ejectioncharge` or `automatic`, when the stage below's motor is plugged | never, since a plugged motor fires no charge |
| `automatic` plus $d$, in a [parallel stage](#parallel-stages) hung on the last stage on the axis | $d$ seconds after launch, as OpenRocket lights the E12s of its *Parallel booster staging* with the I115W at 0 s |
| `launch` plus $d$ or `never`, in a parallel stage | as written |
| any other event in a parallel stage | refused by name: HPR Sim has no reading for it |

A motor that never lights is flown as OpenRocket flies it: carried with all its propellant, giving
no thrust. So is a motor that waits on one that never lights. That follows from the probes, since
a motor that never lights has no burnout or charge, but no probe chains two. A stage that
separates at the burnout or ejection charge of its own motor, when that motor never lights, never
separates. A parallel stage with no motor that lights stays on too. Its `burnout` or `ejection`
separation never comes. In configuration 2 of *Parallel booster staging*, OpenRocket records no
`STAGE_SEPARATION` event and the boosters land with the core
([the parallel-stage decision][adr-171]). `upperignition` as a parallel stage's separation is
refused by name.

These rules come from a committed probe, `validation/oracles/openrocket/unlit_motors.py`
([the unlit-motor milestone](../decisions-and-roadmap.md#m2-2e10)). It flies OpenRocket's
*Two stage high power rocket* example, an I59WN over an I357T, five ways. In three, the booster never lights (set
`never`, or at `burnout` or `ejectioncharge` in the bottom stage) and the sustainer lights at
launch. In two, the booster is plugged and lights at launch, and the sustainer waits on its charge
(`ejectioncharge`, or `automatic`). Each time, OpenRocket lights one motor and separates nothing.
The booster's separation is set at its own motor's `burnout` and `ejection` in two of them, which
measures that rule. In the other three it is `never`.
By apogee the rocket has lost exactly that motor's propellant: the sustainer's 0.272 kg, or the
booster's 0.1792 kg. The unlit one keeps all of its own. Two controls fly the example as written,
and with the booster not plugged, where its charge lights the sustainer 14 s after its burnout.
One exception is recorded apart: with an H148R-0 in both stages, OpenRocket's mass column loses
nothing while a motor burns ([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185)). The test
`openrocket_flies_a_motor_whose_ignition_never_comes_unlit` in `crates/hpr-io/src/ork/tests.rs`
holds the record.

A configuration is still not flown when a motor names a word HPR Sim does not know. It is also not
flown when a motor waits on a stage below with no motor (not yet probed). The same goes for a motor
that waits on the charge of a motor that states no delay. Nor is it flown when a motor waits on the
charge of a stage below with motors in more than one mount. That covers `ejectioncharge`, or
`automatic` in a stage above. It is not flown there, because which fires its charge first is not
measured. And it is not flown when no motor of it lights at all, since the rocket would not leave
the pad. Its reason is *a motor HPR Sim can't light as written*.

**A stage's burnout is its first motor's.** A second committed probe,
`validation/oracles/openrocket/first_burnout.py`, shows it
([a stage's first burnout](../decisions-and-roadmap.md#m4-5n);
[the first-burnout decision][adr-172]). It flies the first configuration of OpenRocket's
*Pods-\-powered with recovery deployment*, with nothing deployed. Its booster holds a motor in its
main tube and one in each of two pods. As saved, the main tube's B6 burns out first, at 0.86 s, so
it can't tell the first burnout from the main tube's. With a C6 in the main tube instead, the C6
burns out at 1.86 s. OpenRocket separates the booster and lights the sustainer at the pods' burnout,
1.01 s. With C6s in the pods instead, OpenRocket does both at the B6's 0.86 s. So the stage burns
out with its first motor, whichever mount holds it, not with the main tube's or the last. The record
is `validation/fixtures/ork/openrocket-first-burnout.json`.

#### Which configurations the rocket flies

HPR Sim reads each motor's ignition ([above](#delays-and-ignition)) and each stage's separation
([below](#when-parachutes-open-and-stages-separate)) into the flight. It has done so since
[the milestone that flew `.ork` staging](../decisions-and-roadmap.md#m1-9c). The decision record is
[a `.ork` file's ignitions and one powered separation][adr-076]. A configuration becomes
one of the rocket's only when all of these hold. Otherwise flying it would be wrong, for example
lighting a sustainer on the pad.

- Every motor has a thrust curve, and a case diameter and length.
- Every motor lights at a moment HPR Sim can fly. That is at launch, at a time after launch, or
  after the stage below burns out or fires its charge. Or it never lights, as
  [above](#delays-and-ignition).
- No motor sits in a part HPR Sim doesn't read yet. Examples are a parallel stage on a rocket of
  several stages and a pod set HPR Sim could not lay out
  ([parts kept unread](../decisions-and-roadmap.md#m3-1c4)).
  A motor in a parallel stage HPR Sim reads flies ([Parallel stages](#parallel-stages)). A motor in
  a [cluster](../glossary.md#cluster) of motor tubes flies with one motor in every tube
  ([above](#clusters)).
- No stage is switched off in the configuration's own stage list
  (`<stage number="1" active="false"/>`). OpenRocket leaves a switched-off stage out of the flight,
  and HPR Sim flies every stage.
- The rocket and its motor mounts were read without a single warning. Nothing was left out (a pod,
  a parallel stage HPR Sim can't read, a part HPR Sim could not shape). Nothing was dropped or
  simplified (a ring written as a row read as one, a material that could not be read). Nothing was
  assumed (a shape HPR Sim does not know read as a cone).
  Otherwise HPR Sim might fly a different rocket from the design, so no configuration of it is
  flown. One design in the library was held back only by its shoulders of no wall. Since
  [the milestone on what a `.ork` leaves unsaid](../decisions-and-roadmap.md#m2-2b1) reads
  them as OpenRocket does, it flies.
- No mount holds two motors for the configuration. Which one OpenRocket would fly is not known, so
  neither flies.
- Its stages come apart in a way HPR Sim can fly. Each separation is flown, from the tail forward.
  Each one's time must be known before the flight: a time after launch, or after a motor lights,
  burns out or fires its ejection charge. At that time a motor ahead of it must still be burning or yet to
  light, and no motor behind it may be. That is a powered separation, which drops the stages
  behind it and flies the rest on as a sustainer
  ([Several separations](../physics/staging.md#several-separations)). One exception: a separation
  at its own stage's first `burnout`, or at the ignition above where that waits on it, may drop the stage's own other motors still burning, as
  OpenRocket does. It drops only motors lit strictly before the split, and only when the split is
  powered. That means a motor ahead of it burns then, or lights then or later. The reader marks such a
  staging `drops_burning` wherever another of the stage's mounts lights a motor, and HPR Sim's flight drops a burning motor only for a marked staging. A
  delay after that burnout counts too, though OpenRocket's probe measured only a split with none.
  The dropped part flies with no thrust, and `hpr sim` notes the impulse it leaves out
  ([A booster dropped still burning](../physics/staging.md#a-booster-dropped-still-burning)). A
  motor behind it still to light, or lit at the split itself, is refused. So is any other
  separation while a motor behind it burns. A separation at apogee or on the way down is left out,
  and the configuration flies whole ([below](#when-parachutes-open-and-stages-separate)). An earlier
  one with nothing ahead of it left to burn is flown on two conditions. It's the only one, and the
  part that keeps the nose has a device open from the split. A separation at the burnout or charge of
  the stage's own motor that never lights never comes, and is left out
  ([above](#delays-and-ignition)). Otherwise its reason is *stages HPR Sim can't
  separate as written*. Examples include a separation at or after apogee beside another, one that
  comes before the separation behind it, and a negative delay. Another is a sustainer already
  burnt out at a split that has another separation beside it. So is one at the ignition of a motor
  that never lights. A separation at launch is another.
  A separation timed after launch but before the rocket leaves the rod is read, but HPR
  Sim's flight ends with an error when it comes
  ([#231](https://github.com/nrdptel/fusionspace-eridanus/issues/231)).
- No stored simulation of the design flies on aerodynamic tables. OpenRocket 26.xx lets a
  simulation fly on tables of the whole rocket's drag, or of its normal force, pitch moment and
  center of pressure, by Mach number and optionally angle of attack. They are loaded from CSV
  files, in place of the aerodynamics it works out from the parts
  ([its user guide](https://openrocket.readthedocs.io/en/latest/user_guide/advanced_flight_simulation.html),
  *Aerodynamic lookup tables*). It saves them in the simulation's `<conditions>`, as
  `<draglookup>` and `<stabilitylookup>`, as the probe record
  [`openrocket-edge-probes.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/openrocket-edge-probes.json)
  shows. A design saved with such a table is a rocket whose aerodynamics its parts don't give,
  and HPR Sim doesn't fly tables yet. So none of its configurations flies, and `--motor` is
  refused too. The message names the simulation and the table: remove the tables from the
  simulation's options in OpenRocket and save the design again to fly HPR Sim's model of the
  parts. The tables are kept with the design. Before
  [issue #879](https://github.com/nrdptel/fusionspace-eridanus/issues/879) was fixed, no code of
  HPR Sim's read those tags, so `hpr sim` flew such a design's parts with its tables unread.

Every other configuration is still read, whole, with the first reason it can't be flown. The
motors' reasons are checked first, each across every motor, then the two about the whole rocket,
and last whether a stored simulation flies on aerodynamic tables.

This is the doctest on
[`hpr_io::ork::design`](../api/hpr_io/ork/fn.design.html), which CI runs. The Estes F15 has no
curve in the file, so it comes from the bundled catalog: 49.6 N·s over 3.45 s, as ThrustCurve.org
lists it. The rocket assembles with it. `assemble` takes the configuration's `configid`; its name
is for display, and may be one of OpenRocket's templates, such as `[{motors}]`.

```rust
let read = hpr_io::ork::read(xml)?;
let design = hpr_io::ork::design(&read.value).value;

// The F15 has no curve in this file, so it comes from the bundled catalog...
let motor = &design.motors.configurations[0].motors[0];
assert!(matches!(motor.curve, hpr_io::ork::Curve::Catalog { .. }));
assert_eq!(motor.delay, Some(hpr_motor::Delay::Seconds(4.0)));
let impulse_ns = motor.curve.motor().expect("a curve").curve().total_impulse_ns();
assert!((impulse_ns - 49.61).abs() < 0.01, "{impulse_ns}");

// ...and it ignites at launch, so the configuration is one the rocket flies.
let assembly = design.rocket.assemble("c1")?;
assert_eq!(assembly.motors[0].mount, "body");
```

#### How many configurations `hpr sim` flies

**In short.** `hpr sim` flies 116 of the survey's 170 motor configurations as saved, offline
after one fetch, and 45 more with `--accept-design-errors`; 9 are refused. These are counts, not
accuracy. A configuration counted as flying is one `hpr sim` accepts and flies to the ground. How
close each flight comes to OpenRocket's is
[HPR Sim's flights against OpenRocket's](#the-simulators-flights-against-openrockets).

The survey is every `.ork` that [Checked against real files](#checked-against-real-files) reads.
That is the design library under `refs/`, which is other people's designs and not in the
repository, and the 17 examples inside OpenRocket 24.12's jar. A *motor configuration* is one set
of motors to fly a design with ([above](#motors-and-their-configurations)). A file found in two
places is counted in each.

These counts of the same 170 differ by where the thrust curves come from. `hpr sim` also
refuses a design its checks find an error in, unless given `--accept-design-errors`:

| Curves from | Configurations that fly | Counted by |
|---|---:|---|
| The file and HPR Sim's bundled catalog alone | 154 | `cargo xtask ork` |
| Those, and ThrustCurve.org's, as `hpr sim` fetches them | 116 | `cargo xtask ork-cli` |
| Those, flown with `--accept-design-errors` | 161 | `cargo xtask ork-cli` (116 + 45) |
| Those, and OpenRocket's own motor database | 161 | `cargo xtask ork` |

HPR Sim doesn't ship OpenRocket's database, so 116 is what a user of `hpr sim` gets, and 45 more fly
with `--accept-design-errors`. The 161 is the
validation survey's count ([Motors in the reference library](#motors-in-the-reference-library)).

The 116 come from [the committed report][ork-cli-report], which `cargo xtask ork-cli` writes
([the CLI's corpus count](../decisions-and-roadmap.md#m4-5j)). It runs each configuration
through the same function the `hpr` command runs, as `hpr sim --json --offline --config ID FILE`.
A first pass with the network caches every curve `hpr sim` fetches
([Where the thrust curve comes from](#where-the-thrust-curve-comes-from)), and the counts are
taken offline after it.

A configuration refused as saved is flown again with `--accept-design-errors`. The 45 that fly
then were refused only because the design's own [checks](../physics/design.md#checks) found an
error. An example is a ring, tube or shoulder wider than the tube it sits in. Twenty of the 45 were
refused once shoulders were checked ([issue #1273](https://github.com/nrdptel/fusionspace-eridanus/issues/1273)):
in each, a shoulder is wider than the bore of the tube it fits into, past the fit tolerance. Their flights list those
errors in their notes ([The command line](../cli.md)).

Of OpenRocket's 56 example configurations, 49 fly as saved, 5 more with `--accept-design-errors`,
and 2 are refused. *Deployable payload*'s five fly only with `--accept-design-errors`. Its nose
cone's shoulder is drawn 23 mm (0.91 in) across in the 21 mm (0.83 in) bore of the tube behind it,
past the fit tolerance, so it can't go in as drawn. Its payload and its parachute are drawn 25 mm
(0.98 in) across in that bore, too, which only warns. But a packed
part's width sets only its own inertia
([a packed part wider than its bore](../physics/design.md#a-packed-part-wider-than-its-bore),
[the milestone on such a part](../decisions-and-roadmap.md#m4-5l)). *Parallel booster staging*'s two
fly since [the parallel-stage milestone](../decisions-and-roadmap.md#m4-5m) read its boosters
([Parallel stages](#parallel-stages)). *Pods-\-powered with recovery deployment*'s first flies since
[the first-burnout milestone](../decisions-and-roadmap.md#m4-5n) read its booster's burnout as its
first motor's ([Delays and ignition](#delays-and-ignition)). The 2 refused are *Simulation
extensions* and *Simulation scripting*, for a hybrid motor: HPR Sim flies commercial solid motors
only until release 1.0.

Two of the library's refusals are motors with no curve whose file records no
[digest](#motors-in-the-reference-library), OpenRocket's fingerprint of the curve. `hpr sim`
supplies a fetched curve only by its digest, so it fetches none for them. The report gives every
reason's count.

Counting again needs the private library under `refs/` and, once, the network. Run it after any
change to the reader or to `hpr sim`:

```sh
cargo xtask ork-cli --fetch   # once, with the network: fills the motor cache
cargo xtask ork-cli           # offline: writes validation/reports/ork-cli-flights.{json,md}
cargo xtask ork-cli --check   # fails unless the committed report is still what hpr sim flies
```

[ork-cli-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/ork-cli-flights.md

#### Motors in the reference library

**In short.** Most designs in the reference library don't carry their motors' curves. They name each
curve by its digest, OpenRocket's fingerprint (a hash) of the curve's data. OpenRocket finds
the curve in the motor database that ships inside its program. The validation survey supplies that
database to HPR Sim, so 161 of the 170 configurations fly instead of 154. Every curve involved matches
OpenRocket's total impulse, and in every configuration HPR Sim flies with a supplied curve,
OpenRocket places that curve too. What still differs is where the motor's weight sits (below).

How it works:

- An oracle, `validation/oracles/openrocket/motor_database.py`, records OpenRocket 24.12's own
  database: 1,452 motors.
- `cargo xtask ork` hands each solid motor's curve to the reader for its digest, through
  [`design_with`](../api/hpr_io/ork/fn.design_with.html) and `SuppliedCurves`. A curve the file
  embeds still comes first, and HPR Sim's bundled catalog last.
- A supplied curve is never matched by name. In the database, 286 manufacturer-and-designation
  pairs have more than one curve.
- The database's curves come from ThrustCurve.org by way of OpenRocket, and OpenRocket publishes no
  terms for reusing them ([ADR-067](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0067-curves-come-from-openrockets-own-database-by.md),
  the decision on OpenRocket's curves); the curves embedded in the designs
  belong to their owners. So the record stays on the machine that ran it, and only counts are
  published here. ThrustCurve.org itself grants no license for its records and reserves copyright.

To repeat the survey you need the private design library under `refs/`, which most readers won't
have. You also need Java 17 and the OpenRocket jar (`cargo xtask refs fetch`), as for the
[mass comparison](../physics/mass.md#checked-against-openrocket). Then, from the repository root:

```sh
refs/venv/bin/python validation/oracles/openrocket/motor_database.py \
    corpus-out/openrocket-motors.json refs --jar
cargo xtask ork
```

`cargo xtask ork`, over the 72 designs, with that record, on October 5, 2026, after
[the milestone that read a stage's first burnout](../decisions-and-roadmap.md#m4-5n). The counts
are of **motors**, one per mount per configuration:

| motors | count |
|---|---|
| read into their configurations | 208: 138 single-use, 65 reloads, 3 hybrids, and 2 not written, read like the rest |
| left out, in parts not read yet | 0; 2, both in parallel stages, before they were read ([Parallel stages](#parallel-stages)), and 6 before pods were read ([Pods](#pods)) |
| thrust curve from the file itself | 4 |
| thrust curve from OpenRocket's database, by digest | 178 |
| thrust curve from the bundled catalog | 1 |
| no curve | 25: 3 hybrids, and 22 with no curve in any of the three places |
| ejection delays | 132 in seconds, 21 at 0 s, 53 plugged (`none`), 2 not written |

And of **configurations**, over 80 motor mounts in 63 designs (none named only by a mount):

| configurations | count |
|---|---|
| declared | 170 |
| the rocket flies | 145, in 41 designs, and all 145 assemble |
| left out, by the first reason the reader finds | 24 a motor with no curve, 1 stages HPR Sim can't separate as written, and none now a motor HPR Sim can't light as written (1 before [M4.5n](../decisions-and-roadmap.md#m4-5n) read a stage's first burnout); before parallel stages were read, 2 more for a motor in a part not read and 2 for an airframe not read exactly as written |

On September 28, 2026, after [the milestone that read tube fins sized from the
body](../decisions-and-roadmap.md#m2-2e8), 109 flew in 30 designs. Another 15 were held back as an
airframe not read exactly as written, and 19 as stages HPR Sim can't separate as written. On
September 25, 2026, before pods, the old override flag, fillets, the bore inside a nose cone and tube fins
were read, 93 flew in 23 designs. Another 30 were held back as an airframe not read exactly as
written.

**What the database changed.** On that date, with the bundled catalog of 32 motors alone, 166
configurations were held back for want of a curve, and 4 flew. The table follows those 166. A configuration that now has its
curves can still be held back for another reason, so these counts differ from the table above:

| what became of the 166 | configurations |
|---|--:|
| fly | 141 |
| held back for another reason: stages HPR Sim can't separate as written | 1 |
| still no curve: the motor records no digest, and the bundled catalog lacks it | 20 |
| still no curve: a hybrid | 3 |
| still no curve: a digest the database lacks | 1 |

> **How far to trust it.** The curves are copied, from the designs' own files or from OpenRocket's
> motor database. Total impulse is within 0.1% of OpenRocket's on every curve, all to the last bit.
> Only the 3 curves the designs embed are independent checks; for the 1,288 solid database curves
> the check proves the hand-off. Where the weight sits differs from OpenRocket's, which matters to
> stability margin and roll.

- **Total impulse** is within 0.1% of OpenRocket's on every curve, and the survey fails otherwise.
  All of them agree to the last bit. The two checks differ in strength:
  - The 3 curves the designs embed are real checks. HPR Sim parses each file itself, as for the
    [bundled curves](../physics/motor.md#validation).
  - For the 1,288 solid database curves, both codes integrate the same samples, which OpenRocket
    has already parsed. That check proves the hand-off, not two independent readings.
- **The curve OpenRocket flies.** The oracle opens each design in OpenRocket with the database
  loaded, and records the digests of the motors it places in each configuration. The survey fails
  unless, in every configuration HPR Sim flies with a supplied curve, OpenRocket places each
  supplied curve too. It does in all 142 such configurations (177 motors), and OpenRocket opens
  every design they are in, as the survey prints.
- **What the survey doesn't supply:**
  - the 164 hybrid motors;
  - 6 digests that are each shared by two motors whose data differ (samples, case or masses), in
    OpenRocket 24.12's database;
  - one motor whose propellant mass gives an [effective exhaust velocity](../glossary.md#effective-exhaust-velocity)
    of 10.1 km/s, which HPR Sim refuses as impossible.
  - Other masses are taken as OpenRocket holds them, including some that are physically unlikely.
- **Where the weight sits differs.** HPR Sim builds every motor from its envelope. The center of
  mass sits at mid-case, and the dry case is a thin tube. OpenRocket gives each database motor a
  fixed center of mass of its own, and treats the motor as a solid cylinder for inertia. The 1,288
  solid motors are 1,221 digests once the 54 repeats, the 12 motors sharing 6 digests and the
  refused one are set aside. For 163 of those 1,221, OpenRocket's center of mass is more than 1 mm
  (0.039 in) from mid-case. Among the 55 distinct supplied motors the designs fly, 6 are, by up to
  6.5 mm (0.26 in). This matters to stability margin and roll, and
  [the milestone that flies these designs against OpenRocket](../decisions-and-roadmap.md#m2-2d)
  will meet it when it flies them.

How this was decided, and the counts in full, is in [the decision on OpenRocket's own database][adr-067].
The reading order for curves is in [the decision on which motors a `.ork` flies][adr-055].

[adr-067]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0067-curves-come-from-openrockets-own-database-by.md
[adr-055]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0055-m3-1c-split-and-the-motors-a-ork-flies-its-own.md

### When parachutes open and stages separate

**In short.** HPR Sim reads when each parachute and streamer opens, with the drag coefficient it
states, and when each stage separates, in every configuration. Since
[the milestone that flew a `.ork`'s recovery](../decisions-and-roadmap.md#m4-5a), parachutes and
streamers fly as HPR Sim's own [recovery devices](../physics/recovery.md). They fly the way
OpenRocket flies them ([flown as OpenRocket flies them](#flown-as-openrocket-flies-them)). Since
[the milestone that flew `.ork` staging against OpenRocket](../decisions-and-roadmap.md#m1-9c), a
configuration's powered separation is flown. That is one whose time is known before the flight.
At that time a motor ahead of it is still burning or yet to light, and none behind it is. It drops the
booster and flies the sustainer on. Since
[the milestone for a stage's first burnout](../decisions-and-roadmap.md#m4-5n), one at its own
stage's first burnout may also drop the stage's other motors still burning. OpenRocket does the
same.
Since [the several-separations milestone](../decisions-and-roadmap.md#m4-5g2), a configuration's
several powered separations are flown in turn, from the tail forward. A separation at apogee or
on the way down is part of the descent. It is left out, and the configuration flies whole, even
when a sustainer sits ahead of it. That assumes every motor is spent by apogee, which the report's
tool checks of every flight. An earlier separation with nothing ahead of it left to burn is
flown on two conditions: it's the only one, and the part that keeps the nose has a device open from the
split
([which configurations the rocket flies](#which-configurations-the-rocket-flies)). Every device
and stage in the reference library is read. The separations of its 2 parallel stages are read since
[the parallel-stage milestone](../decisions-and-roadmap.md#m4-5m)
([Parallel stages](#parallel-stages)), and the 2 parachutes inside pods since [Pods](#pods) are.

A **deployment** is an event, a height for the event that needs one, and a delay after it. A
parachute or streamer states its own, and a configuration may change any of the three:

- `<deployevent>ejection</deployevent>`, `<deployaltitude>200.0</deployaltitude>` (meters) and
  `<deploydelay>0.0</deploydelay>` (seconds) are the device's own.
- `<deploymentconfiguration configid="…">` changes them for one configuration. Whichever of the
  three it leaves out, HPR Sim keeps the device's own, as it does for a motor's ignition. That is
  HPR Sim's reading: OpenRocket was not probed on a file that leaves one out.

A stage's **separation** is written the same way, with `<separationevent>`,
`<separationaltitude>`, `<separationdelay>` and `<separationconfiguration configid="…">`. The stage
that states it is the one that drops away: OpenRocket's labels (below) speak of the "current
stage" and the "upper stage".

#### What the words mean

OpenRocket's documentation lists none of these words. The committed probe
`validation/oracles/openrocket/events.py` runs OpenRocket 24.12 and sets every value of each event
through the program's public setters. It saves the design and records the word written and the
label OpenRocket shows. Its results are in `validation/fixtures/ork/openrocket-events.json`, and the test
`hpr_io::ork::tests::every_event_word_openrocket_writes_is_read` holds HPR Sim's reader to every
word.

| deploy word | OpenRocket's label |
|---|---|
| `launch` | "Launch (plus NN seconds)" |
| `ejection` | "First ejection charge of this stage" |
| `apogee` | "Apogee" |
| `altitude` | "Specific altitude during descent" |
| `lowerstageseparation` | "Lower stage separation" |
| `never` | "Never" |

| separation word | OpenRocket's label |
|---|---|
| `launch` | "Launch" |
| `ignition`, `burnout`, `ejection` | "Current stage motor ignition", "… burnout", "Current stage ejection charge" |
| `upperignition` | "Upper stage motor ignition" |
| `altitudeascending`, `apogee`, `altitudedescending` | "Specific altitude during ascent", "Apogee", "Specific altitude during descent" |
| `never` | "Never" |

The same probe measures three things the words do not say:

- **A deploy height is above the ground**, meaning the launch site: OpenRocket has no terrain. The
  probe flies in calm air with a fixed seed, so it writes the same numbers every run. The pad
  stood 1,000 m (3,281 ft) above sea level. A parachute set to `altitude` 30 m (98 ft) opened at
  29.9 m (98 ft) above the ground. That is 1,029.9 m (3,379 ft) above the sea. A height read above the sea
  would never have been reached.
- **Set above apogee, it did not open.** Set to 100 m (328 ft), on a flight whose apogee was 51.7 m
  (170 ft), the parachute never opened. The flight reached the ground. That is one run of one design, not a
  rule OpenRocket states. HPR Sim's own altitude trigger opens at apogee instead
  ([Recovery](../physics/recovery.md#triggers-lag-and-release)), so the two differ here. HPR Sim
  keeps its own rule for a `.ork` too, and `hpr sim`'s notes say when it applies, with what
  altimeters do then where their makers say
  ([a height above the apogee](../physics/recovery.md#from-an-openrocket-file)).
- **`<cd>auto</cd>`** is reported as 0.8 for a parachute, on the canopy's area. OpenRocket's
  [technical documentation][techdoc] gives 0.8 as the default (section 4.2.5), and the probe reads
  it back. For a streamer it is worked out from the strip's length and material, on the strip's
  area (appendix C, equations C.4 and C.5). The values are 0.089, 0.060 and 0.050 for strips 0.5,
  1.0 and 1.5 m (4.9 ft) long. They are for a material of 67 g/m², which the three values imply by
  equation C.5. The documentation puts that estimate's accuracy at about 20%. One
  user's report ([issue #2031](https://github.com/openrocket/openrocket/issues/2031)) finds a
  2.5 by 44&nbsp;in streamer's 0.06 far too small. HPR Sim keeps the `auto` or the stated number as the
  file wrote it.

#### Flown as OpenRocket flies them

**A configuration's parachutes and streamers fly as OpenRocket flies them. They land at
OpenRocket's speed to within 0.03% on 50 of its 53 example flights, and within 0.2% on all 53.**
[`hpr::ork::recovery`](../api/hpr/ork/fn.recovery.html) turns each one into a flight device, and
[`hpr sim`](../cli.md#hpr-sim) flies them through it, so its numbers are the library's. This is
checked against OpenRocket alone, not against a real flight. [Recovery](../physics/recovery.md#from-an-openrocket-file)
has the model and the full results. The reasoning is in
[the decision record on flying a `.ork`'s recovery][adr-153].

- **How.** The drag is the file's $C_D$, or OpenRocket's own for `auto`: 0.8 on a parachute's
  canopy, and appendix C's estimate for a streamer. Each device opens fully at once, the file's
  delay after its event. The descent is a point mass under the open devices' drag alone, as
  in OpenRocket. `apogee`, `altitude`, `ejection` and `launch` fly; `never`, and `ejection` on a
  plugged motor, open nothing.
- **How close.** The landing speed of all 53 is +0.00% to +0.12% off OpenRocket's. The flight time is
  −5.14% to +2.90% off on 52 of them. 41 meet every target set before measuring. Nine more miss
  only on a deployment's time, which the climb's own apogee gap and OpenRocket's time step explain. Three miss outright:
  - On the *Dual parachute deployment* example with a G64W, the main opens 0.26 s from OpenRocket's time once those
    two are taken out.
  - On the three-stage example with C6 motors, the flight time is 5.14% under OpenRocket's, just over the 5%
    target, on an apogee 5.39% below OpenRocket's.
  - On *Pods-\-powered with recovery deployment*, `[C6-7; B6-0]`, the flight time is 65.02% over
    OpenRocket's, on an apogee 53.82% above it ([why](#flights-openrocket-aborted)).

  Every flight is in
  [the report's descents](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#descents).
- **The limits.** A device inside a part HPR Sim doesn't read and an unknown event are refused. The
  flight falls on its airframe alone, with the reason in its notes. In a stage where
  no motor lights, a device set to open at its stage's ejection charge never opens. OpenRocket does
  the same ([the powered pods example](../decisions-and-roadmap.md#m4-5i);
  [the pods-powered decision][adr-168]).
  One set to open at `lowerstageseparation` opens at a split with nothing left to burn,
  and is refused otherwise. A device set above the apogee opens
  at apogee, where OpenRocket's one probed run never opened it. HPR Sim counts a height from the
  ground, OpenRocket from where the center of mass starts on the pad.
- **A stage that separates under power.** [`hpr::ork::separated_recovery`](../api/hpr/ork/fn.separated_recovery.html)
  puts each device on the part its stage is in. The booster tumbles from the split until its first
  own device opens, and a sustainer with no device tumbles from its apogee. The sustainer's descent
  is held to the same targets. On the *Two stage high power rocket*'s two configurations, its
  landing speed is +0.00% off OpenRocket's and its flight time −1.02% and −1.30%. Both
  meet them once sized. Their mains open 1.95 s and 2.56 s early, on apogees 3.87% and 2.92% low. OpenRocket's
  record keeps only the sustainer's branch, so the booster's descent is not compared
  ([the decision on powered separation in `hpr sim`][adr-159]).

[adr-153]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0153-a-orks-recovery-flown-as-openrocket-flies-it.md
[adr-155]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0155-design-checks-that-match-reality.md
[adr-159]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0159-a-powered-separation-in-hpr-sim.md

#### Recovery in the reference library

`cargo xtask ork`, over the 72 designs, on October 5, 2026, after
[the milestone that read parallel stages](../decisions-and-roadmap.md#m4-5m):

| quantity | count |
|---|---|
| parachutes and streamers read | 136: 134 parachutes, 2 streamers; 134 before parallel stages were read |
| left out, inside pod sets HPR Sim did not read then | 2; since pods are read ([Pods](#pods)), none |
| drag coefficient | 79 `auto`, 57 stated |
| deploy event | 79 `ejection`, 32 `apogee`, 18 `altitude`, 6 `lowerstageseparation`, 1 `never` |
| devices a configuration changes | 11, with 25 changes in all |
| stages that state a separation | 20 of 92: 14 `ejection`, 4 `upperignition`, 2 `burnout`; 15 changes per configuration |
| separations left out, in parallel stages HPR Sim does not read | 0; 2 before parallel stages were read ([Parallel stages](#parallel-stages)) |

How this was decided is in [the decision on reading a design's recovery and separation][adr-056].

[adr-056]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0056-a-ork-designs-recovery-and-separation-read-as.md

## What OpenRocket last did: stored simulations

**In short.** A `.ork` keeps the simulations OpenRocket last ran on the design, and HPR Sim reads
them back. It reads the launch conditions each was flown in, the ten summary figures, and each
stage's time series with its events. Reading a result is not the same as validating it. HPR Sim
applies a **reference gate**, a screen deciding whether stored data may be used as a reference datum
([the stored-results milestone](../decisions-and-roadmap.md#m2-2b5)). The gate checks current
status, two known OpenRocket provenance markers, plausible stored values, and internally consistent
series data. It does not re-run OpenRocket or compare the stored flight with a fresh HPR Sim or
OpenRocket flight. An eligible stored run may still disagree with that later comparison. Every
parseable result stays visible, including results that fail the screen.

The reference screen and HPR Sim's reproduction screen answer different questions. The first asks
whether stored data is suitable as a reference datum. The second asks whether HPR Sim can reproduce
the named design and motor configuration. A complete OpenRocket result can pass the first and fail
the second when its motor curve is absent or its airframe is reduced. A later flight-comparison gate
must report both screens rather than treating either one as a physics validation.


A stored simulation has three parts:

- **`<conditions>`**: the launch rod, the wind, the launch site, the atmosphere and the time step.
- **The summary**: ten figures on `<flightdata>`, such as `maxaltitude` and `optimumdelay`.
- **The time series**: a `<databranch>` per stage. Its `types` name its columns: `Time`,
  `Altitude` and the rest, 58 in the files OpenRocket 24.12 writes (other versions differ). Its
  `<datapoint>` rows give a value for each. Beside the rows are the flight's `<event>`s (`launch`,
  `apogee`, `recoverydevicedeployment` and so on) and any `<warning>` OpenRocket stored.

### What the numbers mean

The file-format page gives units only for the multilevel wind (meters, m/s and radians). Its
own example writes a launch rod's direction as `90.0` and a wind's as `1.5707963267948966`. Here
**SI** means the International System of Units. Lengths are meters, times seconds, speeds meters
per second, pressures pascals and angles radians unless the table says otherwise. A **denominator**
is the count of runs used to calculate a reference statistic. The
committed probe `validation/oracles/openrocket/conditions.py` runs OpenRocket 24.12, sets the
conditions through its public setters, saves, loads them again and flies them. Its results are in
`validation/fixtures/ork/openrocket-conditions.json`, and the test
`hpr_io::ork::tests::wind_direction_is_not_rod_direction` holds HPR Sim's reader to them.

| the file says | it means | HPR Sim's setting |
|---|---|---|
| `<launchrodangle>5.0</launchrodangle>` | the rod tilts 5 degrees from vertical | `rod_angle_rad`, 0.0873 |
| `<launchroddirection>45.0</launchroddirection>` | toward a compass bearing of 45 degrees, clockwise from north | `rod_direction_rad`, 0.785 |
| `<winddirection>0.5</winddirection>` | the wind blows **from** a bearing of 0.5 radians, about 29 degrees | `wind_from_rad`, 0.5 |
| `<windturbulence>0.1</windturbulence>` | turbulence intensity: the wind speed's standard deviation over its mean | `wind_turbulence`, 0.1 |
| `<atmosphere model="extendedisa">` with `<basetemperature>` and `<basepressure>` | the standard atmosphere from a temperature (K) and pressure (Pa) at the launch site | `Atmosphere::Extended` |

Here `ISA` means International Standard Atmosphere, the reference atmosphere; `K` means kelvin,
`Pa` pascal and `rad` radian. The probe also flies the example, in three ways that settle what the
directions mean:

- **The rod's direction is a compass bearing.** In calm air, a rod tilted 10 degrees toward
  bearing 0 (north) lands the rocket 21.3 m (70 ft) north. Tilted toward 90 (east), it lands the
  rocket 21.3 m (70 ft) east. In both, the example's own wind setting stays at 90 degrees.
  OpenRocket's preferences page still calls the direction relative to the wind, but the program
  does not treat it so.
- **The wind's direction is where it blows from.** From a vertical rod, a steady 5 m/s (16 ft/s)
  wind from bearing 90 (east) lands the rocket 48.4 m (159 ft) west. The same wind from bearing 0
  lands it 48.4 m (159 ft) south.
- **`<launchintowind>` rewrites the rod.** With it true, OpenRocket overwrites the rod's direction
  with the wind's bearing, in degrees. For example, a wind from 0.5 radians is written as a rod direction of
  28.648.

All of this is measured on OpenRocket 24.12. A file written by a much older version may have meant
the rod's direction otherwise, which is not measured.

The rod's direction and the wind's are different numbers in different units.
[Loft][loft] read the wind's direction from `launchroddirection`
([L64](../decisions-and-roadmap.md#l64)). HPR Sim reads each from its own tag.

The probe saves a flight and compares one stored row with the same quantities as OpenRocket held.
It does so in eight columns: time, altitude, vertical velocity, two angles, latitude, air
temperature and air pressure. These are **SI** (the International System of Units). Lengths are in
meters, times in seconds, pressures in pascals and speeds in meters per second. Angles are in
radians and latitude in degrees. Values are rounded when stored, to three decimal places (287.857
K, 0.218 rad), so a small quantity keeps few digits. A large one is rounded to four significant
figures (100,796.6 Pa is stored as 100,800). `NaN` means “not a number”. OpenRocket did not compute
that quantity at that step. HPR Sim stores it as Rust's `None` value, meaning no numeric value is
available. A design with stored results therefore survives being saved as JSON and read back.

This is from the test [`stored_results_are_read_back`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-io/src/ork/tests.rs#L4119): a stored run reads back through `design.simulations`, and a column comes out by its name.

[`hpr_io::ork::StoredSimulation::reference_exclusion`](https://hpr.fusionspace.co/api/hpr_io/ork/simulations/struct.StoredSimulation.html#method.reference_exclusion) then classifies the stored run without
altering it. An explicitly `uptodate` run must name both `RK4Simulator` and `BarrowmanCalculator`,
the simulator and aerodynamic calculator markers shown in the public file specification's
Simulation Data example. These strings identify recorded provenance, not the complete OpenRocket
version, settings or design. The run must have finite, non-negative values, positive altitude, speed
and time to apogee, and no contradiction between its summary and time series. A missing summary or
flightdata, a backwards time series, or a time-series altitude materially different from the stored
apogee is excluded with a stable reason. The comparison allows `max(0.1% of the stored apogee,
1 mm)` for stored-value rounding. It is a data-integrity policy, not an accuracy claim about the
flight model. For example, with a 100 m (328 ft) stored apogee, 100.05 m (328.2 ft) passes this
screen and 100.2 m (329 ft) fails it. The
[comparison test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-validate/src/openrocket.rs#L361)
pins the two-sided allowance and its boundary.

For this screen, HPR Sim treats the first branch with an apogee event in file order as the summary
branch. The
[selection test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-validate/src/openrocket.rs#L326)
exercises that implementation policy. The rule has not been independently validated against
multi-stage OpenRocket output. A single altitude-bearing branch is checked even when its apogee
event is missing. Multiple branches without an apogee event are uninspectable because their summary
branch cannot be identified. Times in rows and events must be finite, non-negative and ordered.
When the summary is present, no row's time may exceed the stored flight time by more than the 1 ms
allowance for stored precision. No event's may exceed it at all. The first apogee event must also agree within 1 ms with `timetoapogee`. Fatal
events (such as `SIM_ABORT`, with case, underscore and hyphen variants normalized) are excluded.
A run flown on [aerodynamic tables](#which-configurations-the-rocket-flies) is excluded with its
own reason, `aerodynamic-tables`: its numbers are the tables', not the parts'.
There is no arbitrary minimum apogee: a small but self-consistent flight is not rejected merely for
being small.

`Design::reproduction_exclusion` is a second, stricter screen. It excludes reduced designs, missing
or unknown configurations, configurations HPR Sim cannot assemble, and configurations left out while
reading the design. These reasons describe HPR Sim's current ability to reproduce the design, not
the stored result's provenance or physical correctness.

### What the summary words mean

Each of the ten summary figures on `<flightdata>` (the *summary words*, such as `maxvelocity`) has
a meaning in OpenRocket 24.12. The meanings here are measured on flights OpenRocket ran itself.
HPR Sim's own flights of the same configurations are compared with them in the next
section, [HPR Sim's flights against OpenRocket's](#the-simulators-flights-against-openrockets).

A word names a quantity, but not how it was taken. `deploymentvelocity` could be the speed at the
first parachute or at the last. `timetoapogee` could be the apogee event's time or the time of the
highest stored step. Another tool, or another OpenRocket version, can use the same word for a
different quantity ([Loft lesson](../glossary.md#loft-lesson) [L80](../decisions-and-roadmap.md#l80)).
So HPR Sim will compare a stored value only through a written definition for the version that wrote
it. **Only OpenRocket 24.12's are measured.** A file's writer is its root `creator` attribute
(`OpenRocket 24.12`). For any other version, every summary value is withheld, not compared.

**How they were measured.** The [oracle](../glossary.md#oracle) script
[`flights.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/flights.py)
runs the OpenRocket 24.12 program file (its jar). It flies every motor configuration of the public
designs: the 17 examples inside the jar and the seven Loft demos. Each flight uses the design's
first stored launch conditions, in calm air (no wind, no turbulence). Of the demos, only one has a
motor OpenRocket finds, and `demo-quirks.ork` does not open. That leaves 18 designs with 57 motor
configurations between them, so 57 runs. OpenRocket aborted one of them, *Pods-\-powered with
recovery deployment* `[C6-7; 2× A3-4, B6-0]`, at 1.81 s and 85 m (279 ft) up ("Stage began to
tumble under thrust"). The brackets list its motors by stage, sustainer first. The stages are
separated by `;`: a C6-7 in the sustainer, two A3-4s and a B6-0 in the booster. Its figures are where the run stopped, not a
flight's, so it is not a reference, which leaves 56 complete flights. The record,
`validation/fixtures/ork/openrocket-flights.json`, keeps each word beside the quantities of
OpenRocket's own time series (its stored steps) that the word could mean. The test
[`stored_metric_definitions_are_per_tool_and_version`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-validate/src/tests.rs)
holds each defined word to its quantity on all 56, to 1 part in $10^9$. Nine of the ten words are
defined; the tenth, `optimumdelay`, is withheld, with the flights that rule out its two obvious
readings.

| word | OpenRocket 24.12 means | shown by the record |
|---|---|---|
| `maxaltitude` | the largest altitude above the launch site | 56 of 56 |
| `maxvelocity` | the largest total speed (not the vertical speed) | 56 of 56 |
| `maxmach` | the largest Mach number | 56 of 56 |
| `timetoapogee` | the time of the highest stored step | 56 of 56; the apogee event's time differs on 13 |
| `flighttime` | the time of ground hit, the last step | 56 of 56 |
| `launchrodvelocity` | the total speed at the first step past the rod's length | 56 of 56; 0.06% to 7.50% above the speed at the rod's end, placed by interpolating linearly in height |
| `deploymentvelocity` | the total speed at the **last** deployment, interpolated between the steps either side | 56 of 56; 53 deployments fall between steps, and on 17 flights the first deployment's speed differs |
| `groundhitvelocity` | the total speed at ground hit, the last step | 56 of 56 |
| `maxacceleration` | the largest total acceleration before the first deployment | 56 of 56; over the whole flight it differs on 15, whose largest acceleration comes after a deployment |
| `optimumdelay` | **not measured**: withheld | on 15 flights it is not the time of apogee less the time of the last burnout, nor that of the same flight flown again with nothing deployed |
| (no word) stability margin | the distance from the center of gravity (CG) aft to the center of pressure (CP), in calibers, at rod clearance | the stability column, 56 of 56 |

The stability margin follows Niskanen's definition ([N09](../physics/aero.md#code-and-sources) p. 12): the
CP's distance behind the [CG](../glossary.md#center-of-gravity-cg), divided by the reference length
and so counted in [calibers](../glossary.md#caliber). OpenRocket's reference length is by
default the largest body diameter, and that is the setting on all 57 runs. The optimum delay is the
best [ejection delay](../glossary.md#ejection-delay). The 15 flights it misses are exactly those on
which a recovery device deploys before apogee. Five others fire an ejection charge before apogee
but deploy only after it, and agree. Flown again with nothing deployed, every one of the 56 gives an
`optimumdelay` equal to its apogee less its last burnout. So an early deployment is what changes the
figure, but how is not known, and the figure is not used.

OpenRocket does not say which point on the rocket its speeds belong to. RocketPy's are the
[center of dry mass](../glossary.md#center-of-dry-mass)'s, and RocketPy's rail exit is where the
rocket's travel equals the rail, found between steps
([ADR-021](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0021-whole-flights-against-rocketpy-what-is-compared.md)).
So RocketPy's and OpenRocket's largest speed and rail-exit speed are kept as different definitions.

**A worked example.** The *Chute release* example with a G40W-7 fires its ejection charge after
apogee and opens its main parachute lower down:

| deployment | time, s | speed, m/s |
|---|--:|---|
| first | 9.301 | 8.305 at the 9.3 s step, 8.329 at 9.3025 s: 8.314 interpolated |
| last | 20.514 | 14.231, on a step |

OpenRocket's `deploymentvelocity` is 14.231 m/s (46.69 ft/s): the last deployment. A comparison
using the first deployment would have set HPR Sim's value against 8.31 m/s (27.3 ft/s) instead. The
interpolation matters too. For the *3D printable nose cone and fins* example with a B6-4, the one
deployment is at 4.861 s. It falls between steps at 4.86 s (0.6575 m/s (2.157 ft/s)) and 4.8625 s
(0.6330 m/s (2.077 ft/s)). OpenRocket reports 0.6477 m/s (2.125 ft/s), the value interpolated at
4.861 s, not either step's.

**An event that never happened has no value.** The record also holds a 58th flight, outside the
57: the *A simple model rocket* example edited so its parachute never opens. It flies to the ground, and OpenRocket writes
`NaN` for `deploymentvelocity`. On every complete flight, a speed taken at an event is `NaN` exactly
when the event is missing. Loft scored such values as 0
([L81](../decisions-and-roadmap.md#l81)). HPR Sim's
[`compare`](https://hpr.fusionspace.co/api/hpr_validate/flight_metrics/fn.compare.html)
never scores them. When neither flight had the event, the metric is withheld. When only one did,
the flights disagree about what happened, and the comparison fails. Every figure of an aborted run
is withheld. The test
[`metric_for_missing_event_is_withheld_not_scored`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-validate/src/tests.rs)
checks all three.

### The simulator's flights against OpenRocket's

HPR Sim's whole flights are compared with OpenRocket 24.12's on the 54 configurations. They are
the configurations of OpenRocket's example designs that HPR Sim can fly, in 15 of the examples.
OpenRocket aborts its own
flight of one of them. The figures below are over the other 53, and that one is checked up to
the abort ([below](#flights-openrocket-aborted)). This is a
[code-to-code comparison](../glossary.md#code-to-code-comparison): agreeing with OpenRocket is not
the same as agreeing with real flights. Use it to judge how closely HPR Sim's flight matches
OpenRocket's on ordinary hobby rockets.

- The [stability margin](../glossary.md#stability-margin) as the rocket leaves the rod agrees
  within 0.02 [calibers](../glossary.md#caliber) on 41 of the 53. HPR Sim's margin here is
  taken with the air along the rocket's axis (the 0° plane), as OpenRocket's is, not in HPR Sim's
  weakest plane. On `[C6-7; B6-0]` of *Pods-\-powered with recovery deployment* it is +3.74
  calibers along the axis. There `hpr sim` prints a least margin of −4.21 calibers in the weakest
  plane, and [a low end](../physics/aero.md#a-fin-set-behind-another) of −6.46. The *Tube fin rocket*'s margin
  is 1.08 calibers short of OpenRocket's. The two codes' tube fins differ
  ([Tube fins](../physics/aero.md#tube-fins)). The three-stage example's three are 0.039 to 0.058
  calibers below OpenRocket's, about as much as HPR Sim's center of mass sits further aft there. The
  *Pods-\-airframes and winglets* example's five are 0.071 to 0.076 calibers above OpenRocket's, the flattering
  side. HPR Sim's center of pressure sits 2.6 mm (0.10 in) aft of OpenRocket's there
  ([#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325), fin-fin interference;
  [#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326), a kinked fin's center of pressure). The
  *Pods-\-powered with recovery deployment* example's three are 0.070 calibers above OpenRocket's, the same side.
  HPR Sim's center of pressure sits 2.4 mm (0.094 in) aft of OpenRocket's there, a gap not yet traced.
- *Pods-\-airframes and winglets* flies since the milestone that
  [reads its cockpit fin on the nose cone](../decisions-and-roadmap.md#m4-5g4)
  ([Fins on a nose cone or a transition](#fins-on-a-nose-cone-or-a-transition)). Its five apogees
  are 1.08% to 2.83% below OpenRocket's, and its margin is 0.07 calibers high.
- *Pods-\-powered with recovery deployment* flies since
  [the milestone for its rail buttons' screw heads and pod sets](../decisions-and-roadmap.md#m4-5i).
  That milestone weighs the screw heads and flies the motors in two pod sets
  ([the decision][adr-168]). Its first configuration, `[C6-7; 2× A3-4, B6-0]`, flies since
  [the milestone for a stage's first burnout](../decisions-and-roadmap.md#m4-5n). It is checked up
  to OpenRocket's abort ([below](#flights-openrocket-aborted)). Its sustainer alone, `[C6-5; None]`,
  reads 1.97% low, and its booster alone with its two pod motors, `[None; 2× A10-3, B6-4]`, 3.57%
  low. On the booster-alone flight the two pod parachutes open at launch + 5.35 s in both programs.
  Its landing speed is +0.00% off OpenRocket's and its flight time −2.68%, and both descents meet
  their targets ([the decision][adr-153]). Its staged flight, `[C6-7; B6-0]`, is the apogee furthest
  off, 53.82% high, and one of the seven
  more than 5% off (below). The file flies in `hpr sim` as saved. The centering rings on the
  booster's 18 mm motor tube wrap it
  ([a ring around its tube](../physics/design.md#wider-than-its-parent)). One fits the booster's
  airframe. The other, in a coupler, reaches 0.76 mm (0.030 in) past the coupler's bore and warns as
  a fit to sand.
- The mass at launch agrees within 0.3% on all 53. The
  [center of mass (CG)](../glossary.md#center-of-gravity-cg) as the rocket leaves the rod agrees
  within 0.02 calibers on all but the three-stage example's three. Those are 0.043 to 0.062
  calibers further aft ([mass and center of mass](../decisions-and-roadmap.md#m2-2e1)). That is
  where OpenRocket's recorded mass falls as if every motor of the booster's type burned from
  launch ([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185)). Whether that
  accounts for the gap is not sized.
- On 37 of the 38 flights with no named cause, HPR Sim's apogee is from 5.39% low to 3.78% high against
  OpenRocket's. 36 of them read low, by 0.47% or more. The one that reads high is the *Tube fin rocket*.
  The 38th is the powered-pods flight, 53.82% high (below).
- On the six *Dual parachute deployment* flights, HPR Sim's apogee is 1.49% to 4.87% low against
  OpenRocket's.
- A two-stage design, a three-stage design, a cluster, an air start and boosters beside the core
  fly. Every flight of each but one is within 5% of OpenRocket's apogee and largest speed, the bar
  [set before measuring](../decisions-and-roadmap.md#m1-9c). The one is the three-stage design on
  C6-7, C6-0 and C6-0 motors, 5.39% low in apogee. Five of their
  apogees are compared with OpenRocket's flight with no parachute, since its parachute opened
  early ([staged, clustered and air-start flights](#staged-clustered-and-air-start-flights),
  below).
- Six probe designs, five with pods and one without, are not counted among the 53. They were written
  for [a pod design against OpenRocket](../decisions-and-roadmap.md#m1-13c2). They peak
  0.49% to 1.32% below OpenRocket's apogee and fly within 0.4% of its largest speed. Their margins
  are within 0.002 calibers ([aerodynamics: Pods](../physics/aero.md#pods)).
- The bar, set for the whole corpus ([OpenRocket comparisons](../decisions-and-roadmap.md#m2-2)),
  is that every apogee more than 5% off has a written cause. Seven apogees are more than 5% off:

  | flight | apogee against OpenRocket's | cause | against OpenRocket's, with the cause taken out |
  |---|---:|---|---:|
  | *3D printable nose cone and fins*, C6-3 | +9.12% | parachute 2.59 s early | −2.89% |
  | *A simple model rocket*, C6-3 | +10.00% | parachute 2.99 s early | −4.38% |
  | *Base drag hack (short-wide)*, D12-3 | +6.66% | parachute 1.80 s early | −0.06% |
  | *Clustered motors*, four C6-3s | +5.56% | parachute 2.59 s early | −4.23% |
  | *Deployable payload*, C6-3 | +10.73% | parachute 2.12 s early | −0.10% |
  | *Three stage low power rocket*, C6-7, C6-0 and C6-0 | −5.39% | none the report can name | n/a |
  | *Pods-\-powered with recovery deployment*, `[C6-7; B6-0]` | +53.82% | none the report can name: turns over in OpenRocket, climbs in HPR Sim | n/a |

  The five early parachutes are sized by OpenRocket flying the flight again with nothing deployed
  ([M2.2e4](../decisions-and-roadmap.md#m2-2e4)). All five are then within 5% of OpenRocket's.

  The three-stage flight has no such check. For other flights HPR Sim can fly again on OpenRocket's
  own drag ([ADR-097][adr-097]). That needs one drag curve for the whole rocket, and a rocket that
  drops stages has none. HPR Sim is also 3.26% heavier than OpenRocket as that rocket leaves the
  rod, where OpenRocket's recorded mass falls too fast
  ([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185)). What that does to the
  apogee is not sized. More on this flight is in
  [Staging](../physics/staging.md#past-the-tolerance).

  The *Tube fin rocket* is no longer among them, at 3.78% high. On OpenRocket's own drag HPR Sim came
  within 0.03%, so its gap is the drag's, though parts of it could cancel.
  Its written breakdown is in [its decision record][adr-099].

  The powered-pods flight, `[C6-7; B6-0]`, is 53.82% high, its largest speed 7.45% low. Its
  sustainer is unstable when the air crosses it edge-on to its two-fin strake set. In OpenRocket's
  record it tumbles at 2.84 s, and the apogee is 153 m (501 ft). The record's calm, vertical flight
  holds the angle of attack at zero until then. Seeded with a 0.5° rod tilt, OpenRocket aborts the
  flight at 1.71 s and 51 m (167 ft) up (a scratch run, not committed).

  HPR Sim's sustainer doesn't turn over. Its fins' force grows faster than the angle
  ([fins at large angles](../physics/aero.md#fins-at-large-angles)). So it settles at an angle to its
  path and climbs on to 235 m (771 ft). With
  the force HPR Sim gave its fins before, it turned over too, and read 38.42% low
  ([the decision][adr-494]).

  No logged flight checks either program here. HPR Sim's answer is the flattering one: a rocket that
  may turn over looks as if it climbs. `hpr sim` still warns that its apogee is not a prediction
  ([below](#flights-openrocket-aborted)). Its descent lands at OpenRocket's speed (+0.00%), but its
  flight time is 65.02% longer.

  Since [#329](https://github.com/nrdptel/fusionspace-eridanus/issues/329), HPR Sim's printed
  margin is the weakest direction's. `hpr sim` prints this configuration's least margin as
  −4.21 calibers, at the separation (0.86 s), where it printed +1.56 before. Its
  [low end](../physics/aero.md#a-fin-set-behind-another), given first, is −6.46 at 0.30 s
  ([Stability margin](../physics/metrics.md#stability-margins)).

**Why most apogees read low.** A flat base's drag coefficient is higher in HPR Sim than in
OpenRocket below about Mach 0.5, and lower past it. Near rest it is 0.15 against 0.12. HPR Sim's is
set on a full-scale measured base ([The flat base](../physics/aero.md#the-flat-base);
[the decision][adr-491]). Most of these flights stay slow, so they meet more base drag and peak
lower. HPR Sim also keeps the whole base's drag while a motor burns now, as OpenRocket does. It used to take the
motor case's area off, which made these apogees higher. A low apogee is the flattering side for a waiver's ceiling: the real rocket may climb higher.

Each flight was flown once more with OpenRocket's base coefficient in HPR Sim, in a copy of the program that isn't
kept, so no test holds these medians. Over the 36 flights of its examples with no cause named before the change, the median apogee was 0.18% low
before it. Keeping the whole base while a motor burns takes that to 0.94% low, and HPR Sim's own coefficient to
2.62%.

**How they were flown.** `cargo xtask ork-flights` flies every configuration of the record in the
section above that HPR Sim can fly. It uses the conditions OpenRocket flew. The launch rod is as
recorded: its length, its angle from the vertical and the compass bearing it leans toward, as
[below](#a-tilted-launch-rod). The site is the recorded one, the atmosphere is the
[standard atmosphere](../glossary.md#standard-atmosphere) and there is no wind. Each figure is
taken the way OpenRocket takes it, by the definitions above:

- The **apogee** is the highest point above where the rocket started. OpenRocket counts altitude
  from 0 at launch, so HPR Sim counts its center of mass's height from where it stood on the pad.
- The **largest speed** is the peak speed on the way up, taken over every sample from launch to
  apogee. OpenRocket's rockets come down under parachutes, but HPR Sim's flight compared here flies
  none, so its unbraked fall is left out. Until
  [the fin-fillet and inner-tube milestone](../decisions-and-roadmap.md#m2-2e7), HPR Sim ended the
  search at the first sample whose vertical speed was no longer above zero. A rocket held on the pad
  can read a few µm/s up or down
  ([#223: a vertical-speed drift on the pad](https://github.com/nrdptel/fusionspace-eridanus/issues/223)).
  On one private flight, the drift stopped the search before liftoff.
- The **stability margin at rod clearance** is the distance from the center of mass aft to the
  [center of pressure](../glossary.md#center-of-pressure-cp), in body diameters. It is taken at
  the step where OpenRocket's rocket had just traveled past the rod's length, at that step's time
  and Mach number.

The design checks are HPR Sim's tests of whether the parts fit together. Where they only warn,
HPR Sim flies the design as OpenRocket does. The comparison flies even a design with errors, and the
report lists any errors. On OpenRocket's examples they find one: *Deployable payload*'s nose cone
shoulder, 23 mm (0.91 in) across in a 21 mm (0.83 in) bore. The *Deployable payload*'s payload
mass component and parachute are 25 mm (0.98 in) across in a 21 mm (0.83 in) bore. They can't go in
as written, but as packed parts they warn
([a packed part wider than its bore](../physics/design.md#a-packed-part-wider-than-its-bore)).
The two pods examples write each centering ring as a child of the 18 mm motor mount it wraps. A
ring around its tube is checked in the part around it, at its own station
([the rule](../physics/design.md#wider-than-its-parent),
[the milestone that added the check](../decisions-and-roadmap.md#m4-5k)).
*Pods-\-airframes and winglets*' rings fit its
airframe. Of *Pods-\-powered*'s, one fits the booster's airframe. The other, in a coupler, reaches
0.76 mm (0.030 in) past the coupler's 31.45 mm (1.2 in) bore: a fit to sand, so it warns. Elsewhere
the checks give only [warnings](../physics/design.md#checks) ([the decision on which fits
warn][adr-155]). One is a coupler whose wall reaches 0.46 mm (0.018 in) past the bore it
sits in, a fit within the tolerance for that size. Another is bulkheads sized to the airframe on
the ends of couplers, which are caps. The third is a 29 mm motor in a 28.956 mm (1.14 in) mount,
which its real case fits.

The record holds 57 powered configurations. These fly since the milestone each item names:

- The two payload designs, whose payload drops away with nothing left to burn, since
  [a payload's split](../decisions-and-roadmap.md#m4-5g3).
- The three-stage example, since [several separations](../decisions-and-roadmap.md#m4-5g2).
- *Pods-\-airframes and winglets*, since [fins on a nose cone](../decisions-and-roadmap.md#m4-5g4).
- Three of the four configurations of *Pods-\-powered with recovery deployment*, since
  [screw heads and motors in several pod sets](../decisions-and-roadmap.md#m4-5i). Its first, which
  OpenRocket aborts, flies since [a stage's first burnout](../decisions-and-roadmap.md#m4-5n).
- Both of *Parallel booster staging*, since [parallel stages](../decisions-and-roadmap.md#m4-5m).

The other 3 are listed in the report with the reason HPR Sim doesn't fly them yet. Two hold a motor
with no thrust curve. The third is the one powered Loft demo. HPR Sim finds its motor's curve only by
the motor's name, and OpenRocket may not fly that curve.

Of the other six Loft demos, five have no motor OpenRocket finds, and OpenRocket does not open
`demo-quirks.ork`.

**Where to find it.** The committed
[report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md)
has every flight's figures, and its JSON twin the same with more digits. Flying them needs the
pinned OpenRocket jar and the record of OpenRocket's motor database, which only a local checkout
holds. CI does not fly them again. It checks that every figure of OpenRocket's in the report is
the record's, and that every outcome, summary and table follows from HPR Sim's figures.

**Results** (HPR Sim less OpenRocket):

| metric | named cause | flights | median difference | range of differences |
|---|---|---:|---:|--:|
| apogee | none | 38 | −2.51% | −5.39% to +53.82% |
| apogee | OpenRocket's parachute opened before apogee | 15 | −2.63% | −4.23% to +10.73% |
| largest speed | none | 53 | −0.80% | −7.45% to +2.87% |
| margin at rod clearance | none | 53 | −0.0003 cal | −1.0768 to +0.0764 cal |

The +53.82% and the −7.45% are one flight's, *Pods-\-powered with recovery deployment* on
`[C6-7; B6-0]` (above). Without it the apogee's range is −5.39% to +3.78%, and the largest speed's
−3.01% to +2.87%.

The margin's −1.0768 cal is the *Tube fin rocket*'s, whose tube fins' center of pressure the two
programs place differently ([aerodynamics: Tube fins](../physics/aero.md#tube-fins)). The
+0.0764 cal is the *Pods-\-airframes and winglets* example's on an A8-3. Its five flights read
+0.0706 to +0.0764 cal, HPR Sim's margin above OpenRocket's, the flattering side
([#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325), [#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326)).
The three *Pods-\-powered with recovery deployment* flights read +0.0695 to +0.0702 cal, on the
same side. The other 44 flights' margins are within −0.0580 to +0.0045 cal. Below
−0.0151 cal are only the three-stage example's three, −0.0387 to −0.0580 cal.

The rocket's mass and center of mass, over the same 53 flights (HPR Sim less OpenRocket):

| quantity | flights | median difference | range of differences |
|---|---:|---:|--:|
| mass at launch | 53 | +0.008% | −0.016% to +0.209% |
| mass as the rocket leaves the rod | 53 | +0.012% | −0.030% to +3.257% |
| center of mass as the rocket leaves the rod | 53 | +0.0007 cal | −0.0028 to +0.0624 cal |

A positive center-of-mass difference means HPR Sim's is further aft than OpenRocket's. That shortens
the margin by the same number of calibers. So the flight at +0.0624 cal, the three-stage example
on an A8-5, is also the one whose margin is 0.0580 cal short.

- **Mass explains few of the apogee misses with no named cause.** On 37 of those 38 flights
  HPR Sim's mass is within 0.05% of OpenRocket's at launch. The 38th, the *Base drag hack* on a
  C11-5, is 0.21% heavier, which would lower its apogee, and it reads 2.04% low. As the rocket leaves
  the rod, HPR Sim's mass is within 0.04% on all but six:
  - the three-stage example on C6 motors, 3.26% more mass than in OpenRocket, and the largest low miss at −5.39%
    (see [below](#staged-clustered-and-air-start-flights))
  - the two-stage example on two H148R-0 motors, 1.65% more mass than in OpenRocket
  - the same *Base drag hack* flight, 0.21% more mass than in OpenRocket
  - the two *Parallel booster staging* flights, 0.041% and 0.063% more mass than in OpenRocket
  - the *Tube fin rocket*, 0.052% more mass than in OpenRocket

  On the second largest low miss, *Dual parachute deployment* with a J570W (−4.87%), HPR Sim is 0.01%
  *lighter* than OpenRocket as it leaves the rod. That would raise its apogee, not lower it.
- **The largest launch-mass differences are on the *Base drag hack*.** Its three flights are
  0.18% to 0.21% heavier at launch. As the rocket leaves the rod, only the two-stage flight on two
  H148R-0 motors (+1.65%) and the three three-stage flights (+1.80% to +3.26%) differ more.
- **The largest center-of-mass differences are on two designs.** The three-stage example's three
  flights are +0.043 to +0.062 cal, as the rocket leaves the rod. That is the moment OpenRocket's
  recorded mass reads light ([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185), above). The
  six *Dual parachute deployment* flights are +0.010 to +0.016 cal, and they account for almost
  all of those flights' margin difference. That design overrides a part's mass, covering
  everything inside it, which HPR Sim applies as OpenRocket does. So its launch masses match
  exactly, and the matched mass says nothing about HPR Sim's own mass model there. Every other
  flight is within 0.006 cal, the largest being the *Pods-\-airframes and winglets* example's on a D16-6.

An early parachute can move only the apogee, which is why more flights count toward the largest
speed than toward the apogee. The early-parachute group's median means little. On a rocket whose
parachute opens only a little early, the parachute's cost and HPR Sim's own miss can cancel. The
largest speed's +2.87% is the *Base drag hack* on an E12-4, the same drag coefficient that
leaves its apogee high ([below](#a-part-set-to-no-drag)).

**A named cause, and its size.** A named cause is only a guess until it is sized
([sizing the causes](../decisions-and-roadmap.md#m2-2e4); the
[decision](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0073-each-named-cause-sized-by-openrockets-own-flight.md)).
So for every flight with a named cause, the oracle flies OpenRocket's same configuration again with
the cause taken out. The report compares HPR Sim's apogee with that flight too. Nothing else changes
between the two OpenRocket flights. So the difference between them is what the cause costs in
OpenRocket. What is left against HPR Sim is what the cause does not explain. A cause counts as sized
to the bar when every such flight is within the same 5% of HPR Sim's. Each of those flights has all
its causes taken out.

- **HPR Sim's flight compared here flies no parachute.** Its descent is compared on a second flight,
  with the devices ([flown as OpenRocket flies them](#flown-as-openrocket-flies-them)). With a
  short motor delay, OpenRocket's parachute opens while the rocket is still climbing,
  and stops it lower. Take the *A simple model rocket* example with a C6-3. Its parachute opens
  2.99 s before the apogee the same flight reaches with nothing deployed. OpenRocket's apogee is
  280 m (920 ft), and HPR Sim's, with no parachute, is 308 m (1,011 ft): +10.00%, worked from the
  unrounded apogees. Flown again
  with nothing deployed, OpenRocket climbs to 322 m (1,056 ft), and against that HPR Sim reads
  −4.38%. On the *3D printable nose cone and fins* example the same pair reads +9.12% and
  −2.89%, and on the *Clustered motors* example +5.56% and −4.23%.
- **The check both ways.** A test (`a_parachute_moves_openrockets_apogee_only_when_it_opens_before_it`
  in `xtask/src/ork_flights.rs`) runs over all 56 flights of OpenRocket's record that finished.
  On the 41 whose parachute opens at or after apogee, the flight with nothing deployed reaches
  exactly the same apogee, to the last bit. Nothing else differs between the two runs. On 14 of
  the 15 whose parachute opens before apogee, the flight with nothing deployed climbs higher. The
  15th opens only 0.10 s early, and its two apogees differ by 1 mm (0.039 in). OpenRocket records that
  flight every 0.05 s near the top. Its highest recorded point can move by up to 3 mm (0.12 in) with
  timing alone, and 1 mm (0.039 in) is within that.
- <a id="a-part-set-to-no-drag"></a>**A part set to no drag flies as OpenRocket flies it**, since
  [the milestone for a part's drag override](../decisions-and-roadmap.md#m4-5h)
  ([the decision][adr-167]). The *Base drag hack (short-wide)* example is a short, wide rocket with
  four fins. Behind it sits a weightless cone, flaring from a point to the body's full width.
  OpenRocket is told the cone has no drag. That is a modelers' trick for stubby rockets: it moves
  the center of pressure aft, since the cone still gives lift. Before that milestone, HPR Sim read
  the setting but charged the cone the drag of its shape
  ([#165](https://github.com/nrdptel/fusionspace-eridanus/issues/165), the drag override not
  applied). Now it flies the cone with no drag, as OpenRocket does
  ([A part's stated drag coefficient](../physics/aero.md#a-parts-stated-drag-coefficient)). HPR
  Sim's apogee against OpenRocket's:

  | motor | before that milestone | now | now, recovery in both | now, against OpenRocket's flight with nothing deployed |
  |---|---:|---:|---:|---:|
  | C11-5 | −16.77% | −2.04% | −2.04% | −2.04% |
  | D12-3 | −15.47% | +6.66% | +0.25% | −0.06% |
  | E12-4 | −19.13% | +4.41% | +2.56% | +2.65% |

  The "recovery in both" column is the apogee of each flight's descent in the
  [report's JSON](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.json)
  (`descent.apogee_m`). The C11-5's parachute opens after
  apogee, so it changes nothing there. On the D12-3 and E12-4
  OpenRocket's parachute opens 1.80 s and 1.24 s before apogee, while HPR Sim's flight in the "now"
  column flies none. That early parachute is the named cause of +6.66% and +4.41%. With it held
  in OpenRocket too, both are within 5%. They read 5.84% and 8.92% high until
  [HPR Sim's base drag was held to measurements][adr-491], and came within 0.1% on OpenRocket's own
  drag. So that gap was the drag coefficient, not the setting. HPR Sim's nose still drags less than
  OpenRocket's here, and its base now drags more, so the two partly cancel.

**What the causes leave.** On the three C6-3 flights, what is left is −2.89%, −4.38% and −4.23%,
like the flights with no named cause. The *Deployable payload*'s C6-3, +10.73% against
OpenRocket's flight, is left at −0.10%, but that pair is not like for like. In OpenRocket's flight
with nothing deployed the payload still drops its booster and climbs on alone. HPR Sim's
flight compared here climbs as the whole stack. The *Base drag hack* is left at −2.04% to +2.65%, and
reads higher on bigger motors.

A one-off check compared the *Base drag hack*'s drag part by part in the two programs, at the same
speeds, before HPR Sim's base changed. It is not part of the report. It suggested two candidates, both
on the side of HPR Sim flying higher. Nothing here measures which program is right.

- **The nose.** OpenRocket charges this very blunt, rounded nose, whose length is only 0.58 of its
  diameter, some pressure drag even at low speed. Its coefficient, referenced to the body's
  cross-section of 48.7 cm², goes from 0.0117 at Mach 0.1 to 0.0482 at Mach 0.25. That is about the
  fastest these flights go. HPR Sim charges it 0.0008. That is read off a straight line between two
  round heads Hoerner measured. A hemisphere reads 0.01 and a head one diameter long reads −0.05
  ([blunt ellipsoids](../physics/aero.md#blunt-ellipsoids-below-mach-08);
  [a blunt ellipsoid's measured drag][adr-173]). HPR Sim keeps the
  measurement, so the two noses still differ.
- **The base while the motor burns** was a candidate, and moves nothing on this rocket. HPR Sim took the
  motor's area off the base until [ADR-491][adr-491]. Flown with the whole base, as OpenRocket and now HPR Sim keep it, the
  D12-3 and E12-4 reached the same apogee.

[#177](https://github.com/nrdptel/fusionspace-eridanus/issues/177) (a very blunt nose's drag below Mach 0.8)
holds the numbers. [The decision record][adr-173] holds the measurement and the decision.

**The margin, part by part.** The report also lists the parts of each margin at rod clearance.
They are the mass, the center of mass, the center of pressure and the reference diameter. The reference
diameters agree exactly, and the centers of pressure within 0.3 mm (0.012 in) on every flight but three
examples'. The *Tube fin rocket*'s tube fins put HPR Sim's 26.6 mm (1.0 in) forward of OpenRocket's.
On *Pods-\-airframes and winglets* HPR Sim's is 2.6 mm (0.10 in) aft, and on *Pods-\-powered with
recovery deployment* it is aft too. Apart from those three and the
three-stage example's (above), the largest margin gaps are on the *Dual parachute deployment*
example, 0.0097 to 0.0151 calibers below OpenRocket's. HPR Sim's center of mass is 0.6
to 0.9 mm (0.024 to 0.035 in) aft of OpenRocket's there. Mass times that gap, from the report's JSON figures, stays
between 1.1 and 1.35 g·m on all six motors. Over those motors the rocket's mass runs from 1.49 to
2.18 kg. So the gap is probably in the airframe, not the motors, but it is not traced yet.

**What it leaves out.** Every flight is calm and vertical, with no wind and no recovery. One
flight, the *Dual parachute deployment* example on a J570W, is briefly faster than sound
(OpenRocket's largest Mach number is 1.147). The other 52 stay below Mach 0.72, so this barely
tests HPR Sim faster than sound. That flight is also the third largest gap with no named cause:
−4.87% in apogee, with its largest speed −1.73%. The Earth is not the same in both programs. HPR
Sim's is the [WGS 84](../glossary.md#wgs-84) ellipsoid, with its gravity and rotation. OpenRocket's runs record
a flat Earth for 23 of the 53 flights and a spherical one for the other 30 (the record's
`geodetic` field). Each program keeps its own
model, and the effect of the difference is not measured. The decision is in
[its decision record][adr-069].

#### Staged, clustered and air-start flights

HPR Sim flies three kinds of flight it used to leave out. They are a rocket that drops a booster,
a cluster of motors, and an [air start](../glossary.md#air-start). It has flown them since
[the milestone that added them](../decisions-and-roadmap.md#m1-9c). The bar was written down before
any of them was measured ([the decision record][adr-076]). It is that every flight of a design is
within 5% of OpenRocket's apogee and of its largest speed. Where OpenRocket's parachute opened
before apogee, the apogee is held to
OpenRocket's flight of the same configuration with nothing deployed. All three designs meet it.
A fourth, the three-stage example, flown since
[the milestone for several separations](../decisions-and-roadmap.md#m4-5g2), meets it on two of its
three flights. On C6-7, C6-0 and C6-0 motors its apogee is 5.39% low, just past the bar. It met the
bar at −1.48% until [HPR Sim's base drag was held to measurements][adr-491]. A fifth staged
design, *Pods-\-powered with recovery deployment*, flown since
[the milestone for its pods](../decisions-and-roadmap.md#m4-5i), does not. On `[C6-7; B6-0]` its
unstable sustainer turns over in OpenRocket and climbs in HPR Sim, 53.82% high in apogee and 7.45%
low in largest speed ([above](#the-simulators-flights-against-openrockets)).
Its first configuration, which OpenRocket aborts, is checked up to the abort instead
([below](#flights-openrocket-aborted)). A sixth, *Parallel booster staging*, flown since
[the milestone for parallel stages](../decisions-and-roadmap.md#m4-5m)
([Parallel stages](#parallel-stages)), meets it. The figures are HPR Sim less OpenRocket:

| design | what it tests | flights | apogee | largest speed |
|---|---|---:|---|---|
| *Two stage high power rocket* | a booster that separates, and a sustainer lit after it | 2 | −3.87% and −2.92% | −1.73% and −1.30% |
| *Three stage low power rocket* | a booster, then a middle stage, each dropping at its burnout as the stage ahead lights | 3 | −5.39% to −4.36%, two against the flight with nothing deployed | −3.01% to −1.85% |
| *Clustered motors* | four motors in a 4-ring, one in each tube | 5 | −4.23% to −1.69%, three against the flight with nothing deployed | −1.81% to −0.31% |
| *Airstart timing* | a 3-ring of I211W motors beside a K550W in its own mount, the ring lit at launch or 1, 2, 4 or 6 s later | 5 | −1.87% to −1.24% | −0.88% to −0.15% |
| *Parallel booster staging* | two boosters beside the core, lit with it at launch and dropped at their charge at 2.44 s; or carried to apogee with no motor | 2 | −3.12% and −2.45% | −1.13% and −1.02% |

- **The two-stage flights separate when OpenRocket's do**, at 1.535 s and 1.515 s after launch
  ([the decision record][adr-076]). OpenRocket's record keeps the part with the nose, so both programs'
  apogee and largest speed are the sustainer's. For its descent, HPR Sim gives the booster a
  recovery device that opens at the split and the sustainer one that opens at its apogee. Neither
  acts on the climb, which is what is compared. How HPR Sim flies a separation is in
  [Staging](../physics/staging.md#against-openrocket).
- **The three-stage flights separate twice when OpenRocket's do**, at 0.857 s and 1.714 s on
  the B6-0 boosters. On the C6-0s they are at 1.860 s and 3.720 s. The two splits come at the booster's burnout, then
  at the middle stage's. HPR Sim flies each split in turn, from the tail forward
  ([Several separations](../physics/staging.md#several-separations)). The sustainer lands within
  0.009% of OpenRocket's landing speed on each.
- **The rocket a configuration builds doesn't carry the separations.** The reader hands them
  over separately, as the configuration's `staging` and `later_stagings`
  (`MotorConfiguration::stagings` lists them all, from the tail forward). A program turns them
  into the flight's separations with `hpr::ork::separations` and passes those to the flight.
  HPR Sim refuses that flight unless each
  part has a recovery device, so the example gives both parts one.
  [`hpr::ork::separated_recovery`](../api/hpr/ork/fn.separated_recovery.html) gives each part
  the file's own devices instead. `hpr sim` flies a powered separation that way
  ([Separation](../cli.md#separation)). The example
  [`ork_two_stage.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/ork_two_stage.rs)
  does this for a made-up two-stage `.ork`. Run it with
  `cargo run --example ork_two_stage -p fusionspace-hpr`.
- **On two H148R-0 motors, OpenRocket's rocket gets lighter twice as fast before the sustainer
  lights.** From launch to rod clearance it loses 0.0823 kg, and HPR Sim's 0.0412 kg: 1.9992 times
  as much. The launch masses agree, so HPR Sim is 1.65% heavier as it leaves the rod. On the other
  configuration, with two different motors, the two programs lose the same mass. OpenRocket's
  recorded mass falls as if both H148Rs lost propellant from launch. The three-stage example
  shows the same. OpenRocket's drop is 2.0000, 1.9998 and 2.9944 times HPR Sim's, the count of
  motors of the booster's type in each configuration. So HPR Sim is 1.80% to 3.26% heavier as it
  leaves the rod. What that does to the apogee
  is not sized
  ([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185)).
- **Three of the cluster flights have a parachute that opens early** in OpenRocket, 0.37 s,
  2.59 s and 0.59 s before apogee. Against its own record, the C6-3 reads +5.56%; against its
  flight with nothing deployed, −4.23%.

#### Flights OpenRocket aborted

**HPR Sim's flight of *Pods-\-powered with recovery deployment*'s first configuration,
`[C6-7; 2× A3-4, B6-0]`, is within 5% of OpenRocket's at two points up to where OpenRocket
stops.** That is a check of the climb's first 1.81 s, not of an apogee. OpenRocket aborts the
flight at 1.81 s: "Stage began to tumble under thrust." Its record then has no apogee, largest
speed or margin, so the first table withholds them. Up to the abort the record is a flight like
any other. So `cargo xtask ork-flights` compares HPR Sim's height above its start and its speed at
two points. The first is OpenRocket's separation: its row just after the split, against HPR Sim's
sample at its separation event, the whole stack's center of mass. The second is OpenRocket's last
row. The check is met when both separate at the same time and each value is within 5% of
OpenRocket's. That is the band an apogee gets before it needs a written cause
([the decision record][adr-172]):

| | OpenRocket (s, m, m/s) | HPR Sim (s, m, m/s) | difference |
|---|---:|---:|---:|
| separation, s | 0.86 | 0.86 | 0 s |
| height at the separation, m | 22.44 | 22.15 | −1.30% |
| speed at the separation, m/s | 46.08 | 45.80 | −0.60% |
| height at OpenRocket's last row (1.81 s), m | 85.0 | 83.3 | −1.96% |
| speed there, m/s | 76.8 | 78.3 | +1.94% |

**This is weaker evidence than an apogee.** It is two points on the way up, and the second is
where OpenRocket's flight is breaking up. When OpenRocket aborts is its own call, too. The
committed probe of this configuration with nothing deployed
([Delays and ignition](#delays-and-ignition)) aborts at 2.40 s, not 1.81 s.

The booster's B6 burns out first, so the booster drops at 0.86 s with both pods' A3s still
burning, as in OpenRocket ([Delays and ignition](#delays-and-ignition)). Its least static margin,
in the weakest plane, is −4.21 calibers at the split: the same unstable sustainer as
`[C6-7; B6-0]` (above). The +1.94% in speed comes just as OpenRocket's rocket starts to turn over.
OpenRocket's speed peaked at 77.5 m/s (254 ft/s) and is falling at its last row, while HPR Sim's still climbs.
The report's
[*Flights OpenRocket aborted*](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#flights-openrocket-aborted)
section has the row.

**HPR Sim's sustainer climbs where OpenRocket's turns over, and no logged flight says which is
right.** Its fins' force grows faster than the angle
([fins at large angles](../physics/aero.md#fins-at-large-angles)). So the sustainer settles off its
path and climbs, on this configuration and on `[C6-7; B6-0]`. That holds off the record's 0.15 m
(0.49 ft) rod at 28.61° N, off `hpr sim`'s own 1.5 m (4.9 ft) rail, and in a wind of 3 m/s
(9.8 ft/s). Up to 1 s before apogee its largest angle of attack is 8° to 14°.

With the force HPR Sim gave its fins before, this configuration turned over off the rod, at 2.05 s,
and not off the rail ([the decision][adr-494]). So the apogee `hpr sim` prints rests on how the
fins' force grows with the angle, which no flight of an unstable sustainer checks
([evidence row G17](../evidence.md#g17)). `hpr sim` prints the least margin of −4.21 calibers, its
[low end](../physics/aero.md#a-fin-set-behind-another) first, with a warning. The warning says the rocket is unstable under power and its apogee is not a prediction
([Flight metrics: unstable under power](../physics/metrics.md#unstable-under-power);
[#335](https://github.com/nrdptel/fusionspace-eridanus/issues/335)).

[adr-069]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0069-hprs-flights-of-the-public-designs-against.md
[adr-494]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0494-fins-at-large-angles.md
[adr-167]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0167-a-part-s-drag-override-as-openrocket-flies-it.md
[adr-173]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0173-a-blunt-ellipsoid-s-subsonic-pressure-drag-from-hoerner.md

### A tilted launch rod

HPR Sim flies a tilted launch rod the way OpenRocket records it
([the tilted-rod work](../decisions-and-roadmap.md#m2-2e5), issue
[#173](https://github.com/nrdptel/fusionspace-eridanus/issues/173)). The check is only against
OpenRocket, on one small probe airframe and one private design, from a 1 m (3.3 ft) rod in calm
air. Three things are not tested. One is a tilted rod in wind (or with OpenRocket's *launch into
wind* setting). The others are a longer rod and the rocket's roll on the rod.

OpenRocket stores the rod's angle from the vertical and the compass bearing it leans toward, as
[the conditions probe](#what-the-numbers-mean) found. The flight comparisons here give HPR Sim's
rail the same bearing and an elevation of 90 degrees less the tilt. A rod 10 degrees from the
vertical is a rail at 80 degrees. Like the vertical rod before it, the rail has no friction. The
conversion is in the comparison tool (`cargo xtask ork-flights`), which takes the conditions from
OpenRocket's record. The `.ork` reader stores the file's degrees as radians, as the table above
says. Loading a design does not set up a rail, though: a program that flies it gives its own.

**How it was checked.** Four small probe designs fly the airframe of the
[pod probes](../physics/aero.md#pods) in both programs. The airframe is a 0.2 m (0.66 ft) cone and a
0.6 m (2.0 ft) tube 60 mm (2.4 in) across. It has three fins and an AeroTech H128W. The rods are tilted
5° toward north, 10° toward east, 10° toward south-west and 20° toward east. The same airframe
from OpenRocket's default vertical rod (`pods-none`) is the control. From the
[public report's table](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#tilted-rod-probes):

| rod | apogee lost to the tilt, OpenRocket | apogee lost, HPR Sim | the rocket's position at its highest, OpenRocket | HPR Sim |
|---|---:|---:|---|---|
| 5° toward north | 0.65% | 0.62% | 99.2 m (325 ft) north | 96.7 m (317 ft) north |
| 10° toward east | 2.60% | 2.51% | 195.0 m (640 ft) east | 190.7 m (626 ft) east |
| 10° toward south-west | 2.60% | 2.53% | 138.5 m (454 ft) west, 138.1 m (453 ft) south | 135.6 m (445 ft) west, 135.1 m (443 ft) south |
| 20° toward east | 10.09% | 9.77% | 370.6 m (1,216 ft) east | 363.0 m (1,191 ft) east |

At apogee both rockets are on the same bearing from the pad to within 0.03 degrees. HPR Sim's is
2.1% to 2.5% nearer. It was at most 0.7% nearer before
[its base drag was held to measurements][adr-491]. In calm air, the direction of the tilt changes
only where the rocket goes, not how high: the two 10° rods lose the same apogee, to 0.02 percentage
points in HPR Sim. The test `tilted_rods_fly_as_openrocket_flies_them` (in `xtask/src/ork_flights.rs`)
holds each probe's distance from the pad within 1 percentage point of 2.25% nearer. It also holds the bearing within 0.1 degrees of
OpenRocket's, and the apogee it loses within 0.5 percentage points
([the tilted-rod decision][adr-094]). A small part of the differences is OpenRocket's position being
read from its highest recorded step rather than the apogee itself. Another is sideways motion across
the tilt. HPR Sim's fits Earth's rotation in sign and size. OpenRocket's
goes the other way and has no measured cause.

**What differs: the margin.** OpenRocket's rocket reaches its first step past the rod's end
([rail exit](../glossary.md#rail-exit-and-rail-exit-velocity)) at a small
[angle of attack](../glossary.md#angle-of-attack). The angle grows with the tilt: none from the
vertical rod, 0.116 degrees at 10 and 0.228 degrees at 20. Its center of pressure moves forward with the angle, so
its stability margin falls, by 0.016 calibers at 20 degrees. HPR Sim takes the margin at no angle of
attack, so there the margins part by 0.017 calibers. Taken at OpenRocket's angle, HPR Sim's margin
falls by 0.006 calibers, to 0.011 above OpenRocket's. So about a third of the gap is the angle at
which each program looks. The rest is that HPR Sim's center of pressure moves about two fifths as far
as OpenRocket's for the same angle. HPR Sim's fins gain force faster than the angle, and OpenRocket's
don't ([the decision][adr-494]). That is the flattering side: HPR Sim reads the rocket more stable.

**Vertical rods too.** OpenRocket records a direction for a vertical rod as well (90 degrees by
default). On a vertical rail it only sets which way the fins face on the pad. Taking it as
recorded moved the public flights' apogees by under 0.001%. That is enough to change one rounded
apogee in the report by 0.1 m (0.33 ft).

[adr-094]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0094-a-tilted-launch-rod-flown-as-openrocket-records.md

### OpenRocket's flights of the private designs

These are the counts of OpenRocket 24.12's flights of the private design library, the *corpus*.
It is 27 `.ork` files, which stay out of this repository
([OpenRocket flies the corpus](../decisions-and-roadmap.md#m2-2e2)). The designs are flown the
same way as [the public designs](#what-the-summary-words-mean). Every motor
[configuration](../glossary.md#configuration) is flown in calm air, from the launch conditions of
the design's [first stored simulation](#what-openrocket-last-did-stored-simulations). HPR Sim's flights
of them are compared [below](#the-simulators-flights-of-the-private-designs).

The flights are written to the gitignored `corpus-out/`, because a flight's numbers can identify
someone's design. Only counts are published. `cargo xtask ork-flights --corpus` prints them from that
record, and never prints a file name.

Counts on September 25, 2026, by where the design was found. *Distinct* means distinct in content (by
SHA-256 hash). *Flown to the end* means the simulation ran to its end, not stopped by OpenRocket
(*aborted*). The last row shows each such flight recorded the
[stability margin](../glossary.md#stability-margin) the next comparison needs.

| | the private library | OpenRocket's examples | elsewhere under `refs/` |
|---|---|---|---|
| design files | 27, all distinct | 17 | 31, 25 distinct |
| refused by OpenRocket | 0 | 0 | 4 |
| configurations declared | 89 | 56 | 24 |
| with no motor OpenRocket loaded | 1 | 0 | 16 |
| aborted by OpenRocket | 0 | 1 | 0 |
| flown to the end | 88, in all 27 designs | 55, in all 17 | 8, in 4 designs |
| with a margin at rod clearance | 88 | 55 | 8 |

- OpenRocket flew every configuration of the private library it loaded a motor into. None was
  refused and none aborted.
- The one configuration without a motor names one in its file, with its thrust curve's digest.
  OpenRocket loaded no motor for it, so it had nothing to fly.
- The record doesn't keep OpenRocket's warnings on loading a file, or the digest of the thrust
  curve each flight used. So a flight on a curve other than the one saved in the file would not
  show here. HPR Sim's comparison checks each curve against the motor record before it compares
  ([below](#the-simulators-flights-of-the-private-designs)).
- 15 of the 27 files are public designs: 13 are the very files of OpenRocket's examples, and two
  are edited copies of examples. So the library holds 12 private designs, other people's.
- All 27 files have a stored simulation, so every flight took its launch conditions from
  the design's first one. As those simulations were set, OpenRocket flew 64 of the 88 on a
  spherical Earth and 24 on a flat one. HPR Sim uses the
  [WGS 84](../glossary.md#wgs-84) ellipsoid. The effect of that difference is not measured yet.
- The examples column is a new run of the 17 examples inside OpenRocket's jar. It repeats the run
  described in [OpenRocket's flights of the public designs](../decisions-and-roadmap.md#m2-2d1),
  with the same 56 configurations and one abort. That earlier run's 57 also counted a Loft demo,
  which is in *elsewhere* here.
- *Elsewhere* is mostly the test and demo designs of [Loft](../glossary.md#loft-lesson) and
  Debrief, the two projects this one took over. It also holds one private design log's `.ork` and
  nine from OpenRocket's database repository. OpenRocket refuses four of them. Most of their
  configurations have no motor.
- **Left out: the library's 4 RASAero `.CDX1` and 4 RockSim `.rkt` files.** HPR Sim can't read
  either format yet, so there is nothing to compare them with. The flight script fails on three
  of them ([#168](https://github.com/nrdptel/fusionspace-eridanus/issues/168)). The decision is
  recorded in [the corpus decision][adr-071].

To repeat it, you need the private library under `refs/`, which most readers won't have. You also
need Java 17 and the OpenRocket jar (`cargo xtask refs fetch`), as for the
[mass comparison](../physics/mass.md#checked-against-openrocket). Then, from the repository root:

```sh
# --jar also flies the 17 examples inside OpenRocket's jar
refs/venv/bin/python validation/oracles/openrocket/flights.py \
    corpus-out/openrocket-flights.json refs --jar
cargo xtask ork-flights --corpus
```

[adr-071]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0071-the-corpus-openrocket-flies-is-its-ork-files.md

### The simulator's flights of the private designs

HPR Sim's flights of the 12 private designs are compared here with OpenRocket's
([HPR Sim's flights of the corpus](../decisions-and-roadmap.md#m2-2e3)). The definitions are the
same as in [the public comparison](#the-simulators-flights-against-openrockets), which does this for
OpenRocket's examples. **It is a [code-to-code](../glossary.md#code-to-code-comparison) comparison
with no target, and HPR Sim flies 11 of the 12 designs.**

On four of them, `C03`, `C06`, `C08` and `C09`, HPR Sim's stability margin is clearly larger than
OpenRocket's. So it calls those rockets more stable than OpenRocket does. `C03` and `C09` are open
([#172](https://github.com/nrdptel/fusionspace-eridanus/issues/172)). `C08` has a lead
([#186](https://github.com/nrdptel/fusionspace-eridanus/issues/186)). `C06`'s gap is mostly its
center of mass. A likely cause is its airfoil fins, which OpenRocket weighs at 0.85 of a slab and
HPR Sim at 0.6851 (the [mass survey's fin-section cause](../physics/mass.md#checked-against-openrocket)).
That cause is sized on the structure alone, not on this flight. A fifth, `C12`, reads larger too,
but mostly because it leaves a tilted rod at an angle of attack ([below](#a-tilted-launch-rod)).

30 of the 35 apogees are within 5% of OpenRocket's. The other five are all of `C03`'s, 6.09% to 7.43%
low, and the cause is the drag coefficient ([below](#c03-and-a-cause-in-the-drag)). The only
supersonic flight, `C06/1`, peaks 0.53% below OpenRocket's
([how its gap closed](#a-supersonic-flight-and-a-cause-in-the-drag)). Nobody without the private
library can fly these flights again. CI checks only that the report adds up and names nothing of a
design.

**How far it gets.** [The OpenRocket comparison](../decisions-and-roadmap.md#m2-2) asks for
at least 20 designs compared in five ways: apogee, largest speed, stability margin, mass and center
of mass. With the public report's 15, these make 26, so that count is met. Its
[mass conventions](../decisions-and-roadmap.md#m2-2b) are rolled up too. Two checks carried over
from Loft end it ([below](#m2-2-closes)). One passes. The other, the tube-fin center of pressure,
is missed, with the gap measured and pinned.

Staging and clusters ([the staging milestone](../decisions-and-roadmap.md#m1-9)) added one of these
private designs and three public ones. A tilted launch rod
([the tilted-rod work](../decisions-and-roadmap.md#m2-2e5)) added one private design, and reading
the old override flag as OpenRocket does
([the override-flag work](../decisions-and-roadmap.md#m2-2e6)) added another. Weighing fin fillets
and reading an automatic radius inside a nose cone added two more, `C01` and `C06`.
The work is in [the fillet and radius milestone](../decisions-and-roadmap.md#m2-2e7) and
[#174: airframes read simpler than written](https://github.com/nrdptel/fusionspace-eridanus/issues/174).
Flying tube fins
([the tube-fin work](../decisions-and-roadmap.md#m2-2e9)) added OpenRocket's *Tube fin rocket*.

The twentieth, `C04`, flies since [the unlit-motor work](../decisions-and-roadmap.md#m2-2e10).
One of its motors is set to light at an event that never comes. HPR Sim now flies that motor
unlit, as OpenRocket does ([above](#delays-and-ignition)). HPR Sim's apogee is 1.08% above
OpenRocket's (the report's row `C04/1`). It is a staged flight, the kind in which OpenRocket's
recorded mass has gone wrong before
([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185)). A check run locally on the
private file, not committed, found OpenRocket's mass falling by each burning motor's propellant
along this flight. So that fault does not show there, but no committed check holds it.

<a id="m2-2-stays-open"></a><a id="m2-2-closes"></a>Two checks carried over from
[Loft](../glossary.md#loft-lesson), the project before this one, end the comparison
([the closing checks](../decisions-and-roadmap.md#m2-2f)). The
[error-statistics check](../decisions-and-roadmap.md#l82) passes. The
[tube-fin check](../decisions-and-roadmap.md#l19) does not, and its gap is measured instead:

- [Tube fin center of pressure](../decisions-and-roadmap.md#l19): a tube fin set's center of
  pressure should be within a quarter [caliber](../glossary.md#caliber) of OpenRocket's. It is
  not. On the *Tube fin rocket* HPR Sim's is 1.07 calibers forward. That is nearly all of the 1.08
  calibers between the two margins, HPR Sim's 0.79 and OpenRocket's 1.87. A test measures and pins
  the gap on 14 probe designs and on this rocket. Nothing measured says which code is nearer
  ([tube fins](../physics/aero.md#tube-fins-against-openrocket)).
- [Error statistics](../decisions-and-roadmap.md#l82): a case let off a pass-or-fail bar still counts in the
  error statistics. A test holds the [accuracy census](../glossary.md#accuracy-census) to it. Every
  number the reports compare is counted, including the misses that have a written cause or
  explanation. A rocket with two references counts against both: RocketPy's flight of Juno III,
  for one, and its team's altimeter log. The results stored inside `.ork` files never enter the
  census, so this does not cover them.

Still not flown:

- stages HPR Sim can't separate yet: the second of the two private designs the old override flag was
  blamed for. Its flag reads the same either way. What holds it is a separation that comes while
  a motor behind it still burns. The two public payload designs that waited here fly since
  [a payload's split](../decisions-and-roadmap.md#m4-5g3) was read;
- none held back by what HPR Sim leaves out any more. The library's copy of *Parallel booster
  staging* flies since [HPR Sim read parallel stages](../decisions-and-roadmap.md#m4-5m). The pods
  themselves fly since [the pod milestone](../decisions-and-roadmap.md#m1-13c1). The cockpit on
  *Pods-\-airframes and winglets*' nose flies since
  [the cockpit work](../decisions-and-roadmap.md#m4-5g4). *Pods-\-powered with recovery deployment*
  was once held back by its rail buttons' screw heads. It flies since
  [the screw-head work](../decisions-and-roadmap.md#m4-5i).

**What is published.** The designs are other people's, so the
[report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-library-flights.md)
holds only differences, each HPR Sim's number less OpenRocket's. They are in per cent for apogee,
largest speed and mass. They are in calibers (OpenRocket's reference diameters) for the
[stability margin](../glossary.md#stability-margin), the center of mass (CG) and the center of
pressure (CP). A design's own values are never written: next to its difference, HPR Sim's value
would let anyone work out OpenRocket's, and so the design's. Each design is an id, `C01` to `C12`,
in the order of its file's SHA-256 hash. Each flight is the design's id and the configuration's
place in the file: `C09/2` is the second configuration of design `C09`. A CI test checks that the
report holds only these ids, reasons and differences from fixed lists. The differences are rounded
so that no rounding residue gives a value back. The test also checks that the summary matches its
rows.

**Which flights are compared.** HPR Sim flies a configuration only when it can show both programs
used the same thrust curves. Each curve must be the one saved in the design file. Or it must come from
OpenRocket's motor database, matched by its digest (OpenRocket's fingerprint of a curve). The
record of OpenRocket's run must also show it loading exactly those curves. One configuration is left out
because HPR Sim's curve came from its own catalog, found by the motor's name. A tilted rod is flown
as recorded, as in [A tilted launch rod](#a-tilted-launch-rod).

The 35 flights (from the committed report):

| metric | flights | median difference | lowest difference | highest difference |
|---|---:|---:|---:|---:|
| apogee, no named cause | 26 | −1.30% | −4.89% | +1.08% |
| apogee, OpenRocket's parachute open before apogee | 6 | −2.61% | −7.31% | +0.87% |
| apogee, HPR Sim's own drag coefficient | 3 | −7.12% | −7.43% | −6.49% |
| largest speed, no named cause | 32 | −0.34% | −3.94% | +0.90% |
| largest speed, HPR Sim's own drag coefficient | 3 | −3.54% | −4.03% | −2.27% |
| margin at rod clearance | 35 | +0.0308 cal | −0.0166 cal | +0.1108 cal |
| mass at launch | 35 | +0.000% | −0.770% | +0.070% |
| center of mass at rod clearance | 35 | −0.0004 cal | −0.1102 cal | +0.0198 cal |

For example, `C09/9` reads −4.40% in apogee: HPR Sim's rocket peaks 4.40% lower than OpenRocket's on
the same design and motor. Its largest speed is −0.32%, so the two agree on the climb under thrust
and part on the coast, where drag matters most.

- Five apogees are more than 5% from OpenRocket's, all of them `C03`'s and all low. Their cause is
  sized [below](#c03-and-a-cause-in-the-drag). The next largest is `C09/8`'s, −4.89%. No flight has a
  part with a drag override.
- An early parachute lowers OpenRocket's apogee, so it can make HPR Sim read high but not low. It
  cannot explain the five that read low (`C02/4`, `C02/5`, `C03/3`, `C03/4`, `C07/1`). It could
  explain `C02/2`, which reads +0.87% with the parachute 1.45 s early, the longest of the six. How
  much of it that explains is not measured.
- 31 of the 35 flights read low in apogee. All 15 launched above sea level do: `C03`'s five, `C09`'s
  nine and `C06/1`. Of the 20 at sea level, four read high: `C02/2`, `C04/1` and `C11`'s two, by
  0.53% to 1.08%. The public report's flights with no named cause read low as well (36 of 37), and
  every public flight launches at sea level: its
  [record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/openrocket-flights.json)
  gives a launch altitude of 0 m (0.0 ft) throughout. So altitude does not explain the sign. The
  change in HPR Sim's base drag is part of it
  ([why most apogees read low](#the-simulators-flights-against-openrockets)): 22 of the 35 read low
  before it, and 33 read lower since, though two read higher (`C09/9` and `C11/3`). It isn't all:
  `C03`'s five and `C09`'s nine read low before it too, when HPR Sim's coasting base took OpenRocket's
  own rule. That part isn't traced.
- **HPR Sim's margin is larger than OpenRocket's** on four designs: HPR Sim calls them more stable,
  the direction to worry about. `C03` and `C09` come first, then `C08` and `C06/1`. `C03` reads
  +0.056 to +0.073 calibers. On every flight HPR Sim's CP sits 0.061 calibers further aft than
  OpenRocket's, and the CG accounts for the rest. `C09` reads about +0.04, half from its CP (+0.020)
  and half from its CG. HPR Sim puts that CG forward of OpenRocket's by 0.0145 to 0.0273 calibers.
  The reference diameters agree on all 35 flights, so the calibers are the same. On the public
  designs other than the tube fin, pod and three-stage examples, the margin gap is at most 0.02
  calibers. The largest (−0.0151) has HPR Sim calling the
  rocket *less* stable. No milestone covers it yet: it is
  [#172](https://github.com/nrdptel/fusionspace-eridanus/issues/172).
  A third design, `C08`, is a two-stage rocket flown since
  [the staging milestone](../decisions-and-roadmap.md#m1-9c). It reads +0.1108 calibers because
  HPR Sim puts its CG 0.1102 calibers forward of OpenRocket's at rod clearance. The mass there is
  within about 0.001%. That gap is older than the staging: HPR Sim's structure alone puts the CG
  forward by less than the mass survey's 1% of length. A stage whose mass is set at several times
  its parts' own weight magnifies where those parts sit. Two of those parts differ. One is an
  airfoil fin set, a departure HPR Sim keeps on purpose ([the fin decision][adr-062]). The other is
  packed parachutes whose automatic radius OpenRocket may meet by stretching the packed length
  ([#186](https://github.com/nrdptel/fusionspace-eridanus/issues/186)).
- `C05` reads within 0.0007 calibers of OpenRocket's on four flights. On `C05/2` it reads +0.0113, nearly all
  from its CG (−0.0111 calibers), with the mass there within 0.005% of OpenRocket's. Not traced.
- `C06/1` reads +0.0604 calibers, +0.0585 at OpenRocket's angle of attack. Most of it is its CG,
  0.0447 calibers forward of OpenRocket's, with HPR Sim's mass at launch 0.770% below OpenRocket's.
  The mass survey names a sized cause for this design: its airfoil fins. OpenRocket weighs an
  airfoil fin at 0.85 of a square slab of its outline. HPR Sim weighs it at 0.6851, so HPR Sim's
  fins are lighter. Weighed OpenRocket's way, the design's structure comes within the survey's 1%
  thresholds ([the fin-section cause](../physics/mass.md#checked-against-openrocket)). Those
  thresholds are coarser than this flight's 0.0447 calibers. No flight has been flown with
  OpenRocket's fin weighting. So the fins are a lead for this gap, not its size.
- `C01` reads −0.0166 and +0.0025 calibers. On `C01/1` HPR Sim calls the rocket *less* stable, from
  a CG 0.0198 calibers further aft.
- `C12`, launched from a tilted rod, reads +0.0125 to +0.0366 calibers, nearly all from its CP.
  OpenRocket's rocket clears the rod at an angle of attack, as on
  [the probes](#a-tilted-launch-rod). With HPR Sim's CP taken at that angle (the report's *at OR's
  $\alpha$*), `C12` reads +0.0045 to +0.0111. So most of its gap is the angle each program looks at.
- HPR Sim's [design checks](../physics/design.md#checks) find errors on 18 of the flights. On
  `C02`'s five, `C03`'s five and `C11`'s two, a shoulder is wider than the tube it fits into. On
  `C07/1`, `C11`'s two and `C12`'s three, an inner part is wider than its parent's bore by more
  than the fit tolerance. On `C06/1` a motor's case can't fit its mount. On `C08/1` a fin is off
  its body tube, and the motor's exhaust is blocked. `C03`'s inner parts are within the tolerance,
  so they only warn ([the decision on which fits warn][adr-155]). Such a part puts mass in a slightly
  different place, not lift, so it cannot move the CP. `C03`'s CG agrees within 0.02 calibers.
- The one design HPR Sim does not fly waits on stages HPR Sim can't separate as written. In that
  design, a separation comes while a motor behind it still burns. The report lists each
  configuration with its coarse reason. The breakdown is in
  [HPR Sim's flights of the private library][adr-072] and [the old override flag][adr-095].

To repeat it, you need the private library, OpenRocket's flights of it and the motor record, as
[above](#openrockets-flights-of-the-private-designs), OpenRocket's drag curves, and OpenRocket's
nose columns for every library design it flew. Then:

```sh
refs/venv/bin/python validation/oracles/openrocket/drag_curves.py \
    corpus-out/openrocket-drag-curves.json refs
refs/venv/bin/python validation/oracles/openrocket/nose_columns.py --public \
    corpus-out/openrocket-library-nose-columns.json \
    refs/*/imported/loft-fixtures/openrocket/*.ork
cargo xtask ork-flights --library           # writes the report
cargo xtask ork-flights --library --check   # compares with the committed one
```

#### A supersonic flight, and a cause in the drag

`C06/1` is the first supersonic flight in either OpenRocket report. HPR Sim's apogee is 0.53% below
OpenRocket's, and its largest speed 0.45% above. It used to be far off, and
[the work on causes for apogees more than 5% off](../decisions-and-roadmap.md#m2-2e4) asks for a
written cause with a size, not just a candidate. This section is that record, and what closed the gap.
The mass at launch is within 0.8%, no parachute opens early, and no part states its own drag
coefficient. That left the drag:

| `C06/1`, flown by HPR Sim on | apogee $\Delta$ | largest speed $\Delta$ |
|---|---:|---:|
| its drag before both changes below | +13.60% | +7.98% |
| the first change: measured noses and a published method for airfoil fins, faster than sound ([M1.14d](../decisions-and-roadmap.md#m1-14d)) | +30.13% | +12.87% |
| both changes: the whole base under power as well, on a coefficient held to measured bases ([ADR-491][adr-491]) | −0.53% | +0.45% |
| both, with OpenRocket's nose column | +9.45% | +3.79% |
| OpenRocket's drag coefficient | +1.11% | +1.04% |

The first change alone made the match worse. HPR Sim's supersonic drag had been too high, and that hid
part of what its missing base drag did. The last row was flown before both changes, but none of
HPR Sim's drag is in it. Neither code has been checked against a measurement on this shape, and the
public report has no supersonic flight.

Before both changes, OpenRocket's drag differed from HPR Sim's in two ways. They pulled opposite ways:

- **Base drag while a motor burns.** HPR Sim took the burning motor's cross-section off the aft
  base until [ADR-491][adr-491]. OpenRocket 24.12 keeps the whole base's drag. On `C06` the motor fills
  most of the base, so HPR Sim had less drag under power and climbed higher. On `C06/1`, with the
  supersonic drag as it is now, that alone moved its apogee difference from −1.01% to +30.13%, about
  31 percentage points. Measured bases
  around a jet put the whole base the nearer, so HPR Sim now keeps it too
  ([The flat base](../physics/aero.md#the-flat-base)). The two still differ in the coefficient.
  - What OpenRocket does is measured by a committed probe, `validation/oracles/openrocket/base_drag.py`. It records
    OpenRocket's base drag on its own example designs, the rows while a motor burns against the
    rows after, in `validation/fixtures/ork/openrocket-base-drag.json`. Take all 42 of its
    flights of one data branch (nothing separating). OpenRocket's base drag while
    a motor burns is exactly what the whole base gives, to 1e-12 on every one. It does not
    subtract the motor, even where the motor covers 94% of the reference area. The drag it flies is
    the sum that includes that base drag. A test in `hpr-validate` holds it
    ([the decision on sizing a drag cause][adr-097]).
  - Motors in [pods](#pods) are among them. The one such flight of OpenRocket's
    powered-pods example that burns pod motors keeps its base whole too, as HPR Sim does.
- **Supersonic pressure drag.** This is the drag from the pressure on the nose, the fins' edges and
  any step faster than sound. Much of it is [wave drag](../glossary.md#wave-drag). When this gap
  was sized, HPR Sim's was about twice OpenRocket's, read from OpenRocket's per-component output but
  not kept as a record. OpenRocket gave the nose almost none well above Mach 1, and the airfoil fins
  about a quarter of HPR Sim's. [M1.14d](../decisions-and-roadmap.md#m1-14d) settled both against
  published references. A measured tangent ogive drags far more than OpenRocket's
  ([a nose's drag against measured ones](../physics/aero.md#a-noses-drag-against-measured-ones)). On
  airfoil fins HPR Sim read high: on a fin 5% thick its rule gave three to four times what it does now
  ([airfoil fins faster than sound](../physics/aero.md#airfoil-fins-faster-than-sound)).

**How the cause is sized.** HPR Sim flies the flight again on OpenRocket's own drag coefficient. An
oracle, `validation/oracles/openrocket/drag_curves.py`, flies each configuration as `flights.py`
does, with nothing deployed. From launch to apogee it records OpenRocket's drag coefficient as two
curves in Mach number. *Power on* is the rows while a motor burns, and *power off* is the rows after
the last one that burns. `cargo xtask ork-flights --library` flies HPR Sim on them as a [drag
table](../physics/aero.md#drag). It does so for any apogee more than 5% off with no other named
cause and no stage separation, and for one still more than 5% off once an early parachute is held.
Where HPR Sim's apogee then comes within 5% of OpenRocket's, the apogee's cause is *HPR Sim's own
drag coefficient*. The same goes for the largest speed, judged on its own number. That says the
difference is in the drag, not which drag is right. So each such flight also gets a written
breakdown, held by a test ([the decision on sizing a drag cause][adr-097]).

`C06/1` was sized this way while it was more than 5% off. On OpenRocket's drag it came within 5%, so
the drag was the cause. It is within 5% on HPR Sim's own drag now, so the report no longer needs to
size it. The flights it sizes now are [`C03`'s](#c03-and-a-cause-in-the-drag).

**The nose's column.** The table's fourth row swaps the nose. Any flight that passes Mach 1 in HPR
Sim before its apogee, with a tangent-ogive nose at the front of its airframe, is flown once more,
or skipped under a reason the report names. The nose's pressure drag above Mach 1 is then OpenRocket
24.12's for that nose, its *column*, not HPR Sim's. The rest of the drag stays HPR Sim's.
`validation/oracles/openrocket/nose_columns.py --public` records each library design's column in the
gitignored `corpus-out/openrocket-library-nose-columns.json`. The report's last part lists each such
flight, swapped or skipped with its reason. Two library flights qualify, and both are swapped. They
keep HPR Sim's own thrust and mass, since the library holds no record of OpenRocket's against time.
So this is not [the tangent-ogive nose's line](../accuracy.md#the-tangent-ogive-noses-line) of the
private collection, which is taken on OpenRocket's.

Above Mach 1, OpenRocket's column is far below HPR Sim's pressure drag of the nose ([OpenRocket's
issue #3391](https://github.com/openrocket/openrocket/issues/3391)). On [the public
probe](../physics/aero.md#a-tangent-ogive-past-mach-1-beside-openrocket-2412), OpenRocket's is 0.9%
to 48.4% of HPR Sim's from Mach 1 to 1.3, and under 1% at Mach 1.3, 1.5 and 2. Flown on that column,
HPR Sim has less drag and climbs higher. On `C06/1` the column alone moves the apogee from −0.53% to
+9.45%. OpenRocket's whole drag reads +1.11%, so the rest of its drag takes back most of what its
nose gives away. What makes up that rest isn't traced.

That holds for one flight, not for the library. `C03/5`, transonic, moves only from −7.12% to −6.40%
with the column. HPR Sim's pressure drag of the nose is checked against measured ones past Mach
1.24, and a measured tangent ogive drags far more than OpenRocket's ([a nose's drag against measured
ones](../physics/aero.md#a-noses-drag-against-measured-ones)).

The drag curves are OpenRocket's numbers for private designs, so they stay in the gitignored
`corpus-out/` with the other records.

#### `C03`, and a cause in the drag

`C03`'s five flights are the only private ones more than 5% from OpenRocket's in apogee. All five
read low, the flattering side for a waiver's ceiling: the real rocket may climb higher. Flown again on
OpenRocket's own drag, as [above](#a-supersonic-flight-and-a-cause-in-the-drag), all five come within
0.04% in apogee. So the gap is in the drag coefficient:

| flight | apogee $\Delta$ | largest speed $\Delta$ | apogee $\Delta$ on OpenRocket's drag | largest speed $\Delta$ on OpenRocket's drag |
|---|---:|---:|---:|---:|
| `C03/1` | −7.43% | −3.54% | +0.02% | +0.12% |
| `C03/2` | −6.49% | −2.27% | +0.01% | +0.05% |
| `C03/3` | −7.31% | −3.94% | +0.03% | +0.04% |
| `C03/4` | −6.09% | −1.66% | +0.03% | +0.02% |
| `C03/5` | −7.12% | −4.03% | +0.01% | +0.04% |

OpenRocket's parachute opens 0.08 s early on `C03/3` and 0.40 s early on `C03/4`. That lowers its
apogee, so it can't be why HPR Sim reads low. On those two, the apogee on OpenRocket's drag is compared
with OpenRocket's flight with nothing deployed.

The gap used to be smaller, −4.72% to −2.00% on three of them
([ADR-491](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0491-the-flat-base-held-to-its-measurements.md)). HPR Sim then took the motor case's area off the base while
a motor burned, and the drag missing there hid part of it. It now keeps the whole base, as OpenRocket
does. What still differs at the base is the coefficient. HPR Sim's is higher than OpenRocket's below
about Mach 0.5 and lower past it, and is set on a full-scale measured base
([The flat base](../physics/aero.md#the-flat-base); [the decision][adr-491]).

Flown once more with OpenRocket's base coefficient in HPR Sim, in a copy of the program that isn't kept, the five
read 5.44%, 6.88%, 4.84%, 3.72% and 7.44% low, in the table's order. So the coefficient makes 2.0 to 2.5 points
of the gap on the three that stay below Mach 0.8. On `C03/2` and `C03/5`, which pass it, it takes 0.3 to 0.4 points
off. Most of the gap is in other parts of the drag.

This compares two codes. It says the gap is in the drag, not which drag is right.

[adr-491]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0491-the-flat-base-held-to-its-measurements.md
[adr-072]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0072-hprs-flights-of-the-private-library-under.md
[adr-095]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0095-the-single-pre-1-9-override-flag-read-as.md

### Stored simulations in the reference library

`cargo xtask ork`, over the 73 readable files, on October 24, 2026:

| quantity | count |
|---|---|
| stored simulations | 174, in 61 documents: 139 `uptodate`, 17 `external`, 11 `outdated`, 7 `notsimulated` |
| stored reference screen | 91 eligible, 83 excluded: 47 inconsistent, 17 external, 11 outdated, 7 not-simulated and 1 missing simulator; only the 91 may enter a stored-data reference denominator (the count of runs used to calculate a reference statistic) |
| HPR Sim reproduction screen | of those 91, 82 can be reproduced when [OpenRocket's database](#motors-in-the-reference-library) is supplied (1 without it); 9 can't, because their configuration can't be flown |
| with launch conditions | 173; 129 state the wind's direction, and 135 launch into the wind |
| atmosphere | 172 `isa`, 1 not written |
| with a summary | 162 |
| with a time series | 142, over 176 stage branches and 97,541 rows |

The screen counts are separate from the unconditional census below. Conditions, summaries, time
series, branches, rows and events are counted across all 174 stored simulations, including runs
that fail either screen. The counts are an as-of snapshot of this private corpus, not a universal
property of every OpenRocket file.

How the stored-result policy was decided is in [the stored-results decision][adr-065]. The
underlying read-back policy is in [the read-back decision][adr-057].

[adr-065]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0065-stored-results-are-references-only-when-current.md
[adr-062]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0062-fins-and-rail-buttons-against-openrocket-roll.md
[adr-057]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0057-a-ork-designs-stored-simulations-read-back-as.md

## Writing the file back

What the simulator keeps that it doesn't model, how it writes a `.ork` with it, and what it does not read yet.

### What the simulator keeps for writing the file back

**In short.** HPR Sim's design does not model some of what a `.ork` holds. This covers a parallel
stage it can't read, OpenRocket's 3D-view settings, a simulation's plug-ins, a part's color, a material's
group. HPR Sim keeps each whole, beside the design, in an *extension* (a named slot for data
another program wrote) called `x-openrocket`. Each is kept at a path that leads back to where it
was. So writing the file back out puts it back
([writing a `.ork` back out](#writing-a-ork-back-out)). What was kept on a part goes back on that
part, found by its id, even after the design is edited. A design whose rocket is missing parts
this way says it is **reduced**. The flag is on the design, not on its rocket, so check it before
using the rocket on its own.

Four kinds of thing are kept: parts, sections, tags and attributes. A tag or attribute is kept
for one of two reasons: no reader asked for it, or the reader that asked dropped what it says.

- **Parts** HPR Sim does not read:
  - a parallel stage outside a body tube, or on a rocket of several stages
    ([Parallel stages](#parallel-stages), [the parallel-stage lesson](../decisions-and-roadmap.md#l66));
  - a pod set it cannot lay out ([Pods](#pods));
  - a part HPR Sim cannot give an honest shape ([above](#what-is-left-out-and-why));
  - a tag it has never seen.
- **Sections** of the document HPR Sim does not read:
  - `<photostudio>` (the 3D view);
  - `<docprefs>` (the design's own materials);
  - anything else beside `<rocket>` and `<simulations>`;
  - the parts of a stored simulation beyond its conditions and results, such as an `<extension>`.
- **Tags** no reader asks for, inside a part, stage or stored simulation HPR Sim does read, or
  inside a tag it does read:
  - a part's color (`<appearance>`);
  - a catalog preset, a comment, or a wind's standard deviation;
  - a drag coefficient stated on the `<rocket>` element itself;
  - a tag HPR Sim has never seen.

  HPR Sim records every tag its readers ask for while it reads a file, so a tag is kept when
  nothing asked for it.
- **Tags a reader asks for and then drops** are kept too, because the design does not hold what
  they say. Examples:
  - an override on a pod set that holds nothing;
  - a ring written as a row of three;
  - a tube fin set of more than eight tubes;
  - a fin section or finish HPR Sim has no reading for;
  - the older of two names for one value when the two disagree.

  A value HPR Sim reads exactly, such as a fin set's count, is not kept.
- **Attributes** no reader asks for, on an element HPR Sim does read: a material's `group` and an
  event's `id`. Another is the reference an angle or radius offset is measured from. HPR Sim does
  not read that yet but for a pod set's `radiusoffset` ([Pods](#pods);
  [issue #145](https://github.com/nrdptel/fusionspace-eridanus/issues/145)). An attribute whose
  value a reader drops is kept too, such as a material's declared kind where the part needs another.

**A kept value goes back as it was.** When the design is written out as a `.ork` again, each kept
tag goes back. It takes the place of anything the writer would have written under that name from the
design. Take a ring written as a row of three. HPR Sim reads one ring and warns, and the file it
writes still says `<instancecount>3</instancecount>`. So OpenRocket reads the rings the original
had. Reading the written file gives the same warning. As with the original, that warning means HPR
Sim doesn't fly the rocket's configurations. That is because only a rocket read without such a
warning flies
([the decision on which rockets fly](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0055-m3-1c-split-and-the-motors-a-ork-flies-its-own.md)).
A rail button's screw height was this page's example until
[the screw-head work](../decisions-and-roadmap.md#m4-5i). The design holds it now
([`RailButton::screw_height_m`](../api/hpr_design/parts/struct.RailButton.html)), and the writer
writes `<screwheight>` from the design.

Each is kept with its **path**, such as `openrocket/rocket/stage[0]/bodytube[1]/podset[0]`: the
podset that is the first part inside the second part of the first stage. A part counts among all
the parts beside it, since their order is where they stack. A tag's step starts with `@` and
counts only among the tags of its own name. `openrocket/rocket/stage[0]/nosecone[0]/@appearance[0]`
is that nose cone's first `<appearance>`, wherever it stood. A tag inside it adds another,
such as `…/@wind[0]/@gusts[0]`. A section counts the same way. A tag that belongs to one
configuration, by its `configid`, names it. It counts only among that configuration's tags of its
name: `…/@deploymentconfiguration(b)[0]`. OpenRocket reads no meaning into
the order of tags. Counting by name lets an export put each tag back without knowing where
it stood ([the decision on writing from the design](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0109-m3-2-split-and-a-ork-written-from-the-design.md)). An attribute is kept with
the path of the element it was on, its name and its value. The function `hpr_io::ork::element_at`
follows a path back to the element.

**Found by its part, not its place.** A path says where something was in the file that was read.
An edited design can hold another part in that place. So the extension also has a list,
`owners`, of the stages and parts that kept things lie on: each part's id and the path it was read
at. Writing the file back, what was kept on a part goes on the part with that id, wherever the
design has it now. An example:

- A tube holds a row of three rings, its `<instancecount>` kept, and a second ring after it.
- Insert a ring before the row. The row is now the second part in its tube, and it still gets its
  count of three. The new ring gets none.
- Before [issue #1240](https://github.com/nrdptel/fusionspace-eridanus/issues/1240) was fixed, the
  count went on the new ring, the first part in the tube now. OpenRocket read three new rings and
  one row.

What was kept on a part is left out with a warning, rather than put on another part, when the
part is gone (taken out, or given another id), is another kind of part now (a ring turned into a
tube), or was not written (a parallel stage hung on no body tube). The test
`a_kept_tag_follows_its_part_by_id_or_is_left_out_with_a_warning` in `hpr_io::ork::export::tests`
pins the example and the first two cases, and `a_parallel_stages_kept_parts_and_its_place` the
third. What is kept on the rocket itself or in a stored simulation lies on no part, and goes back
by its path. A document saved before the list existed has none, and puts every kept thing back by
its path, as before.

The extension is written under its namespace when the design is saved as JSON, and reads back
unchanged. The test `hpr_io::ork::tests::unknown_content_round_trips_through_x_openrocket` checks
both, and that each kept element is the one at its path in the file:

```rust
let json = serde_json::to_string(&design.extensions).expect("JSON");
assert!(json.starts_with(r#"{"x-openrocket":"#), "{json}");
let back: Extensions = serde_json::from_str(&json).expect("read back");
assert_eq!(back, design.extensions);
```

**What is not kept.** The text of a second copy of a tag a reader takes once by name. A reader asks
for a tag by name and uses the first copy. So the second's own value is taken as read, though its
attributes and anything unread inside it are kept. A fin tab's `<tabposition>` is the exception:
the last copy is the one read, as OpenRocket applies it ([a fin tab's place](#a-fin-tabs-place)),
and its word is kept to write it back. 13 fin tabs in the library carry a second copy. That text, and everything else, is still in the document itself, which
HPR Sim keeps whole when it opens a file ([the whole-document decision][adr-051]).
A part's `<subcomponents>` is another exception: every copy is read, as OpenRocket 24.12 reads them,
so no part inside a second one is lost.

#### Kept in the reference library

`cargo xtask ork`, over the 73 readable files, on October 5, 2026, after
[the change that read parallel stages](../decisions-and-roadmap.md#m4-5m):

| quantity | count |
|---|---|
| parts kept | 1, in 1 reduced design: the parallel stage directly under the rocket in `demo-quirks.ork` ([Parallel stages](#parallel-stages)). There were 3, in 3, before parallel stages were read. On 2026-09-23 there were 17, in 10; pods ([Pods](#pods)), tube fins ([Tube fins sized from the body](#tube-fins-sized-from-the-body)), a tube coupler and 2 freeform fin sets on a nose cone ([Fins on a nose cone or a transition](#fins-on-a-nose-cone-or-a-transition)) are read since |
| sections kept | 87: 42 `<photostudio>`, 36 `<docprefs>`, 9 simulation `<extension>`s |
| tags kept | 1,857, most often a part's `<appearance>` (309), `<radialdirection>` (170), `<instanceseparation>` (159), a wind's `<standarddeviation>` (129) and `<preset>` (127). None of them is a value a reader drops; 16 were, rail buttons' `<screwheight>`, before [M4.5i](../decisions-and-roadmap.md#m4-5i) read it into the design. Parts' drag overrides, 2 with their 2 flags before [M4.5h](../decisions-and-roadmap.md#m4-5h) (a part's drag override), are read into the design since |
| attributes kept | 3,209, most often an event's `id` (1,623), a material's `group` (594), an active stage's `number` (201) and a stored branch's optimum altitude and its time (168 each) |
| kept elements and attributes found again at their path | 5,154 of 5,154 (the survey fails if one is not) |

[The decision record][adr-058] says how this was decided.

[adr-058]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0058-what-a-ork-holds-that-hpr-does-not-model-kept.md
[adr-064]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0064-clusters-fillets-and-unread-parts-remain-visible.md
[adr-096]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0096-fin-fillets-and-an-automatic-radius-inside-a.md
[adr-097]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0097-a-cause-in-the-drag-sized-by-hpr-flying.md
[adr-098]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0098-a-tube-fin-sets-automatic-radius-read-as.md
[adr-099]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0099-tube-fins-flown-as-ring-wings.md
[adr-075]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0075-a-cluster-is-one-tube-repeated-and-a-motor-in-it.md
[adr-076]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0076-a-ork-files-ignitions-and-one-powered-separation.md

### Writing a `.ork` back out

**In short.** `hpr_io::ork::export` writes a design as a `.ork` file for OpenRocket 24.12. The file
uses schema version 1.10 (the file-format version OpenRocket 24.12 writes), and is zipped with the design
as `rocket.ork`, as OpenRocket packs one. It writes from HPR Sim's design alone, not from a copy of
the file it came from. So a design built in HPR Sim is written the same way. One exception: a value
kept from the original file is written as the file had it, even after the design is edited, as
long as its part is still in the design as the same kind of part. Read
back, the written file gives the same design, bit for bit, for each of the 73 designs HPR Sim
reads. They are among the `.ork` files the checks use ([which files](#checked-in-openrocket)).
Some of those files are other people's private designs, so the counts are published but those
files are not. OpenRocket 24.12 opens every written file whose original it opens. It flies each
configuration it can fly (151) to the original's apogee within 0.002%. The largest difference is
0.0001%.

The written file is not a copy of the original. It is laid out afresh, and it states some values
the original left to OpenRocket's defaults, such as each part's roll angle. Its root's `creator`
attribute names the program that wrote it, its version and its designation in the FusionSpace
product system. Every file HPR Sim writes does this:
`creator="FusionSpace HPR 0.2.3 · FS-ACHERNAR · SW · TOOL 001"` (`hpr-sim` before release 0.1's
rename; a file with that `creator` still reads).
The measurements above were remade with files written in this form: OpenRocket
opens and flies them within the same bar.

**How it is written.** Each part of the design is written as the tags HPR Sim reads it from. What
HPR Sim keeps but doesn't model goes back where it was
([what HPR Sim keeps](#what-the-simulator-keeps-for-writing-the-file-back)). A parallel stage
HPR Sim can't read goes back in its place among the parts. A part's color goes back in the part,
and a simulation's plug-in in the simulation. A value HPR Sim read and dropped goes back as the file wrote it. A ring written
as a row keeps its `<instancecount>`, even though HPR Sim reads one ring. A parallel stage HPR Sim
read goes back inside its body tube ([Parallel stages](#parallel-stages)). Two functions do the
work:

- `export::document(&design)` gives the document, with a warning for anything kept that has no
  place any more.
- `export::write(&design, &attachments)` gives the file's bytes. The attachments are the
  original's other zip entries (`OrkFile::attachments`), such as a preview image. It refuses a
  design that [keeps too much](#what-a-design-holds-and-repeats) of its source file. It also refuses
  one with a `configid`, `<id>` or event word over 256 bytes, which HPR Sim's own reader would
  refuse in the file. A `.hpr` can hold such a word.

The API reference has a worked example
([`hpr_io::ork::export`](https://hpr.fusionspace.co/api/hpr_io/ork/export/index.html)).

**Seven mistakes of Loft's exporter** ([Loft](../glossary.md#loft-lesson) is the project before
this one) are pinned by two tests, `round_trip_keeps_delays_ignition_conditions_and_override_flags`
([L67](../decisions-and-roadmap.md#l67)) and `fin_points_clusters_and_floats_round_trip_exactly`
([L68](../decisions-and-roadmap.md#l68)), in `hpr_io::ork::export::tests`. They run on invented
designs, as does a third test holding a small design's written document to one worked out by
hand:

| Loft wrote | HPR Sim writes |
|---|---|
| a plugged delay as 0 s | `none`, which reads back as plugged |
| ignition only for the whole mount | each configuration's own ignition event and delay |
| no launch conditions | every condition of every stored simulation |
| masses it had worked out, as overrides | only the overrides the design has, with their flags |
| a freeform fin as a trapezoid of the same area | every point of the outline |
| a cluster without its scale and rotation | the cluster's pattern, scale and rotation |
| each number to six decimals | the shortest number that reads back to the same bits |

**Numbers to the last bit.** A length of 0.1 + 0.2 meters is written `0.30000000000000004`,
because `0.3` would read back as a different number. Angles are stored in radians and written in
degrees. The writer picks the shortest number of degrees that converts back to exactly the stored
radians: a fin set at 45° is written `45`.

**What OpenRocket insists on.** These were found by opening written files in OpenRocket 24.12, and
flying them ([checked in OpenRocket](#checked-in-openrocket)). Reading a file back in HPR Sim is not
enough. Before the last of these was found, every design read back the same. Yet one of
OpenRocket's own examples flew 0.6% to 0.9% low and a private design 10% to 11% low.

- An id that isn't a UUID (a 36-character code such as `0f0e0d0c-0b0a-4900-8800-070605040302`)
  makes OpenRocket refuse the whole file. So such an id is left out, and OpenRocket gives the part
  one of its own. A part the file gave no id reads back with the same id HPR Sim made up for it.
- OpenRocket reads an inner tube's roll angle, and a parachute's or a mass's, only under the older
  tag `radialdirection`. So they are written under that tag.
- OpenRocket applies a part's catalog preset (`<preset>`, a maker's part number) when
  it reads that tag. It applies it over the sizes and material it has read so far. HPR Sim keeps the tag without
  reading it, and writes it first, after the part's name and id, as OpenRocket does. Written
  after the part's own sizes, it had OpenRocket fly the catalog's part instead: one design flew
  11% low.

**What is still lost.** None of these happens in the reference library:

- A tag the file leaves out, where HPR Sim assumes a value (a radius with nothing to take, a missing
  wall or density). The written file states the assumption, so reading it again no longer warns.
- A second motor in one mount for one configuration. The writer warns of it: a `.ork` holds one
  motor a mount, so the first is written.
- A delay of zero or plugged, which a RASP file's `0` can mean. A `.ork` has no word for it, so it
  is written `none`, plugged, with a warning: a device set to open on the motor's charge never
  opens in OpenRocket.
- A motor edited in the design's flown configurations alone. The file is written from the design's
  other list of motors, `motors.configurations`, with a warning for each mount where the two differ
  in anything HPR Sim flies, the thrust curve included
  ([what the `.hpr` format leaves out](hpr.md#what-is-not-there-yet)).
- A configuration with no id, or one declared twice.
- Simulation rows and events HPR Sim left out on reading.
- The text of a second copy of a tag ([above](#what-the-simulator-keeps-for-writing-the-file-back)).

After an edit to the design, a kept tag's text still wins over the edit. Change a ring written as
a row in HPR Sim and its original `<instancecount>` is written as it was. A tag kept on a part goes
back on that part, found by its id, however the parts were moved. It is left out with a warning
when that part is gone or of another kind now
([what the simulator keeps](#what-the-simulator-keeps-for-writing-the-file-back)). A rail button's screw height is the
design's since [the powered-pods milestone, which weighed rail-button screw heads](../decisions-and-roadmap.md#m4-5i), so an edit to it is written.

**Checked on the reference library.** `cargo xtask ork` writes every design out, reads it back,
compares the two, and writes the design read back once more. It fails on any difference. On
September 29, 2026:

| quantity | count |
|---|--:|
| designs written | 73 |
| read back as the same design | 73 |
| written again the same, byte for byte | 73 |
| export warnings | 0 |

```bash
cargo xtask ork                             # counts, and fails if a design comes back different
cargo xtask ork --export corpus-out/written  # also saves each written file, by the original's path
```

[The decision record][adr-109] says how this was decided.

[adr-109]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0109-m3-2-split-and-a-ork-written-from-the-design.md

#### Checked in OpenRocket

**In short.** OpenRocket 24.12 flew each design twice: as the original file, and as HPR Sim's export
of it. Every export opened where its original did, and every
[configuration](../glossary.md#configuration) that flew both ways reached the same apogee within
0.002%. Both flights are OpenRocket's, so this checks the file HPR Sim writes, not HPR Sim's physics.
How HPR Sim's own flights compare is in
[HPR Sim's flights against OpenRocket's](#the-simulators-flights-against-openrockets). HPR Sim
itself flies a written file exactly as it flies the original, since it reads back the same design.

**The files.** The check uses every `.ork` file the survey (`cargo xtask ork`) finds:

| where | files |
|---|--:|
| the example designs that ship with OpenRocket | 17 |
| the private design library ([the corpus](#openrockets-flights-of-the-private-designs); the report's row ending `imported/loft-fixtures`) | 27 |
| other `.ork` files under `refs/`, mostly Loft's and Debrief's test designs ([listed above](#openrockets-flights-of-the-private-designs); the report's *elsewhere under refs/*) | 31 |
| all | 75 |

HPR Sim reads 73 of them; the other two are malformed XML, which OpenRocket refuses too.
OpenRocket's examples and most of the other files are public.

**How they are flown.** Each flight takes its launch conditions from the file's
[first stored simulation](#what-openrocket-last-did-stored-simulations), or OpenRocket's defaults
when it has none. Each flight is in calm air, with random seed 1. A configuration passes when the
export's apogee is within 0.002% of the original's. The roadmap's bar for
[writing `.ork` files](../decisions-and-roadmap.md#m3-2) was 0.5% until
[a decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0286-the-2026-10-20-review-the-export-bar-tightened.md)
set it at about four times OpenRocket's own spread (below). A bug an earlier `.ork` writer had was
rounding every number to six decimals. A writer that did so passed 0.5% but fails 0.002% on 20 of
the 55 public example configurations. That check was a one-off, recorded in that decision and not in
the committed report. The bar is a margin measured on these designs, not derived and not a bound for
any design. If a new design or OpenRocket release differs by more, the check fails and the cause is
traced. A decision record comes before the bar moves.

| quantity | count |
|---|--:|
| designs | 75 |
| opened as written | 71 |
| opened as exported, of those | 71 |
| designs with a configuration flown both ways | 48 |
| configurations of the opened designs | 169 |
| configurations flown neither way | 18 |
| configurations flown both ways | 151 |
| within 0.002% of the original's apogee | 151 |
| the same apogee to the last bit | 143 |
| largest apogee difference | 0.0001% |

- **Four designs don't open as written.** HPR Sim can't read two of them, so it writes nothing.
  OpenRocket refuses the exports of the other two with the same error as their originals.
- **23 opened designs have nothing to fly.** They have no configuration, or none with a motor.
- **Eighteen configurations fly neither way.** Seventeen have no motor. OpenRocket aborts the
  other one both times, for the same cause.
- **Eight configurations differ, by OpenRocket's own spread.** All eight are in six private designs
  (the report's row ending `imported/loft-fixtures`); the largest is 0.0001%. In those six
  designs, every number in the rocket that the two files share is the same to the bit. The
  originals flown again differ from their own record in 8 of the 151 configurations. One
  configuration flown 45 times (43 in fresh OpenRocket launches) spread over 0.00051%. Both are
  one-off reruns, recorded in the decision that tightened the bar and not in the committed report.
  OpenRocket reports the highest of its time steps (0.05 s on most designs). So a last-bit change
  that moves its step grid moves the reported apogee by millimeters. How many come out the same to the bit
  varies by run: 142 to 144 of 151.

The committed report,
[`openrocket-export-flights.md`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-export-flights.md),
gives these counts by where the designs came from. The flights themselves stay in the gitignored
`corpus-out/`, since they could identify private designs
([OpenRocket's flights of the private designs](#openrockets-flights-of-the-private-designs)).

**Running it again.** It needs Java 17, the OpenRocket jar fetched by `cargo xtask refs fetch`,
and a Python environment at `refs/venv` with JPype. JPype lets the [oracle](../glossary.md#oracle)
scripts drive OpenRocket, as for [OpenRocket's mass](../physics/mass.md#checked-against-openrocket).
Without the private library, the commands fly the public files alone. The two `imported/`
directories in the first command are the private library and one design from Debrief's private
collection, copied into the private flight collection. The scripts walk `refs` whole, so these
commands assume two things. The collection, if present, is a symbolic link to a sibling checkout,
which the scripts don't follow. No checkout of the two older repositories sits under `refs/`. The
comparing commands refuse a record that holds anything else.
The first command flies the originals, and is needed only when `refs/` or the flight scripts
change. The second writes each design back out; the third flies those files; the last compares:

```text
refs/venv/bin/python validation/oracles/openrocket/flights.py corpus-out/openrocket-flights.json \
    refs refs/hpr-sim-fixtures/imported/loft-fixtures refs/hpr-sim-fixtures/imported/debrief-fixtures --jar
cargo xtask ork --export corpus-out/ork-export
refs/venv/bin/python validation/oracles/openrocket/flights.py corpus-out/openrocket-export-flights.json corpus-out/ork-export
cargo xtask ork-export-flights
```

The last command stops with an error when the flights are stale, that is, when:

- HPR Sim would now write different files;
- an original has changed since it was flown; or
- the two sets of flights used a different OpenRocket or different scripts.

With `--check`, it compares its result
with the committed report instead of writing it.

### What is not read yet

A parallel stage is kept, not modeled
([what HPR Sim keeps](#what-the-simulator-keeps-for-writing-the-file-back)), in two cases. One is on
a rocket of several stages on the axis. The other is anywhere but inside a body tube. A parallel
stage inside a body tube on a rocket of one stage on the axis is read and flown
([Parallel stages](#parallel-stages)). So are pods ([Pods](#pods)).

Keeping the whole document pays off when HPR Sim meets a part it does not model. It can say so and
carry the part's own XML along untouched in `x-openrocket`. It does not drop the part silently, the
way Loft did with pods and parallel stages. The writer puts that XML back where it
was ([writing a `.ork` back out](#writing-a-ork-back-out)). [The decision on unread parts][adr-064]
confirms that the reduced flag and this preserved content are the current rule for b4, not a hidden
mass estimate.

[adr-061]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0061-what-a-ork-leaves-unsaid-read-as-openrocket.md
