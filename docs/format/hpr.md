# The HPR design format (`.hpr` and `.hprz`)

This page describes the HPR design format, FusionSpace HPR's own open JSON format for rocket
designs, and how to convert, read and write it.

An `.hpr` file is a rocket design written as one JSON document in the HPR design format. The format
is FusionSpace HPR's own, open and described by a published [JSON Schema](#the-schema). It holds
everything HPR Sim reads from an OpenRocket `.ork`. That includes the rocket's parts, every motor
[configuration](../glossary.md#configuration), when each parachute opens and each stage separates,
and the simulations the file stored. It also carries what the file holds that the simulator doesn't
model. Beyond that, it holds the other files inside the `.ork`, such as an embedded thrust curve or a
decal image. It is plain text, so a design can be kept in git and a change to it reads as a small diff.
A `.hprz` is the same document in a zip archive, with other files beside it, such as the design's
flight logs and photographs ([the container](#the-container-hprz)).

**What works today:** `hpr convert` turns a `.ork` into a `.hpr` or `.hprz` and back. `hpr sim`
flies a `.hpr` or `.hprz` as it flies the `.ork` ([reading and writing one](#reading-and-writing-one)).
A document of the older version 0.1 is migrated when it is read. Rust programs can do all of this
through the `hpr_format` library. TypeScript and Python programs can do it through types generated
from the schema, each with a reader that checks a document
([TypeScript and Python](#typescript-and-python)).

> **How far to trust it.** A copy of what was read. Converting keeps everything the simulator read
> from the `.ork` except the reader's warnings. This project's checks use 75 `.ork` files and read
> 73. Each of the 73 goes `.ork` → `.hpr` → `.ork` and comes back as the same design, bit for bit,
> and as the `.ork` the simulator writes from the original, byte for byte
> ([close to the original, not the same](ork.md#writing-a-ork-back-out)). Of the designs' 170 motor
> configurations, the 161 that fly each reach the same apogee, bit for bit, all three ways. These
> counts include private designs; the automatic checks repeat the checks, not the counts,
> on 17 public ones ([checked on real designs](#checked-on-real-designs)).

**Keep your `.ork` too.** The format is version 0.2, and while its major number is 0 it can still change.
A document of version 0.1 still reads, but version 0.1 didn't record whether the rocket's airframe was read
exactly as written. When the document can't show it either, `hpr sim` refuses to fly another motor
in it until the `.ork` is converted again ([versions](#versions)).

## The file

What the format is called, what a document holds, and the zip container that carries other files beside it.

### Its names: extension, format id and media type

| name | value | where it is used |
|---|---|---|
| extension | `.hpr`, and `.hprz` for [the container](#the-container-hprz) | the file's name; `hpr convert` and `hpr sim` choose the format by it |
| format id | `hpr-design` | every document's `format` key |
| media type | `application/vnd.fusionspace.hpr+json` | a `.hpr` file served over the web, or named by an app that opens it |

The media type is FusionSpace's ([the decision on FusionSpace HPR's public names](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0199-the-2026-10-07-fusionspace-hpr.md)
§4). It is in the vendor tree of [RFC 6838](https://www.rfc-editor.org/rfc/rfc6838) with the `+json`
suffix, since a document is JSON any JSON tool reads. It isn't registered with IANA. Rust programs
take it from `hpr_format::MEDIA_TYPE`. A `.hprz` has no media type of its own yet; as a zip
archive it is `application/zip` to a program that doesn't know it.

### What a document holds

A document is an object with nine keys, always written in this order:

| key | what it holds |
|---|---|
| `format` | always `"hpr-design"`, so a program can tell a design from any other JSON |
| `version` | the format's version, `"0.2"` |
| `provenance` | the program that wrote it (`tool`), that program's own version (`tool_version`, the simulator's version, not the format's) and its designation in the FusionSpace product system (`designation`, `"FS-ACHERNAR · SW · TOOL 001"`, or `"FS · SW · TOOL 005"` in a document an earlier build wrote; absent in a document written before it was added); the format and SHA-256 of the file the design came from; and, if the design's airframe was not read from that file exactly as written, why not. Converting a document again names the program that converted it, and keeps the source as it was |
| `rocket` | the stages and their parts, with every motor configuration that flies |
| `motors` | every motor configuration, flown or not, with why one is not |
| `recovery` | when each parachute and streamer opens, and when each stage separates |
| `simulations` | the simulations the source file stored, with their conditions and results |
| `extensions` | what the source file holds that the simulator doesn't model, kept for writing it back |
| `source_files` | the source file's other files, such as a `.ork` archive's embedded thrust curves and decal images |

Every number is in SI units, and a key says its unit where it has one: `length_m` is meters,
`kg_m3` kilograms per cubic meter. A [SHA-256](https://en.wikipedia.org/wiki/SHA-2) is a
fingerprint of a file's bytes: it names the source without giving its path or name, which can
name a person. Here is the start of the
[stable trainer](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/loft-demo/demo-stable.ork),
one of the public demonstration designs from [Loft](../glossary.md#loft-lesson), the project
before FusionSpace HPR, as a document:

```json
{
  "format": "hpr-design",
  "version": "0.2",
  "provenance": {
    "tool": "FusionSpace HPR",
    "tool_version": "0.2.3",
    "designation": "FS-ACHERNAR · SW · TOOL 001",
    "source": {
      "format": "ork",
      "sha256": "199f71f9fc774d5f7f29df70ecac94d8ad46e682a001ef7e67b144970934a234"
    }
  },
  "rocket": {
    "name": "Loft Demo 38mm — stable trainer",
    "stages": [
      {
        "id": "10f70005-0000-4000-8000-000000000002",
        "name": "Sustainer",
        "components": [
          {
            "id": "10f70005-0000-4000-8000-000000000003",
            "name": "Nose cone",
            "part": {
              "nose_cone": {
                "shape": {
                  "kind": "ogive",
                  "radius_ratio": 1.0
                },
                "length_m": 0.25,
                "base_radius_m": 0.019,
```

A stage strapped beside the airframe, such as a pair of boosters, is a *parallel stage*. It comes
in `stages` after the stage it hangs on. Its optional `parallel` key holds:

- the id of its body tube (`on`);
- its place along that tube (`position`);
- its copies (`pods`), laid out as a pod set's.

A stage on the axis leaves `parallel` out, so a version 0.2 document written before it reads
the same ([Parallel stages](../physics/design.md#parallel-stages)).

A stage can carry mass beyond what its parts weigh, such as glue and paint: its optional
`added_mass` key holds the mass (`mass_kg`) and, when it has one, its station aft of the stage's
forward end (`cg_aft_m`). A stage with none leaves the key out, so a version 0.2 document written before it
reads the same ([A stage's added mass](../physics/design.md#a-stages-added-mass)).

A stage's overrides say what it weighs and where it balances, and its optional `override_rule` key
says how they set its inertia: `"rescaled"` (the default, left out) scales and moves the stage as
one body, and `"parts_in_place"` leaves its parts where they are, as OpenRocket weighs a single
stage. The `.ork` reader gives `"parts_in_place"` to a stage whose override covers its parts; a
design written by hand keeps `"rescaled"` unless it asks. Under `"parts_in_place"` the mass an
override adds sits at the stage's center and adds no inertia, so if that mass is really spread
along the stage, the inertia reads low, by about the mass ratio (5 times for a 2 kg mass override over 0.40 kg of parts). A
0.2 document written before the key reads the same ([A stage's rule](../physics/design.md#overrides)).

A motor that flies is written out in full, its thrust curve included, so a document flies with no
motor database. That has a consequence for sharing. When a program supplies curves from a motor
database, as this project's checks supply OpenRocket's, the document holds those curves.
OpenRocket's database publishes no terms for reusing them
([where the curves come from](ork.md#motors-in-the-reference-library)). Check before sharing such a
document.

The source file's other files are under `source_files`, in the order the file held them. A text
file, such as an embedded thrust curve, is written as its text. Any other file, such as an image, is
written in [base64](https://www.rfc-editor.org/rfc/rfc4648#section-4), a standard way to spell
bytes with 64 printable characters. A `.ork` written from the document puts every one back.

**Why the airframe's reading is recorded.** Some `.ork` rockets aren't read exactly as written: a
part is left out, a value dropped, or a size assumed. The simulator flies none of their motor
configurations, and `hpr sim` won't fly another motor in them either. A `.ork` written back from the
document spells out every assumed value, so reading it again can't tell that anything was assumed.
The document therefore records the reason, as `provenance.source.airframe_not_as_written`, and
`hpr sim` reads it from there.

**What the document doesn't keep: the `.ork` reader's warnings.** `hpr convert` prints them once,
when it reads the `.ork`; `hpr sim` prints them for a `.ork` but not for a `.hpr` or `.hprz`.

### The container (`.hprz`)

A `.hprz` file is a zip archive holding a design and the files that go with it: flight logs,
results, photographs, anything. Its first entry, `design.hpr`, is the design exactly as a `.hpr`
file, so unzipping a container gives a `.hpr` any reader of the format takes. Every other entry is
an attachment, kept byte for byte, under its name, in its order.

- **Names are relative paths**, with `/` between folders, such as `logs/flight-1.csv`. No part of a
  name may be empty, `.` or `..`. A name holds no `\`, `:` or control character. So no name can
  climb out of the folder a container is unpacked into. No attachment may be named `design.hpr`, in
  any mix of capitals, nor sit in a top-level folder of that name (`design.hpr/notes.txt`).
- **Names that would unpack as one file are refused.** Two names the same but for capitals, and a
  name that is also another's folder (`logs` beside `logs/a.csv`), are such cases. For Windows, a
  part ending in `.` or a space is refused. So is a part named as a device (`CON`, `NUL`, `COM1`
  and the like, with or without an extension). No part of a name is longer than 255 bytes, the most
  common file systems' limit. Capitals are compared as Unicode maps them, which also takes `ß` for
  `ss`, so `straße.csv` beside `strasse.csv` is refused though Windows would keep both. Two
  spellings of one accented letter are refused too, as macOS would merge them. `é` can be written as
  one character or as `e` followed by a combining accent. The names are compared with every accent
  written the second way
  ([Unicode's canonical decomposition, NFD](https://unicode.org/reports/tr15/)). The refusal names
  both spellings, with the combining accent written out (`cafe\u{301}.txt`), since the two look
  alike on screen.
- **At most 256 MiB, unpacked.** The design and its attachments together hold no more. The
  simulator refuses to write a bigger container, and to read one, so a small, hostile archive can't
  fill memory.
- **The same design and files give the same bytes.** Every entry is compressed with deflate, zip's
  usual method, and dated 1 January 1980, zip's zero date, never the clock. (This holds for one
  build of the simulator; another deflate library could give other bytes that read back the same.)
- **Reading is held to the same rules**, so a container made by another program is refused with the
  reason rather than half read. The reader checks every name before it unpacks anything. It takes
  the design wherever the archive holds it. It passes over a folder's own entry, which some zip
  tools write, as long as the entry is empty. It refuses a symbolic link. It refuses a name beyond
  plain ASCII that isn't marked as UTF-8 (each entry carries a flag for it). It also refuses a name
  that is marked but isn't valid UTF-8. It refuses two entries of one name, which the zip library
  the simulator uses would otherwise read as one, dropping the other without a word. A refused link
  or name is quoted in the message. To get past a name refusal, rename that file inside the archive
  to plain ASCII. Or pack the archive again with a tool that marks UTF-8 names.

A `.hpr` has no place for attachments, and a `.ork` keeps only the source file's own. So
`hpr convert` names each attachment it leaves out, as a warning.

## Reading and writing one

`hpr convert` takes a design between `.ork`, `.hpr` and `.hprz`, choosing each format by the file's
extension ([`hpr convert`](../cli.md#converting-a-design)):

```bash
hpr convert my-rocket.ork my-rocket.hpr
hpr convert my-rocket.hpr my-rocket.hprz --attach flight-1.csv --attach pad.jpg
hpr sim my-rocket.hprz
```

`--attach` puts each file at the top of the container, under its file name; a Rust program can
use folders. In Rust, the `hpr_format` library does each step
([API reference](https://hpr.fusionspace.co/api/hpr_format/index.html), with worked
examples):

| function | what it does |
|---|---|
| `DesignFile::from_ork` | reads a `.ork` into a document |
| `to_json` | writes a document's text |
| `from_json`, `read_json` | read the text back, migrating an older version; `read_json` also says which version it was |
| `DesignFile::to_ork` | writes the `.ork` |
| `container::write`, `container::read` | write and read a `.hprz` |

**Editing a document by hand.** The simulator flies what the document says, and the `.ork` written
from it carries an edit to the airframe, the recovery or the simulations. (`hpr sim` flies the
parachutes and streamers, as it does a `.ork`'s, and its powered separations
([Separation](../cli.md#separation)).) The motors are the exception: they are held twice
([what is not there yet](#what-is-not-there-yet)). `hpr sim` flies the motors under
`rocket.configurations`. The `.ork` writer takes its motors from `motors.configurations`. So change
a motor in both places, and change its `digest` too or take it out, or convert the `.ork` again. A
digest names one thrust curve, and OpenRocket finds a motor by it. Change its
`nozzle_exit_diameter_m` too, if it has one. `hpr convert` warns where it can tell that either is
another curve's. It can't tell when thrust points were edited in place, or when no table it has lists
the digest, so no warning isn't proof that they match.

The simulations OpenRocket stored go back as they were, each with the status the file gave it, usually up
to date, and the old design's apogee. So run each again in OpenRocket after an edit.

`hpr convert` to `.ork` compares the two lists and warns of each difference: a configuration one
list holds and the other doesn't, or a mount whose motor differs in its designation, thrust curve,
case size, ejection delay, ignition or failed tubes. A thrust curve swapped under the same name is
warned of too. The `.ork` is written from `motors.configurations` either way, and no code yet turns
an edited flown motor back into the motor a `.ork` names. To fly another motor in the `.ork`,
change it in OpenRocket and convert that `.ork` again.

**What the `.ork` kept follows its part.** A color or a ring's count in a row, kept from the
`.ork`, goes back on the part with the same `id` (the `id` key of each part), wherever the part is
now: insert parts or reorder them, and each keeps its own. Take a part out, change its `id`, or
turn it into another kind of part, and the writer leaves out what was kept on it, with a warning
naming the part, rather than put it on another. A part you add needs an `id` of its own, and gets
nothing that was kept. The list that does this is `extensions["x-openrocket"].owners`. A document
saved before it existed has none, so what it keeps goes back by its place alone: convert the `.ork`
again before editing such a document
([what the simulator keeps](ork.md#what-the-simulator-keeps-for-writing-the-file-back)).

Any program that checks JSON against a JSON Schema can check an edited document before the
simulator reads it ([the schema](#the-schema)). No other design program reads `.hpr` or `.hprz`
yet.

The text is canonical: there is exactly one way to write a given design. It uses two-space indents,
keys in the order above, and a final newline. So the same design always gives the same bytes.

Before it returns, the writer reads its own text back and compares it with the design. A value JSON
can't carry, such as an infinite number, is refused with an error rather than written as something
else.

### Versions

A version is two numbers, `major.minor`. The reader checks `format` and `version` before anything
else. So a file of another kind or another version is refused with that reason, not with the first
key it doesn't know.

- **A reader takes its own version and migrates older ones.** A migration rewrites an old document
  into the current version's shape, one version at a time. The reader then reads it as a current
  document, so it is held to every current rule. A newer version is refused as "written by a newer
  program". A key the reader doesn't know is refused too. So a document from a later build of the
  simulator, with a key added within the same version, is refused as an unknown key.
- **While the major number is 0**, the current version may change in place only if every document
  already written stays readable, with the same meaning. Any other change takes a new minor version,
  with a migration from the one before. `provenance.designation` was added to version 0.2 this way: it is
  optional, so a document written without it reads as before. The old version's schema stays
  committed, with a document its program wrote, which a test migrates.
- **From version 1.0**, a new minor version only adds, and a change that breaks old documents takes a new
  major version, with a migration.

| from version | to version | what the migration changes |
|---|---|---|
| version 0.1 | version 0.2 | `attachments` is renamed `source_files`, leaving "attachment" to mean a file in a `.hprz`. Whether the airframe was read exactly as written, which version 0.1 didn't record, is worked out from the motor configurations, or marked unknown |

**One time is worked out again on reading.** A document holds when each stage parts and each motor lights,
worked out from its `.ork`'s events. Releases before 0.3 counted a motor's ejection delay from its thrust curve's
last point. It runs from [the burn's end](../physics/motor.md#delays), a median 0.067 s earlier. So where a
stage or an ignition waits on a motor's charge, and the document holds the time one of them saved, the reader works
it out again. A parachute on the same charge then opens at the same instant. A time set by hand
since is kept, unless it is exactly the one they would have saved.

**What the 0.1 migration can't recover.** 0.1 recorded why a `.ork`'s airframe wasn't read exactly
as written only in a motor configuration left out for that reason. The `.ork` reader asks it after
the configuration's motors and before its stages' separation. So a configuration left out for the
airframe gives the reason. A configuration that flies, or is left out only for its separation,
shows the airframe was read as written. When every configuration was left out for an earlier
reason, such as a missing thrust curve, or there is none, nothing shows it. The migration then marks
it unknown, and `hpr sim` refuses to fly another motor in the rocket, saying so. On the 73 designs
of this project's checks, the migration:

- recovers 0 of the 3 reasons, and marks all 3 unknown;
- marks 28 of the 70 designs read as written unknown too, so 31 of 73 in all are unknown;
- gives no wrong answer.

Converting the `.ork` again gives a version 0.2 document that knows. To see whether a version 0.1 document was
marked unknown, convert it to a `.hpr` and look at `provenance.source.airframe_not_as_written`.

The reasons are in two decisions. [The decision on the format and its extensions](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0111-m3-3-the-hpr-design-format-its-extensions.md) set the extensions and the first version policy.
[The decision on the container and migrations](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0112-m3-3b-the-hprz-container-and-migrations.md) added the container and the first migration.

### Extensions and unknown keys

What a source file holds that the simulator doesn't model is kept under `extensions`. It goes in a
namespace: a key that starts with `x-` and names the program the data belongs to. Version 0.2 has
one, `x-openrocket`. It holds the parts, sections, tags and attributes of a `.ork` that the
simulator doesn't read. Each is kept whole with where it was
([what the simulator keeps](ork.md#what-the-simulator-keeps-for-writing-the-file-back)). Its list
`owners` gives each stage and part that a kept thing lies on: the part's `id` and the path it was
read at. That is how a `.ork` written from a document gets them back, each on its own part.

**A key the version doesn't define is refused, not dropped**, anywhere in the document, an unknown
namespace included. A document either reads whole or says why it doesn't. Keeping another
program's namespace as it is waits for a later version.

## The schema

[`schema/format/hpr-design-0.2.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/format/hpr-design-0.2.schema.json)
is the document's JSON Schema. A JSON Schema is a machine-readable description of a JSON document's
keys and types, which many languages can check a file against. This one follows the standard's
2020-12 edition. It is generated from the Rust types by `cargo xtask format` (one of the
repository's development commands), and a test fails if the committed file is stale. Its
descriptions are the types' documentation. It refuses every key the version doesn't define, as the
reader does. The simulator's reader refuses what the schema refuses, such as a
`provenance.source.sha256` that isn't 64 lowercase hexadecimal digits, and names the place. Tests
hold it to the schema on thousands of altered documents
([how the readers are checked](#how-the-readers-are-checked)). The schema can't express a few rules,
so a document can pass the schema and still be refused by the simulator:

- a source file's base64 must decode;
- no two source files share a name;
- a name can't be `rocket.ork` or a folder's;
- every embedded thrust curve must be among the source files;
- `recovery.devices` lists a part once, and `recovery.separations` a stage once: a parachute listed
  twice would open twice, and the landing would read slower than it is;
- no object gives a key twice, in a document of either version;
- `extensions` keeps at most 50,000 elements, attributes and pieces of text of the source file, those
  inside a kept element counted. The most in any `.ork` design at hand is 1,894. A `.ork`
  that keeps more can still be read and flown, but isn't converted to `.ork`, `.hpr` or `.hprz`;
- the whole text holds at most 12,000,000 JSON values, and a version 0.1 document 2,000,000. A value
  is an object, a list, a string, a number, `true`, `false` or `null`. A packed file of 20 kB can hold
  ten million zeros, so they're counted before any is kept. The most any `.ork` design at hand makes
  is 6,135,922, about half the limit, nearly all of them the rows of its stored flights. A larger
  design isn't converted to `.hpr` or `.hprz`: delete simulations, or their stored data, in OpenRocket
  first.
  Version 0.1's limit is lower because its documents are migrated whole in memory. The one at hand
  holds 281.

Version 0.1's schema stays beside this one,
[`hpr-design-0.1.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/format/hpr-design-0.1.schema.json).

### TypeScript and Python

Programs in TypeScript (or JavaScript) and Python can read a document with types generated from the
schema. Each language gets one file, with a reader that checks a document against the schema.
Three limits come first:

- The readers check what the schema checks, not everything the simulator does ([how they are
  checked](#how-the-readers-are-checked)).
- They read version 0.2 only, so copy the file again when the HPR design format's version changes.
- They read designs; they don't fly them. To fly a design from Python, use the `fusionspace-hpr` package
  ([Python](../python.md)).

| language | file | needs |
|---|---|---|
| TypeScript | [`schema/format/typescript/hpr-design.ts`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/format/typescript/hpr-design.ts) | Node.js 22.18 or later to run it as it is, or a TypeScript compiler with `target` ES2020 or later; tested with Node.js 24 and TypeScript 7.0.2 |
| Python | [`schema/format/python/hpr_design.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/format/python/hpr_design.py) | Python 3.11 or later (macOS's own `python3` is Python 3.9: check `python3 --version`), nothing outside its standard library; tested with Python 3.12 and the type checker mypy 2.3.1 |

**Using one in your project.** Neither is a package on npm or PyPI yet: copy the one file into your
source tree. Both are `MIT OR Apache-2.0`, like the rest of FusionSpace HPR.

- TypeScript: the file is an ES module, so your `package.json` needs `"type": "module"`. Where the
  compiler only checks types (`noEmit`), import `./hpr-design.ts` with `allowImportingTsExtensions`,
  as this project's tests do. A bundler, or Node.js running TypeScript as it is, also leaves the
  compiler only checking types. Where the TypeScript compiler itself writes the JavaScript, import
  `./hpr-design.js` under `module: nodenext`. This project's tests
  don't try that.
- Python: put `hpr_design.py` beside your code or on `PYTHONPATH`.
- A reader takes a `.hpr` file's text. For a `.hprz`, unzip it and read the `design.hpr` inside
  ([the container](#the-container-hprz)).

**What the file holds.** A type for every object in the schema, named as the schema names it, with
the schema's descriptions as its comments. The names are `DesignFile` for a whole document, `Rocket`,
`Component`, `NoseCone` and so on. In TypeScript they are interfaces and unions; in Python,
`TypedDict`s (typed dictionaries) and `Literal`s. A document stays plain JSON data: objects and
arrays (dictionaries and lists in Python). So a program can write it back with its own JSON writer.
The simulator reads the result as the same design, but numbers may be spelled differently (`1850`
for `1850.0`). `hpr convert edited.hpr tidy.hpr` writes it back in the simulator's own spelling.
Replace the original with `tidy.hpr` so diffs in git stay small. To check a document your program
built or changed, pass its text through the reader: `readDesign(JSON.stringify(design))` or
`read_design(json.dumps(design))`.

**The reader** is `readDesign` in TypeScript and `read_design` in Python. It takes a document's text
and checks it against the schema, which is copied into the file, before handing it back typed. It
refuses, with a `DesignFormatError`:

- a document of another version: `hpr convert` rewrites an older one, and a newer one needs the file
  from a newer release of FusionSpace HPR;
- a missing key, an unknown key, or a value of the wrong type, naming where, for example
  `$.rocket.stages[0].components[0].part.nose_cone: has no "length_m", which it needs`;
- a misspelt fixed word, listing the words allowed there, for example
  `…position.from: is "topp", not "top", "middle", "bottom" or "after"`.

This example reads each document it is given and counts what it holds:

<!-- quote: schema/format/typescript/read-design.ts -->
```ts
// Reads each design document named on the command line with the generated types, and prints a
// line for each: what it holds, or why the reader refused it. Exits 1 if it refused any.
//
//     node schema/format/typescript/read-design.ts design.hpr [more.hpr ...]
//
// Node.js 22.18 or later runs TypeScript as it is; an older one needs --experimental-strip-types.
import { readFileSync } from "node:fs";
import { DesignFormatError, readDesign, type Component } from "./hpr-design.ts";

/** How many parts `components` hold, counting the parts inside parts. */
function count(components: Component[]): number {
  return components.reduce((sum, c) => sum + 1 + count(c.children ?? []), 0);
}

let refused = 0;
for (const path of process.argv.slice(2)) {
  try {
    const design = readDesign(readFileSync(path, "utf8"));
    const stages = design.rocket.stages;
    const parts = stages.reduce((sum, stage) => sum + count(stage.components), 0);
    const configurations = design.motors.configurations.length;
    console.log(
      `read ${path}: stages ${stages.length}, parts ${parts}, motor configurations ${configurations}`,
    );
  } catch (error) {
    if (!(error instanceof DesignFormatError)) {
      throw error;
    }
    refused += 1;
    console.log(`refused ${path}: ${error.message}`);
  }
}
process.exitCode = refused === 0 ? 0 : 1;
```

The Python one,
[`read_design.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/format/python/read_design.py),
does the same. From a checkout of the repository, with `hpr` installed ([the command
line](../cli.md)), convert one of Loft's public demonstration designs and read it:

```bash
hpr convert validation/fixtures/ork/loft-demo/demo-dual-deploy.ork demo-dual-deploy.hpr
node schema/format/typescript/read-design.ts demo-dual-deploy.hpr
python3 schema/format/python/read_design.py demo-dual-deploy.hpr
```

Each prints:

<!-- quote: schema/format/read-design.output.txt -->
```text
read demo-dual-deploy.hpr: stages 1, parts 7, motor configurations 1
```

#### How the readers are checked

Both are checked on every change:

- `cargo xtask format` writes both files from the schema, and a test fails when either is stale.
- Both readers read 17 public designs' documents
  ([checked on real designs](#checked-on-real-designs)), plus the committed version 0.1 document
  after the simulator migrates it to version 0.2. They print the same counts of stages, parts and motor
  configurations as a count of the same JSON in Rust.
- Each language's own JSON writer (`JSON.stringify`, Python's `json.dumps`) writes the 18
  documents back out, and the simulator reads each as the same design.
- Tests (`both_readers_agree_with_the_schema_on_mutations`) make 7,418 altered copies of two of
  those documents. In them a key is added or removed, an
  array is lengthened or shortened, or a value is replaced by another. The replacement is a
  different type, an out-of-range number, an unknown word, or a string with a final newline. The
  schema refuses 6,012 of them. Each reader takes a copy exactly when a separate schema checker, the
  Rust `jsonschema` library, does.
- The TypeScript compiler (at `target` ES2020) and mypy are both at their strictest. They accept the
  18 documents written out as values of type `DesignFile`, and the two examples. They refuse a
  document with a misspelt fixed word.
- Like the simulator's reader, both refuse a number too large for a 64-bit float (`1e400`) and a
  lone UTF-16 surrogate (`"\ud800"`). Both also refuse arrays nested 128 levels deep, as that
  reader does. Tests hold each to the simulator's own reader.

A reader checks what the schema says, so it shares the schema's blind spots. A document it takes can
still be refused by the simulator for the [few rules the schema can't express](#the-schema). The two
readers also differ from the simulator's on three details of JSON:

| in the text | HPR Sim | TypeScript reader | Python reader |
|---|---|---|---|
| a key twice in one object | refused | takes the last | refused |
| a whole number written with a point or an exponent (`2.0`, `3e0`) | refused | taken as `2`, `3` | refused |
| a stage number of 2<sup>53</sup> or more | read | refused, since JavaScript would round it | read |

Each row of the table, and each refusal in the list above, is tested against the simulator's own
reader.

The other way round, the simulator's own reader refuses each of the altered copies the schema
refuses. So a document the simulator reads, the readers read too. Until
[#253](https://github.com/nrdptel/fusionspace-eridanus/issues/253) was fixed, the simulator read
four kinds the schema refuses:

- a `provenance.source.sha256` that isn't 64 lowercase hexadecimal digits;
- an array where the schema has an object;
- another key beside `"model": "isa"`;
- `"value": null` beside a plugged delay.

Tests now hold the simulator to the schema on each.

## Checked on real designs

The `.ork` reader and writer are checked on 75 `.ork` files, 73 of which the simulator reads
([`.ork` design files](ork.md#checked-in-openrocket)). Some are other people's private designs, so
only counts are published. `cargo xtask ork` takes each one through the format:

| check | designs |
|---|---|
| its document follows the committed schema | 73 of 73 |
| the document reads back as the same document | 73 of 73 |
| the `.ork` written from it is the `.ork` the simulator writes from the file itself, other files and all, byte for byte | 73 of 73 |
| that `.ork` reads back as the design first read, bit for bit | 73 of 73 |
| the document, rewritten by the check in version 0.1's shape, migrates back to the same document, but for whether the airframe was read as written, which version 0.1 didn't record | 73 of 73 |
| of the 3 whose airframe was not read exactly as written, the migration recovers the reason | 0 of 3; 3 marked unknown |
| of the 70 read as written, the migration marks unknown | 28 of 70 |

Between them, the documents carry the files' 55 other files: 3 as text, the thrust curves the
designs embed, and 52 as base64, their images.

Then each motor configuration that flies is flown three ways:

- the design first read;
- the design read back from its document;
- the design read back from the `.ork` written from the document.

Each flight is in calm air of the [standard atmosphere](../glossary.md#standard-atmosphere) at sea
level, off a 1.5 m (4.9 ft) vertical rail. Its stages separate if they do. Of the designs' 170
configurations, **161 fly, and each reaches the same apogee all three ways, bit for bit**. The
format's first step, [M3.3a](../decisions-and-roadmap.md#m3-3a), asked for 1 part in 10⁹.

The check supplies OpenRocket's own motor database for the curves the files name but don't carry.
With it, 161 of the 170 configurations fly; with only the files' own curves and the simulator's
bundled motors, 154 would fly
([the reference library's survey of motors](ork.md#motors-in-the-reference-library)). The other 9
of the 170 have no flight to compare. The `.ork` reader leaves them out of the rocket all three ways, by the
first reason it finds. Of the 9, 6 lack a thrust curve, 1 has a motor the simulator can't light
as written, 1 an airframe not read exactly as written, and 1 stages it can't separate as written
([which configurations fly](ork.md#which-configurations-the-rocket-flies)).

**In CI**, the automatic checks that run on every change don't have the private designs. So
`hpr-format`'s tests take 17 of the 20 public `.ork` designs under `validation/fixtures/ork/` through the
same checks. None carries a curve the simulator can fly, so
[bundled motors](../physics/motor.md#the-bundled-motors) stand in. Each motor gets the bundled motor
of its designation, or the one nearest its diameter. 18 configurations fly, one per design and two
for `demo-multi-config`. From the document they reach the same apogee bit for bit. Through the
written `.ork` the test holds them to 1 part in 10⁹, because the stand-in motors are not written
into a `.ork`. They are supplied again when it is read. A test also takes each key out of two
documents in turn. It checks that the schema and the reader agree on whether the document is still
valid.

The tests also cover the rest of this page:

- **Migration**: a document version 0.1's program wrote, committed as
  [`embedded-curve-0.1.hpr`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-format/fixtures/embedded-curve-0.1.hpr).
  0.1's schema takes it and 0.2's doesn't. It reads as 0.2, key for key the old document with
  `attachments` renamed. It is the document the current reader makes from the same `.ork`, flies on
  the curve it embeds, and writes that `.ork` back. Other tests migrate edited 0.1 documents. They
  cover each way the airframe can be recovered, found read as written, or marked unknown. They also
  cover old documents that already hold a 0.2 key, which are refused. A last one migrates each of
  those 17 public designs from its 0.1 shape, plus two made from them. One has a parallel stage the
  simulator leaves out, and one has an invented embedded curve. All 19 come back as the document
  first written, but for the airframe's answer, which is never wrong. With no motor catalog in these
  tests, no public design's configuration flies. So all 17 come out unknown, and only the
  invented-curve design's answer is recovered.
- **The container**: a design with four attachments (a text file, an image, an empty file and a
  name in accents) reads back the same. It writes the same bytes again. Each of these is refused
  with the reason:
  - each name rule above;
  - two entries of one name;
  - a symbolic link;
  - a name beyond ASCII that isn't marked as UTF-8;
  - a name marked as UTF-8 that isn't valid UTF-8;
  - a folder's entry that holds bytes;
  - a missing or damaged design;
  - a container past 256 MiB, written or read.
- **The command line**: `hpr convert` takes a public design `.ork` → `.hpr` → `.hprz` → `.ork`, each
  file the library's own, byte for byte. `hpr sim` flies a public design from its `.hpr` and its
  `.hprz` to the same output as from its `.ork`. It refuses another motor in a rocket whose airframe
  wasn't read as written, whichever of the three it reads.

## How it compares with other design formats

Four other formats hold a hobby rocket design. HPR Sim reads `.ork` and writes it back. It doesn't
read the other three yet.
[OpenRocket's flights of the private designs](ork.md#openrockets-flights-of-the-private-designs)
lists the reference library's `.rkt` and `.CDX1` files it leaves out.

| | OpenRocket `.ork` | RockSim `.rkt` | RASAero II `.CDX1` | RocketPy `.rpy` | HPR design format `.hpr` / `.hprz` |
|---|---|---|---|---|---|
| encoding | XML, usually in a zip archive with other files | XML | XML | JSON | JSON, canonical text; a zip archive for `.hprz` |
| published description | a prose page, no schema | in the help of SMARTSim, Apogee's companion program | none: "not documented", its author says | none beyond the code | a JSON Schema, generated and tested |
| version in the file | yes, `major.minor` | yes | yes | RocketPy's version | yes, `major.minor`, with migrations |
| units | mostly SI, not stated in the file | fixed default units, not stated | the program's English units (inches), not stated | SI by RocketPy's convention, not stated | SI, the unit in every key's name |
| motor configurations, stages, recovery | all three | stages, motors and parachutes | a sustainer and up to two boosters; recovery at apogee and at a set altitude | one motor object per rocket (a ring cluster, several motors in a ring, is modeled as one), parachutes, no staging | all three, as `.ork` has them |
| thrust curves and other files | embedded curves, images | motors by name | motors by name | curves as data, no other files | embedded curves and images; any file in a `.hprz` |
| another program's data | a simulation's extension settings | none found | none found | none | `extensions`, one namespace per program |
| what it is | a design | a design | a design, as its outer shape for aerodynamics | a saved `Flight`: the rocket, its environment and the results | a design |

Sources:

- OpenRocket's
  [file format page](https://openrocket.readthedocs.io/en/latest/dev_guide/file_specification.html)
  and HPR Sim's own reading of 73 files ([`.ork` design files](ork.md)).
- Apogee's [SMARTSim manual](https://www.apogeerockets.com/downloads/PDFs/SMARTSim_manual.pdf),
  which says RockSim's rocket files are XML with data "stored using prescribed default units". It
  sends the reader to SMARTSim's own help for the elements.
- RASAero II's author on its
  [file format](https://www.rocketryforum.com/threads/openrocket-cnalpha-accuracy.171000/page-2) and
  its [user's manual](https://www.rasaero.com/dl_manual_ii.htm), which gives every dimension in
  inches.
- The four `.rkt` and four `.CDX1` files in this project's reference library, of which only these
  facts are published.
- RocketPy's code at the version this project's checks pin, where `.rpy` came with version 1.10.0
  ([`save_to_rpy` and `load_from_rpy`](https://github.com/RocketPy-Team/RocketPy/blob/9bd6ad3af8f97bafa3201d4e70eba2877e66e040/rocketpy/utilities.py#L716)).

**Why FusionSpace HPR didn't adopt one of them:**

- **`.ork`**: its page describes the structure and leaves the rest to OpenRocket's source code,
  which is GPL-licensed and which this project doesn't read. It has no schema, and the usual zip
  archive shows no useful difference in git. HPR Sim keeps reading and writing it, as the format
  most designs are shared in.
- **`.rkt`**: RockSim is a commercial program, and its file's elements are described only in the
  help of another of its maker's programs. Its units are implied, not stated.
- **`.CDX1`**: undocumented, in English units, and it describes the rocket's outer shape for
  aerodynamics, not a design to build.
- **`.rpy`**: a saved state of one Python library's objects, not a design format. It has no schema
  and holds one motor and no stages. A function in it (a parachute's trigger, say) is stored as a
  Python pickle, which runs code when the file is loaded. So a `.rpy` from someone else is only as
  safe as a program from them.

## What is not there yet

- **The generated types aren't on npm or PyPI.** Copy the file you need from the repository
  ([TypeScript and Python](#typescript-and-python)).
- **Reading `.rkt`, `.CDX1` or `.rpy`**: planned, each with
  [a milestone of its own](../decisions-and-roadmap.md). None is started.
- **The motors are held twice.** `motors.configurations` holds every configuration in the file as
  the `.ork` holds it. `rocket.configurations` holds the ones that fly, each motor ready to fly.
  `hpr sim` uses the second and the `.ork` writer the first. Editing one doesn't change the other.
  Writing a `.ork` warns where they disagree, but doesn't settle which one is meant.
- **An embedded curve is held twice**: as the file's text under `source_files`, and as the motor
  built from it in the configuration. A flight uses the motor; a `.ork` written from the document
  uses the text. Editing one doesn't change the other, and nothing checks that they agree yet.
- **Some type names come from `.ork`**, such as `OrkMotor`, because the document holds the design
  as the simulator's `.ork` reader models it. A later version can rename them, with a migration.
- **A container's attachments aren't read by anything yet.** `hpr sim` flies the design and says how
  many it leaves unread. `hpr compare` and `hpr fit` take a flight log as a file of its own: neither
  reads one from a `.hprz`.
