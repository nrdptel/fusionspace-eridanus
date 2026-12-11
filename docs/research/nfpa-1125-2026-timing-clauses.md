# NFPA 1125's timing clauses in the 2022 and 2026 editions

What do the 2022 and 2026 editions of NFPA 1125 (the US code for making hobby motors) say about burn time (§7.8.3),
delay time (§7.8.4) and total impulse (§7.8.5)? Did the 2026 edition's new 2%-of-peak end for impulse move the burn
end or the delay's start with it, and has an errata or a tentative interim amendment (TIA) changed them since? This
note serves issue [#1813](https://github.com/nrdptel/fusionspace-eridanus/issues/1813) (which instant a simulated
ejection delay starts from) and adds to [where a certified delay's clock starts](delay-clock-start.md) §1, whose
first open questions it answers. Read 2026-12-10: NFPA's document data for NFPA 1125, the 2016 second draft and
the 2021 and 2025 cycles' first and second draft reports (each holds the whole code as drafted), the 2025 public
input, ballots and minutes, and the ThrustCurve catalog's 924 default curves. **Inference** marks this note's own
conclusions.

How far to trust it: the clause texts are read from NFPA's own second draft reports, the text each committee
balloted, and from the next cycle's first draft, which prints the issued edition as its base. The printed 2022 and
2026 editions were not read (NFPA's free reading needs a sign-in). Between ballot and print the text could move by
a floor motion (no notice of one was received), a TIA or an errata (none listed), or by editing, which this note
can't rule out.

**In short.**
- **The 2026 edition still starts the delay at the 5% fall.** §7.8.4 reads as it has since the 2001 draft, the delay
  starting "at the point where thrust falls below 5 percent of peak thrust" [1, p. 29/41]. The 2022 edition reads
  the same [2, p. 30/41; 3, p. 30/43].
- **Burn time still ends at 5%.** §7.8.3 runs from where thrust "first rises above 5 percent of its eventual peak
  value" to where it "falls below 5 percent of peak", unchanged in the 2017, 2022 and 2026 texts [1; 2; 4; 5].
- **Only §7.8.5 moved, and to 2%, not 5%.** Total impulse now ends "when the thrust drops to 2 percent of the peak
  thrust" [1, p. 29/41]. The public input behind it proposed 5%, which would have matched §7.8.3; the committee wrote
  2%, kept the input's statement word for word, and recorded no reason for 2% over 5% [6; 14, p. 3/4; 7].
- **No errata or TIA touches §7.8.** NFPA's data lists 19 documents for the 2026 edition and 27 for 2022, none an
  errata or TIA of either edition. The only TIA in the data, No. 1238 of 2016 on §8.1.4 and §8.2.4, failed its
  ballot; four of the 27 are its ballot papers [8; 9].
- **For #1813 (Inference):** the delay's datum is the 5% fall in every edition since 2001. The 2% gaps raised in
  #1813 (median 0.029 s, at most 1.96 s) belong to the impulse end, not the delay; the 5% gaps (median 0.067 s, at
  most 3.65 s) stand [delay-clock-start §3].

## 1. Where the text was found

- **NFPA's document data.** NFPA's 1125 page fills its document lists from a JSON service, one record per edition
  [8]. Each record names its cycle's reports by file. The 2026 record (cycle Annual 2025) lists first and second draft
  reports, ballots, minutes and a public input report, and says "No public comments received" [8, 2026].
- **The draft reports hold the whole code.** NFPA's First Draft Report prints the issued edition with each first
  revision marked in place; its Second Draft Report prints the balloted text. Each names its base: the 2025 cycle's
  reports are built on "2022 Edition" (`1125-2022.ditamap`), the 2021 cycle's on "2017 Edition" [1, p. 1; 2, p. 1;
  3, p. 30/43]. So one file gives an issued edition and the next gives its successor as balloted.
- **Issue dates.** The records give the 2022 edition's issuance as 2021-03-18 and the 2026 edition's as 2025-04-12
  (their schedules list 2021-04-26 and 2025-04-22), both consent standards with "No NITMAMs received", that is no
  notice of a motion at the technical meeting [8, 2022 and 2026]. NFPA's page names 2026 as the current edition [8].
- **Clipped lines.** The drafts' PDFs clip some line ends at the right margin (§7.8.6 ends "any of th" [1]); every
  line of the quoted §7.8.3 to §7.8.5 texts was checked and none is clipped.
