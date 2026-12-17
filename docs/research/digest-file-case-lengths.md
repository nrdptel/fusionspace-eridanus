# Motor lengths of the 46 digest-named files: the catalog's or the header's?

**In short.** For the 46 rows of the digest table where half the catalog's length is 0.5 mm or more
from OpenRocket 24.12's center of gravity (in 45 of them the file's header gives another length),
published figures side with neither length more often than with either. With the maker's figure
first, and the certification record where the maker gives none, the count is 12 catalog, 9 header,
6 both, 17 neither and 2 not found. The certification records alone side with the catalog in 19
rows and with the header in 11. The answer is firm for the largest case: the L1500T's 665 mm
header is about 220 mm longer than its case. It is soft for the 1 to 5 mm cases, because makers
state these lengths several ways. [ADR-439][adr-439] keeps the catalog's length and warns (#2067).

[adr-439]: ../decisions/0439-a-digest-named-file-flies-the-catalog-s-case-length.md

## What this covers and how it was read

Each of the 46 rows was checked three ways on 2026-12-17. **TC now** is ThrustCurve.org's
record length from its search API [1]; a ≠ marks one 0.5 mm or more from the catalog's. The
**maker's figure** comes from AeroTech's store, order form and 2009–10 catalog [2–4], Cesaroni's
2010 Pro38 catalog and hardware drawings [5, 6], and Animal Motor Works' pages [7]. The
**certification record** is the NAR combined CAR/NAR/TRA list (2024, 2016, 2013 editions) [8],
NAR data sheets [9] or a Tripoli Motor Testing letter [10].

A side agrees when it is within 1 mm of the figure, or within the figure's stated rounding (an
inch figure to 0.1 in is good to ±1.3 mm). The **verdict** takes the maker's figure where there
is a usable one, else the certification record. C is the catalog's length, H the header's, B
both, N neither, and "none" means none was found. Lengths are in mm. Table keys: AS [2], C38 [5], D54, D75 and D98
[6], AMW [7], N24 the 2024 list [8], NS a NAR sheet [9], TMT [10].

The catalog's `length_mm` is its default file's header, not ThrustCurve's record (its own
`selection` text says so). It is 0.5 mm or more from the record now in 21 of the 46 rows, and
more than 1 mm in 14.

## The 46 rows

