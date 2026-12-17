# ADR-438: M10.2b29: what is kept of a part, found by its id (2026-12-17)

- **Status:** accepted; meets [M10.2b29][m10-2b29] ([ADR-437][adr-437] decision 1), and with M10.2b28 meets #1240; adds one key, a list, and the type of its entries to version 0.2 of the design format in place ([ADR-112][adr-112] §2); changes no sort, tolerance or reference
- **Summary:** A `.ork` design's kept tags went back by their place among the parts, so a design edited since could carry one part's tags onto another. The extension now names each stage and part that something kept lies on or in, by its id, with the path it was read at. The writer moves what is kept with the part that has that id, and leaves out, with a warning, what was kept on a part the design no longer has or now writes as another kind.

[m10-2b29]: ../decisions-and-roadmap.md#m10-2b29
[adr-112]: 0112-m3-3b-the-hprz-container-and-migrations.md
[adr-437]: 0437-m10-2b28-in-two-an-edited-design-s-motors-and-its-kept-tags.md
[hpr]: ../format/hpr.md
[ork]: ../format/ork.md
[record]: ../research/flattering-side-sort.toml

**Context.** HPR Sim keeps what a `.ork` holds that it doesn't model (a part's color, a ring's
count in a row, a tag it has never seen) in the design's `x-openrocket` extension, each with the
path it was read at, such as `openrocket/rocket/stage[0]/bodytube[1]/centeringring[0]/
@instancecount[0]`. The writer put each back at that path. A path counts a part's place among its
siblings, so a part inserted before it, or one taken out, put another part of the same tag in that
place, and the kept tag went onto it with no warning: #1240's example is a row's count of three
landing on a newly inserted ring. A survey on December 17, 2026 found the writer looking up what
is kept on a part by its path in eight places: where kept parts sit among their siblings, which tag a part was
read from (a coupler, an inner tube or an engine block; a ring or a bulkhead), whether a part's own
id was kept, whether an older name of a roll angle was, the second copies of a tag it writes, a fin
tab's word for where it is measured from, a stage's kept center and its flags, and where a parallel
stage sits in its tube. The tag a part was read from is asked of parts
above what is kept too: a coupler with a kept part inside it was written as a coupler because the
kept part's path ran through it.

**Decision.**

1. **One list of owners, not an id on each kept thing.** The extension gains `owners`: each stage
   and part of the rocket that a kept part, tag or attribute lies on or in, by its id in the
   design, with the path it was read at, in file order. A kept thing lies on the deepest owner its
   path passes through. Its own path stays as it was and still says where it sat within that part.
   Every part above something kept is listed, so the writer knows the tag each was read from by
   its id.
2. **What is kept moves with its part.** The writer records where it writes each listed part, and
   each kept thing's path is moved from its part's path as read to the path the part is written
   at. Every lookup above goes through that move, and the splice gets the moved paths. What is
   kept on the rocket itself or in a stored simulation lies on no part and goes back by its path.
   The parallel stages on a tube are written in the design's order, which OpenRocket numbers
   them by: a stage found by its id goes back to the place it was read at while those places
   stay in that order, the others take places between them, and where too few are left between
   two, every stage's place is taken in order. Since what is kept follows a stage wherever it is
   written, the warning that the stages can't be matched to what is kept now comes only from a
   document with no list.
3. **What has no part to go on is left out, with one warning a part.** The warning names the
   part's id and what was kept on it, in three cases: no part of the design has the id (it was
   taken out, or its id changed), the part is written as another tag than it was read from (a ring
   turned into a tube), or it is in the design but was not written (a parallel stage hung on no
   body tube, which the writer already warns of). A part's kind is the tag it is written as, so an
   inner tube read as a coupler, still written as one, keeps what was kept on it.
4. **A document with no list goes by its paths, as before.** Every document written before this
   has none and puts each kept thing back by its path alone, so it reads with the same meaning,
   and the key is added to 0.2 in place under [ADR-112][adr-112] §2. The migration from 0.1 adds
   none. A converted document's list is left out of its text when empty.
5. **#1240 is met and closed**, and [the record][record] moves it among the closed issues, as
   [ADR-437][adr-437] decision 4 said.

**What moved.** No number HPR Sim prints. Of the reference library's 73 designs, left unedited, no
byte of a written `.ork` moved: on December 17, 2026, `cargo xtask ork --export` wrote them with
this change and without it, and the 73 pairs of files compare equal. With it, the
survey prints 73 read back the same, 73 written again byte for byte, `export warnings: none`, and
5,154 of 5,154 kept elements and attributes found again at their path. A document converted from a
`.ork` that keeps something now lists the parts it lies on.
`a_kept_tag_follows_its_part_by_id_or_is_left_out_with_a_warning` pins a ring inserted, two rings
swapped, one taken out, one given another id and one turned into a tube, and a document with no
list still going by its paths. With the writer made to ignore the ids, it fails on the inserted
ring. `convert_to_ork_keeps_what_was_kept_of_a_part_on_that_part` pins an insertion and a removal
through `hpr convert`. `a_parallel_stages_kept_parts_and_its_place` now pins a stage found by its
id, the stages swapped in the design and written in that order, a stage with nothing kept before
one found by its id and a part of the tube's own after both, read and written again the same, a
stage not written and what it kept left out, each warned of, and the old warning on a document
with no list.

**Alternatives considered.**

- **An id on each kept thing.** Rejected: the tag a part was read from is needed for parts above
  what is kept, not only the part it lies on, and it would repeat a part's id on every one of its
  tags.
- **A kept thing's path made relative to its part.** Rejected: it changes what a path means in
  documents already written, which takes a new version and a migration, for nothing the list
  doesn't give.
- **Moving what was kept onto a part now of another kind.** Rejected: a tag of one kind of part on
  another says something OpenRocket reads for the other kind, or nothing; #1240 asks for it left
  out.
- **A list worked out for an older document as it is read.** Rejected: from its paths alone no
  reader can tell a document edited since from one that wasn't, which is the case this guards.

**Consequences.** M10.2b29 is archived with this record, and M10.2b18 is the last of M10.2b3's
increments. [The `.ork` page][ork], [the `.hpr` page][hpr] and the command-line page say that what
is kept follows its part, and when it is left out.