- **Why earlier guesses failed.** The 2025 public input report's file is `…_FD_Ballot_PIResponses.pdf`, not
  `…_FD_PIResponses.pdf`, hence the 404 [delay-clock-start, Open questions]; NFPA names its full drafts
  `1125_FDR_A2025.pdf` and `1125_SDR_A2025.pdf`, none of the patterns tried first.

## 2. §7.8.3 to §7.8.5, edition by edition

Each cell sums up the clause, quotes in the source's words; "same" means word for word as the cell to its left.
§7.8 is "Manufacturer Production Lot Testing" in every text read [1; 2; 4; 5].

| Clause | 2017 edition [4; 5] | 2022 edition [2; 3] | 2026 edition [1] |
| --- | --- | --- | --- |
| §7.8.3 burn time | 5% rise to 5% fall | same | same |
| §7.8.4 delay | 5% fall to "ejection activation" | same | same |
| §7.8.5 impulse | 5% rise to "last measurable thrust" (a) | same | 5% rise to 2% fall |

(a) In full, to "the point of last measurable thrust prior to ejection or blow through, or if it is a plugged motor,
to the point where all action has ceased" [2, p. 30/41]. The 2026 text has one end for every motor, plugged or not.

- **2017.** The 2016 second draft, built on the 2012 edition, prints §7.8.3–7.8.5 unmarked [4, p. 21 of 30]; the 2021
  first draft prints the issued 2017 text the same way [5, p. 29 of 42]. Both match the 2001 draft but for a
  comma dropped from each of §7.8.3 and §7.8.5; §7.8.4 is word for word [10, p. 528].
- **2022.** The 2021 second draft prints §7.8 with no revision marks [2, p. 30/41]. Its nine numbered second
  revisions are on §2.4, §4.9.3.2–3, §5.8.2.1, §5.8.3.2–3, §6.3.1.8, §6.4.9, §6.4.10, §6.5.1 and §7.4.1.2 [2]; its
  13 public comments and the cycle's 9 public inputs and 8 first revisions are all outside §7.8 [11; 12; 13].
- **2026.** The 2025 first draft marks one change in §7.8: §7.8.5, flagged "PIs [1]" and "FR-3"; §7.8.3 and §7.8.4
  carry no marks [3, p. 30/43]. Its first revisions are on §2.4, a new section after §5.12.6, §7.8.5 and D.3 [3]. The
  second draft adds revisions on §2.4 and D.3 only and prints §7.8 clean, with the new §7.8.5 [1, p. 29/41].
- **The certification tests read §7.8 for average thrust.** §8.1.7(1)(c) and §8.2.7(1)(c) check the labeled average
  thrust against the mean total impulse "measured during propellant burn time", divided by the mean burn time
  [1, §8.2.7]. **Inference:** read literally, that impulse window is §7.8.3's 5%-to-5%, not §7.8.5's 5%-to-2%; the
  two readings differ by the sizes in §4.
- **No definitions elsewhere.** Chapter 3 of the 2026 text defines a delay composition but not delay time, burn time
  or burnout [1, §3.3.8.1].

## 3. How the 2% end came about

- **The public input asked for 5%.** Public Input 1 (submitted 2023-05-30 by A. Whitmore, listing the Tripoli
  Rocketry Association) would have ended total impulse where thrust "drops to 5 percent of the peak thrust"
  [6, p. 1/1]. Its reason: average thrust divides §7.8.5's impulse by §7.8.3's burn time, whose end points differ,
  and "last measurable thrust" is not a number, so noise, drift and the analyst move it [6].
- **The committee wrote 2%.** First Revision 3 ends impulse "when the thrust drops to 2 percent of the peak thrust"
  and reuses the input's statement verbatim, mismatch sentence included [3, p. 30/43; 14, p. 3/4]. It passed 22 of
  36 eligible votes, 14 not returned, with no comments of any kind [15, p. 5/8]. The meeting minutes say only that
  the committee reviewed the inputs [7, item 9].
- **So the FR's stated aim is not met (Inference).** With §7.8.3 still ending at 5%, impulse and burn time end at
  different points in the 2026 edition too, only closer than before. No source read gives a reason for 2%.
- **An author of the same name** wrote TMT's 2018 delay study, which timed delays from the 5% fall
  [delay-clock-start, 14]; **Inference:** likely the same person. The input left §7.8.4 alone.

## 4. What the 2% end does to the numbers (Inference throughout)