| # | Motor | Catalog | Header | TC now | Maker, mm [source] | Says | Cert, mm [source] | Says | Verdict |
|--:|---|--:|--:|--:|---|:-:|---|:-:|:-:|
| 1 | AeroTech L1500T | 443 | 665 | 443 | none ‡ | none | 443 [TMT]; 665 [N24] | C/H | **C** |
| 2 | CTI 5933M1770-P | 893 | 937 | 893 | 936.5 / 949 [D75] | H/N | 893 [N24] | C | **H** |
| 3 | AeroTech I225FJ | 202 | 240 | 240 ≠ | none | none | 250 [N24] | N | **N** |
| 4 | CTI 14005N1100-P | 1,010 | 1,046 | 1,046 ≠ | 1,067–1,080 [D98] | N | 1,046 [N24] | H | **N** |
| 5 | CTI 4842L610-P | 394 | 427 | 394 | 451–465 [D98] | N | 394 [N24] | C | **N** |
| 6 | AeroTech H70W | 229 | 197 | 229 | none | none | none | none | **none** |
| 7 | AeroTech G25W | 152.4 | 124 | 124 ≠ | 140 [AS] | N | 124 [NS] | H | **N** |
| 8 | AeroTech K2050ST (.rse) | 383 | 410 | 383 | 437 [AS] | N | 381 [N24] | N | **N** |
| 9 | AeroTech K2050ST (.eng) | 383 | 410 | 383 | 437 [AS] | N | 381 [N24] | N | **N** |
| 10 | AeroTech M2500T | 751 | 732 | 751 | 732 [AS] | H | 751 [N24] | C | **H** |
| 11 | AeroTech M1939W | 732 | 751 | 732 | 732 [AS] | C | 732 [N24] | C | **C** |
| 12 | AeroTech H55W | 191 | 172 | 191 | none | none | 191 [N24] | C | **C** |
| 13 | AeroTech M1419W | 579 | 597 | 579 | 597 [AS] | H | 579 [N24] | C | **H** |
| 14 | AeroTech G78G/L | 146 | 128 | 124 ≠ | 124 [AS] | N | 146 [NS] | C | **N** |
| 15 | AeroTech G78G/L (again) | 146 | 128 | 124 ≠ | 124 [AS] | N | 146 [NS] | C | **N** |
| 16 | AeroTech L952W | 427 | 443 | 427 | none | none | 427 [N24] | C | **C** |
| 17 | AeroTech J315R | 243 | 230 | 230 ≠ | 243 [AS] | C | 230 [N24] | H | **C** |
| 18 | AeroTech J275W | 230 | 241 | 230 | 243 [AS] | N | 230 [N24] | C | **N** |
| 19 | AeroTech H112J | 202 | 191 | 191 ≠ | none | none | 191 [N24] | H | **H** |
| 20 | AeroTech I161W | 191 | 202 | 191 | 213 [AS] | N | 191 [N24] | C | **N** |
| 21 | Quest Micro Maxx | 26 | 16 | 26 | none | none | 26 [NS] | C | **C** |
| 22 | CTI 1195J295-16A | 320 | 329 | 320 | 334.9 [D54] | N | 320 [N24] | C | **N** |
| 23 | AeroTech O5500X-PS | 1,499 | 1,507 | 1,507 ≠ | 1,408 [AS] | N | none | none | **N** |
| 24 | AeroTech N4800T | 1,194 | 1,201 | 1,201 ≠ | none | none | 1,201 [N24] | H | **H** |
| 25 | AeroTech F32T | 95 | 95 | 95 | 95 [AS] | B | 90 [NS] | N | **B** |
| 26 | AeroTech I132W | 335 | 330 | 335 | none | none | none | none | **none** |
| 27 | CTI 601I350-16A | 362 | 367 | 360 ≠ | 367 [C38] | H | 367 [N24] | H | **H** |
| 28 | AeroTech G71R | 120 | 124 | 124 ≠ | none | none | 124 [NS] | H | **H** |
| 29 | AeroTech G80T | 124 | 128 | 124 | 124 [AS] | C | 128 [NS] | H | **C** |
| 30 | AMW M1350WW (75-6000) | 781 | 785 | 785 ≠ | 785 [AMW] | H | 785 [NS] | H | **H** |
| 31 | AeroTech H45W | 194 | 191 | 194 | 203 [AS] | N | 203 [N24] | N | **N** |
| 32 | AeroTech G8ST | 156 | 153 | 156 | none | none | 156 [N24] | C | **C** |
| 33 | CTI 382I170-14A | 242 | 245 | 245 ≠ | 245 [C38] | H | 245 [N24] | H | **H** |
| 34 | AeroTech G12ST | 153 | 156 | 156 ≠ | 147 [AS] | N | 156 [N24] | H | **N** |
| 35 | AeroTech H73J | 152 | 154 | 152 | none | none | 152 [N24] | C | **C** |
| 36 | AeroTech H242T | 152 | 154 | 152 | 152 [AS] | C | 152 [N24] | C | **C** |
| 37 | CTI 117G69-14A (file 133) | 126 | 127 | 127 ≠ | 127 [C38] | B | 127 [N24] | B | **B** |
| 38 | AeroTech G75J | 194 | 195 | 194 | none | none | 194 [N24] | B | **B** |
| 39 | AeroTech I195J | 298 | 297 | 299 ≠ | none | none | 299 [N24] | C | **C** |
| 40 | CTI 117G69-14A (file 131) | 126 | 127 | 127 ≠ | 127 [C38] | B | 127 [N24] | B | **B** |
| 41 | Kosdon/AT K1750R | 728 | 727 | 727 ≠ | 728 [AMW] | B | 727 [N24] | B | **B** |
| 42 | AeroTech H128W | 194 | 195 | 194 | 184 [AS] | N | 194 [N24] | B | **N** |
| 43 | Quest A3 (Q-Jet) | 80 | 81 | 81 ≠ | 70 [AS] | N | 80 [N24] | B | **N** |
| 44 | AeroTech I435T | 298 | 297 | 299 ≠ | 213 [AS] † | none | 299 [N24] | C | **C** |
| 45 | AeroTech I284W | 298 | 297 | 299 ≠ | 297 [AS] | B | 299 [N24] | C | **B** |
| 46 | AeroTech H220T | 238 | 239 | 238 | 229 [AS] | N | 238 [NS] | B | **N** |

