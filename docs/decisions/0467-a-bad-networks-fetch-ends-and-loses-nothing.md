# ADR-467: On a bad network a fetch ends in a stated time and loses nothing (2026-12-25)

- **Status:** accepted; replaces [ADR-117][adr-117]'s decision 4, the cache's two files for a URL; amends [ADR-118][adr-118]'s decision 1, on redirects and the time allowed; extends [ADR-466][adr-466]'s decision 4, which leaves alone a service that refuses, to one that can't be reached
- **Summary:** `hpr`'s online commands were run against a server that stalls, trickles, signs in, cuts short and redirects, with a full, read-only, damaged or shared cache and a wrong clock. A command now waits on one service for two minutes at most (`hpr motors update` 11). An answer that can't be saved is used and says so. A saved answer is one file with a check of its bytes. A request over HTTPS is never redirected out of it. Only text written as a motor's or a maker's name is goes to ThrustCurve.org, so a path typed there doesn't.

[adr-117]: 0117-m5-1-split-the-cache-and-offline-mode.md
[adr-118]: 0118-m5-1b-http-over-the-cache.md
[adr-466]: 0466-every-part-past-the-tube-is-the-rails-aft-end.md
[page]: ../online-data.md#at-a-launch-site

**Context.** A launch site is where HPR Sim is used and where the network is worst. The offline rule was
tested with no network at all, never with half of one. Two faults were known from reading. A fetched
answer was lost when the cache couldn't be written. Each request could take 60 s, with up to four in
turn for one motor.

**Decision.**

1. **A server that can't be reached is asked once.** A `Transport` says so with
   `TransportError::Unreached`: no address, no connection, no whole answer in time, or a certificate
   refused. The client then leaves that server alone for 30 s (`UNREACHED_S`), and every URL of it gets the
   saved copy or the same reason at once. An answer that came and can't be used, or a server that hangs up,
   is `Failed`: it's about its one URL, and costs no time to ask about again. A clock set back ends the wait.
   *Not chosen:* closing the server for the client's life, as a mended connection should be
   found again in a program that keeps one client.
2. **Finding a host and connecting get 20 s each,** inside the request's 60 s, which stays: a small answer
   on a slow link needs it. Not 10 s: `ureq` shares the time among a host's addresses, the first getting
   the most, so where the first leads nowhere the second would have too little for a slow handshake.
   `ureq` reads the clock before a handshake and before each encrypted record, then gives every read of the
   socket the time that was left. So a server that trickles either could hold a request far past the limit.
   `Http` now runs each request on a thread of its own, and stops waiting for it when the time is up.
3. **`Client::with_patience` bounds the sum.** A slow server that does answer closes nothing, so requests
   add up. The command line asks nothing more of a server it has waited on for 60 s, and lets the request
   under way finish: two minutes at most. `hpr motors update` makes two requests for each motor that may be
   newer, and has 10 minutes; what it read is saved for a day, so the next run goes on from there. No limit
   is set for a library's caller, whose client may live for days.
4. **An answer that can't be saved is still the answer.** `Fetched::not_saved` holds the reason, and each
   command prints it, since the next run offline won't have it. `hpr motors fetch` fails after showing the
   motor: it's run to have the motor at the field, and a script reads its exit status. With `--json` its one
   document is still the motor's, and says why. `hpr compare` and
   `hpr fit`, which fetch a motor too, now say that one is old or unsaved, as `hpr sim` does.
5. **A saved answer is one file,** `<key>.answer`: a line of JSON with the URL, the time, the length and a
   64-bit FNV-1a hash of the URL, time and bytes, then the bytes. It's written to a temporary name, flushed
   to the disk and renamed. Before, a crash between two renames left a new body beside an old date, and a
   body cut short or changed on the disk read as whole. FNV-1a finds damage, not a forger, who could write
   the cache anyway. A flush that fails is a save that failed, and the copy before stays; a drive that has no
   such operation, as some network ones don't, saves without it.
   The two files that release 0.2 and earlier wrote are still read, and the later fetched of the two forms
   answers. They stay, as an older release may share the folder, but for a pair dated later than a new save,
   which would hide it.
6. **A request over HTTPS is never redirected to an address without it.** What a request carries, a launch
   site among it, stays encrypted.
7. **A web page, an untrusted certificate and one out of date each have their own words,** as a sign-in page
   and a lost clock cause them at a field and "check the connection" helps with neither. `rustls` becomes a
   direct dependency to tell them apart by type. It was in the tree through `ureq` already.
8. **A copy dated after the clock says that one of the two dates is wrong,** offline too. A clock that is
   slow by days makes an old copy look fresher than it is, and nothing here can tell.
9. **A motor in hand survives the network.** When the list that may hold the curve file asked for can't be
   had for any reason, the files already read are used, as they were for a refusal. `hpr motors search
   --in-stock` reads the whole list's copy when the network is gone, as it did offline.
10. **Only text written as a name is goes to ThrustCurve.org.** The rule says what a name looks like, not what a
    path does: a list of what paths hold always missed some. A name starts with a letter or a digit and has
    only letters, digits, spaces and a few marks. A word with a slash, or with a dot before its end, passes only
    if the whole word is a form that real names have one in: part of an A (`1/2A3`), a thrust in tenths
    (`A0.6`), two propellants in capitals (`F27R/L`, `7521-M840-WH/LB-P`), two makers known by name (`AMW/ProX`)
    or initials (`R.A.T.T.`). Checking only what stood beside the mark let `someone-L3-HP/AB` and
    `someone_J350.001` past. An option in the quotes and a blank name are refused too. Every maker and motor in
    ThrustCurve.org's catalog of October 29, 2026 passes, as does a design that names no maker. A folder's name
    typed alone passes too, and so would a folder and file in capitals that spell such a form (`K54MM/ME`):
    nothing tells them from a motor's.
11. **Four tests hold the privacy page to the code** ([#1996](https://github.com/nrdptel/fusionspace-eridanus/issues/1996)):
    every host the crate's source names is on the page, every parameter and every header of every request is
    either a constant or in the page's words, and the site is rounded as the page says.
12. **An answer that is only the start of the saved copy doesn't replace it.** An answer sent without its
    length ends wherever its connection does. A sounding cut exactly between two lines read as one that stops
    lower, and took the whole one's place. The copy answers, marked stale with the reason. This compares
    bytes, so it misses a part of a sounding whose earlier lines the archive changed after the copy was saved.
    Should a service ever shorten an answer for good, the old copy stays until its file is deleted.

**Consequences.** [The page on online data][page] gives the times, and what each fault does. `rcgen` 0.14
(MIT or Apache-2.0) is a new test dependency, so the encrypted path is tested in CI for the first time.
`TransportError` and `Fetched` gain a variant and a field, so this goes in a minor release. Release 0.2
or earlier doesn't read what this one saves: on a shared cache it fetches again, or offline has none.

**Left.** A forecast saved with `hpr weather --output` keeps no date, so `hpr sim --weather` can't say how old
it is. It warns on every such flight that the file keeps no time
([#1263](https://github.com/nrdptel/fusionspace-eridanus/issues/1263)). The time to find a host isn't tested,
as no test may ask a real resolver. An answer sent without its length and cut short can't be told from a whole
one by the transport, encrypted or not: `ureq` takes a connection closed with no goodbye for the end. So each
reader has to refuse a part. The Wyoming reader now refuses one that stops inside a line. One cut exactly
between two lines reads as a sounding that stops lower, unless it's only the start of a saved copy.