A script integrated each of the catalog's 924 default curves over three windows, with the 5% and 2% points
interpolated as in delay-clock-start §3; one curve whose window holds no impulse was dropped, leaving 923 [16].

| Comparison on 923 default curves | Median | 90th percentile | Largest |
| --- | --- | --- | --- |
| Impulse, 5%-to-2% window over 5%-to-5% | +0.081% | +0.271% | +44.7% (Micro Maxx file) |
| Impulse, whole file over 5%-to-2% window | +0.020% | +0.080% | +1.085% |
| Time from the 5% fall to the 2% fall | 0.035 s | 0.134 s | 1.691 s (AeroTech L400W) |

- **Sign.** The 2% end adds tail impulse, so the 2026 §7.8.5 impulse reads higher than a 5%-to-5% one, and an average
  thrust computed by §8.2.7(1)(c) with it reads higher by the same fraction. Three curves gain over 1%, one over 5%,
  a Quest Micro Maxx certification file whose thrust sits at 3% to 4% of its brief peak for over half a second [16].
- **Size for a simulator.** A curve integrated to its last point differs from the 2026 certified window by a median
  0.020%, at most 1.1%, small beside the code's production-lot bands of 10% (high power) and 20% (model) [1, §7.8.6].
- **Files are not firings.** Many files end at or near the 5% fall [delay-clock-start §3] and hold little below it,
  so for them these sizes understate a stand firing's tail. By how much is not bounded here.
- **The delay is untouched.** §7.8.4 starts at the 5% fall in every edition, so the 0.035 s median between the two
  falls is not a delay error; it would be one only for a simulator that started the delay at the 2% fall.

## 5. No errata, no TIA

- **NFPA's data.** In each edition record, TIAs are type group 11 and errata group 17, the groups NFPA's page script
  sorts into its "Tentative Interim Amendment" and "Errata" lists [8; 17]. The 2017 record holds one TIA, proposed
  No. 1238 on §8.1.4 and §8.2.4 (who may test a motor), and its ballot form [9]; the 2022 record holds that TIA's four
  ballot papers, dated 2016, the last saying it "HAS NOT achieved the ¾ majority vote needed" [9b]; the 2026 and 2030
  records hold none [8]. None names §7.8.
- **A control.** The same service lists NFPA 25's 2026 errata (25-26-1) and two TIAs, so it does show them [18].
- **File names.** NFPA posts these as `Errata_<code>_<yy>_<n>.pdf` and `TIA_<code>_<yy>_<n>.pdf`; for 1125 every
  name tried for the 2017, 2022 and 2026 editions (n = 1, 2) answers 404, while NFPA 25's answer 200 [8].
- **Bound (Inference).** Every first and second revision and public input or comment of the 2021 and 2025 cycles is
  counted above, and none touches §7.8.3 or §7.8.4. A later change would need an errata or TIA, and none is listed as
  of 2026-12-10. Only an edit between the second draft and print remains unchecked.

## What this suggests

- **For #1813:** start `MotorDelay` and the optimum delay at the curve's 5%-of-peak fall, citing NFPA 1125-2026
  §7.8.4 (unchanged since the 2001 draft). Expected effect as delay-clock-start §3 gives it: charges fire earlier and
  optimum delays read longer by a median 0.067 s, 0.30 s at the 90th percentile and 3.65 s on the L400.
- **Don't use 2% for the delay.** The 2% end is §7.8.5's, for impulse only. Using it would move the datum by a
  median 0.035 s and up to 1.69 s off the 5% fall that NFPA 1125 and CAR state, and that NAR and TMT follow by
  deferring to NFPA 1125 (**Inference**, delay-clock-start §2).
- **Impulse.** A simulator that integrates the whole curve is within 0.08% of the 2026 window on 90% of default
  curves; no change is needed. A page that cites the certified impulse's window should name the 2026 edition's 2% end
  and note that certificates issued under earlier editions ended at "last measurable thrust" (a plugged motor's, where
  all action had ceased).
- **Docs.** delay-clock-start §1's **Inference** that §7.8.4 "likely reads the same today" can cite this note as read;
  its puzzle about FR-3's mismatch is answered in §3 here.

## Open questions

- The printed 2022 and 2026 editions: NFPA's records flag the 2022 edition for free access (a sign-in, not tried)
  and the 2026 edition not. An editorial change after the second draft is the only gap this leaves.
- Whether NAR, TMT and CAR apply the 2026 §7.8.5 end yet: their manuals cite NFPA 1125 with no edition
  [delay-clock-start §2]. The catalog carries no certification dates to tell which edition a curve was reduced by.