Notes on marked rows ([4] p. 6 is AeroTech's bare-case table, lengths without the aft closure):

- **‡ 1.** AeroTech no longer sells the L1500T. Its RMS-98/5120 case is 443.9 mm bare [4], and
  the 1998 test letter measured 98 × 443 mm [10]; the NAR list's 665 mm is 221 mm more. The
  file's total impulse, 3,616 N·s, is 71% of the certified 5,089 N·s (**Inference:** not this
  motor's curve either).
- **2.** Cesaroni's Pro75 6-grain body is 34.62 in (Gen1, 2011) or 35.12 in (Gen2, 2014), plus a
  1.75 in forward closure and a 0.50 in aft ring [6]: 936.5 or 949.2 mm loaded. The header is
  the Gen1 motor, the catalog's 893 the Gen2 bare body (892.0 mm). Counted as header.
- **4, 5, 22.** Pro98 bodies are 39.26 or 39.76 in (6-grain) and 15.02 or 15.52 in (2-grain),
  plus about 2.25 in forward and 0.50 in aft [6]: about 1,067 to 1,080 and 451 to 465 mm loaded.
  The catalog's 1,010 and 394 are Gen2 bodies alone. The Pro54 3-grain motor is 12.21 + 0.60 +
  0.375 in = 334.9 mm; the catalog's 320 leaves out the forward closure.
- **27, 33, 37, 40.** The 2010 Pro38 catalog says 127, 245 and 367 mm [5]; the 2009 drawing,
  body plus 0.375 in aft closure, gives 126.1, 243.2 and 360.3 mm [6], up to 7 mm apart.
- **† 44.** The I435T's page names RMS-38/360 hardware under an RMS-38/600 title; set aside.
- **14, 15, 29, 31.** Product generations mix. The G78G/L record is the 124 mm loadable motor;
  146 mm is the older single-use G78G (NAR sheet, 2008). The G80T's 128 mm is its 2007 sheet; the
  G80T-14A sold now is 124 mm. The H45W record is an old 38 × 194 mm motor; today's H45W-PS and
  both 2024 NAR entries are 38 × 203 mm.
- **23.** AeroTech's store and order form give the O5500X-PS as 98 × 1,408 mm, 91 mm under the
  catalog. The 2024 NAR list has no O5500X; its O5280X-P is 98 × 1,499 mm, the catalog's figure.

## Counts

| Basis | Catalog | Header | Both | Neither | None found | Rows |
|---|--:|--:|--:|--:|--:|--:|
| Verdict, 46 rows | 12 | 9 | 6 | 17 | 2 | 46 |
| Verdict, 45 distinct files | 12 | 9 | 6 | 16 | 2 | 45 |
| Maker's figure alone | 4 | 6 | 5 | 16 | 15 | 46 |
| Certification record alone | 19 | 11 | 7 | 5 | 3 | 45 |

The certification row leaves out the L1500T, whose two records split (443 mm catalog, 665 mm
header). Counting the 43 rows that have a certification figure: the catalog's length agrees in
27, the header's in 18, and ThrustCurve's record now in 34. The record misses the certification
figure in 9 rows, by 2 to 22 mm.

The largest gaps between a file's header and the certification figure are the L1500T (+222 mm),
the M1770 (+44 mm, though it matches the Gen1 loaded motor), the L610 (+33 mm) and the K2050ST
(+29 mm). The largest between the catalog and the certification figure are the I225FJ (−48 mm),
the N1100 (−36 mm), the G25W (+28.4 mm) and the J315R (+13 mm).

## Patterns

- **Swapped pairs.** In three pairs of AeroTech reloads sharing a case, the catalog and the header
  carry the pair's two lengths crosswise: H112J and I161W (RMS-38/360, 191 and 202 mm), J275W and
  J315R (RMS-54/852, 230 and 243 mm), M1939W and M2500T (RMS-98/10240, 732 and 751 mm).
- **Two lengths per 98 mm case.** The NAR list gives one case's reloads two lengths 16 to 19 mm
  apart: 427 and 443 (RMS-98/5120), 579 and 597.9 (RMS-98/7680), 732 and 751 mm (RMS-98/10240).
  AeroTech's bare cases with forward seal disk are 443.9, 597.9 and 751.9 mm [4]. **Inference:**
  the shorter figure leaves out 17 to 20 mm, perhaps the seal disk. Unconfirmed.
- **One upload set.** 18 rows are RockSim user uploads in one attribute-rich layout, license
  unknown. Their headers miss the certification figure in 10, by 2 to 222 mm, and match it in 6;
  2 have none. Five of the six swapped-pair rows are in this set.
- **Cesaroni's bare case.** For the Pro75 and Pro98, the catalog and the CAR entries carry the
  drawing's bare body, 44 to 71 mm short of the loaded motor; the headers sit between or at Gen1.
- **AeroTech's "Casing Length" isn't one quantity.** The G25W, H128W, H220T and M1419W pages give
  the bare case [4] to their stated digits; six pages give more, the RMS-98/10240 ones 0.79 in less.

## How sure each source is

- **High:** ThrustCurve's API as read [1] (the J315R, G80T and Quest A3 records changed on 14 and
  16 December 2026); NAR sheets and the 1998 letter [9, 10]; Cesaroni's drawings [6] for the case
  body (Pro98 loaded totals ±3 mm, its forward closure being approximate: **Inference**); [7].
- **Medium:** the NAR list [8], a transcription to 1 mm, stable across 2013, 2016 and 2024
  except the K1750R (728, then 727 mm), but repeating measurements that include different parts;
  Cesaroni's Pro38 catalog [5], up to 7 mm from its own drawing; AeroTech's store for single-use
  motors, where it agrees with [3] and [4].
- **Low:** AeroTech's store for reloads [2]; its order form's headings [3], which put the G8ST and
  G12ST under 29 × 203 mm against the G12ST's page (147 mm) and the NAR list (156 mm).

## What the project can use

The maker pages and PDFs are copyrighted, with no stated license; the NAR list and sheets are a
members' association's public documents. Cite them all; keep any copy under `refs/` only.
ThrustCurve's records are published facts the project already uses (ADR-287).

- **Suggestion:** fly a digest-named file in ThrustCurve's record length, not either header. It
  matches the certification figure in 34 of 43 rows, against 27 for the catalog's and 18 for the
  header's. Expected effect: the L1500T's 111 mm gap with OpenRocket stays, as a documented
  OpenRocket input error.

## Open questions

- Sources mean different things by length: bare case, case and aft closure, or loaded motor.
  Where the mass sits needs the loaded length and the propellant's place, which none gives.
- No maker or certification figure was found for the H70W and I132W, and no certification
  figure for the O5500X-PS (a TRA record).
- Cesaroni's pro38.com product pages are empty, the Internet Archive's index was offline during
  this check, and ThrustCurve's certification pages sit behind a browser check.

## Sources (all read 2026-12-17)

1. ThrustCurve.org search API, `https://www.thrustcurve.org/api/v1/search.json`, POST `{"id": …}`
   per motor and `{"manufacturer": …}` per maker.
2. AeroTech store pages ("Casing Length"), one Shopify catalog behind `aerotech-rocketry.com` and
   `questaerospace.com`, read via `https://questaerospace.com/products.json` (703 products
   counted). Part numbers 072510, 0812814, 082214, 082414, 091614, 0928414, 094314, 1027514,
   103114, 112014, 13141P, 13193P, 13250P, 77404, 078014, 084510, 071200, 15550P, 63204, Q6108.
3. AeroTech order form rev. 2025-03-26, pp. 1–3,
   `https://cdn.shopify.com/s/files/1/0615/7592/1878/files/Model_and_HP_03.26.25.pdf`.
4. AeroTech 2009–10 catalog, a dealer's copy, PDF p. 4 (single-use), p. 6 (RMS hardware),
   `https://www.europerocketry.com/uploads/media/Aerotech_09-10_catalog_02.pdf`.
5. Cesaroni Technology, Pro38 2010 catalog v1.0, per-reload pages,
   `https://pro38.com/wp-content/uploads/2025/10/Pro38Catalog_.pdf`.
6. Cesaroni Technology drawings, `https://pro38.com/wp-content/uploads/2024/11/` + `Pro38_`,
   `Pro54_`, `Pro75_` (pp. 1–2) and `Pro98_dimensions.pdf` (pp. 1–2).
7. Animal Motor Works, `https://animalmotorworks.com/product/m1350ww/` and `…/product-category/54mm/`.
8. NAR Standards and Testing, combined CAR/NAR/TRA certified motor list, via the Internet Archive
   (nar.org answers scripts with 403): 2024 edition, pp. 3–28, `https://web.archive.org/web/
   20240902165906/https://www.nar.org/wp-content/uploads/2024/04/CombinedMotorsByImpulse.pdf`;
   2016 and 2013 editions, captures `20161223011330` and `20130922011522` of `…/SandT/pdf/` same name.
9. NAR data sheets, each record's `infoUrl` via the Internet Archive: `www.nar.org/SandT/pdf/Aerotech/`
   `G25`, `G78G`, `F32T`, `G71R`, `G80-20071207`, `H220`, `…/Animal/M1350`, `…/Quest/MicroMaxx`.
10. Tripoli Motor Testing, L1500T certification letter, 1998-12-31,
    `https://www.thrustcurve.org/motors/cert/6178f239caf91100040db736/l1500t-p_tra_cert.pdf`.