- Why the committee chose 2%: no statement, minute or ballot comment says. The committee's next minutes, or
  the submitter, might.
- The Internet Archive's index answered 503 ("Temporarily Offline") twice on 2026-12-10, so earlier states of the
  1125 document lists were not checked; NFPA's current lists were.

## Sources

Read 2026-12-10. `D/` is `https://docinfofiles.nfpa.org/files/AboutTheCodes/1125/`. NFPA's reports carry no license;
they are NFPA's, posted free: cited here, with copies only under the private `refs/` cache (this topic's and
delay-clock-start's), never committed. Pages are the reports' printed "n/N" or "n of N" markers.

1. NFPA 1125 Second Draft Report, Annual 2025 cycle (2026 edition), base 2022 edition, `D/1125_SDR_A2025.pdf`,
   printed 2025-01-24; §7.8 on p. 29/41, §8.2.7 after it.
2. Second Draft Report, Annual 2021 cycle (2022 edition), base 2017 edition, `D/1125%20A2021%20SDR.pdf`, printed
   2020-12-21; §7.8 on p. 30/41.
3. First Draft Report, Annual 2025 cycle, base 2022 edition, `D/1125_FDR_A2025.pdf`, printed 2024-03-14; §7.8 on
   p. 30/43 (rendered and read as an image to see the strike-through).
4. Second Draft Report, Annual 2016 cycle (2017 edition), base 2012 edition, `D/1125_SDR-A2016.pdf`, p. 21 of 30.
5. First Draft Report, Annual 2021 cycle, base 2017 edition, `D/1125_A2021_FDR.pdf`, p. 29 of 42.
6. Public Input No. 1-NFPA 1125-2023 with response, `D/1125_A2025_PYR_AAA_FD_Ballot_PIResponses.pdf`, p. 1/1
   (rendered and read as an image).
7. PYR-AAA first draft meeting minutes, 2023-10-25/26,
   `D/1122_1123_1124_1125_1127_A2025_Pyr_AAA_FD_MeetingMinutes_10_23_3.pdf`, item 9; second draft minutes,
   2024-10-02/03, `D/1125_A2025_PYR_AAA_SD_MeetingMinutes_10_24.pdf`, item 7.
8. NFPA document data for NFPA 1125, `https://www.nfpa.org/api/docinfo/jsondata/<edition id>?docInfoPageItemID=`
   `36d32454-ae4b-4135-a601-61f872565136`; edition ids 2017 `5b1b042b…`, 2022 `8cb54fd4…`, 2026 `b1e4ca37…`, 2030
   `948d8d0c…`, from <https://www.nfpa.org/codes-and-standards/nfpa-1125-standard-development/1125>.
9. Proposed TIA No. 1238 (NFPA 1125-2017, §8.1.4 and §8.2.4), `D/Proposed_TIA_1238_NFPA_1125.pdf`; 9b its final
   ballot memo, 2016-11-01, `D/1125_A2016_PYR_AAA_TIA_1238_Ballot_Final.pdf`.
10. NFPA 1125 Report on Proposals, 2001 cycle, p. 528, as cited in [delay-clock-start](delay-clock-start.md) [1].
11. Annual 2021 public comments with responses, `D/1125_A2021_PYR_AAA_SD_Ballot_PCResponses.pdf`.
12. Annual 2021 public input responses, `D/1125_A2021_PYR_AAA_FD_PIResponses.pdf`.
13. Annual 2021 first revisions with statements, `D/1125_A2021_PYR_AAA_FD_FRStatements.pdf`.
14. Annual 2025 first revisions with statements, `D/1125_A2025_PYR_AAA_FD_FRStatements.pdf`, p. 3/4.
15. Annual 2025 first draft ballot, final results, `D/1125_A2025_PYR_AAA_FD_BallotFinal.pdf`, p. 5/8.
16. ThrustCurve.org catalog captured 2026-10-28, `crates/hpr-motor/data/thrustcurve/`, default curves ranked as in
    delay-clock-start [16]; script and output `refs/research/nfpa-1125-2026-timing-clauses/scripts/`.
17. NFPA site script `https://www.nfpa.org/_next/static/chunks/4409-78c5f8fb089e9095.js` (the document-list groups).
18. NFPA document data for NFPA 25, 2026 edition, same service; its errata
    `https://docinfofiles.nfpa.org/files/AboutTheCodes/25/Errata_25_26_1.pdf` answers 200.
