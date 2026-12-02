# ADR-399: Intel Macs may wait for a later release (2026-12-02)

- **Status:** accepted; amends [ADR-395][adr-395] decisions 1 and 3: [#438][i438] may drop from release 0.2 if it would hold the release
- **Summary:** ADR-395 put Intel Macs in release 0.2 with no way out: if #438 couldn't be done, M10.2a would wait on Neer. Neer wants the Intel Mac download, but not at the cost of a long delay. So #438 now has a limit. Once it is the last of M10.2a's issues still open, it gets one session of its own. If that session doesn't close it, it drops: an ADR records what failed, the issue stays open, and 0.2 ships the five platforms the release builds, with the CHANGELOG and the install page saying the Intel Mac download comes in a later release.

[adr-395]: 0395-m10-2-in-two-the-releases-issues-then-the-release.md
[adr-222]: 0222-six-platforms-tested-on-every-pull-request.md
[m10-2a]: ../decisions-and-roadmap.md#m10-2a
[i438]: https://github.com/nrdptel/fusionspace-eridanus/issues/438

**Context.** [ADR-395][adr-395] split release 0.2 so that [M10.2a][m10-2a] fixes ten open issues
first. Nine of them may become known gaps, each by an ADR with its measurement. The tenth,
[#438][i438], adds Intel Macs, the sixth of [ADR-222][adr-222]'s platforms, and ADR-395 decision 3
gave it no such way out: if it couldn't be done, M10.2a was blocked until Neer decided. Neer has
since decided ahead of time: the Intel Mac download is wanted in 0.2, but if it would cause a long
delay, it can drop. The Intel runner's first run failed one optimizer test by one seed of 20 and
couldn't install `cargo about`, so the size of the work isn't known until someone tries it.

**Decision.**

1. **#438 stays in M10.2a and is tried.** Its *done when* is still the measure: `macos-15-intel`
   back in CI's and the release's matrices with every check green, and the docs listing the
   Intel Mac archive and wheel.
2. **Its limit is one session.** Once #438 is the last of M10.2a's ten issues still open, it gets
   one session of its own. If that session doesn't close it, #438 drops from 0.2. It drops sooner
   if a measurement shows the fix is out of reach, such as a tool that has no build for Intel
   Macs and no way around it.
3. **Dropping it is recorded.** An ADR gives what failed and what is left, #438 stays open for a
   later release, and M10.2a counts as met without it. M10.2b ships the five platforms the
   release builds, and the CHANGELOG and the install page say the Intel Mac download comes in a
   later release. It isn't one of ADR-162 §2's known gaps about the results, since it doesn't
   change what `hpr` reports.

**Consequences.** The queue and the roadmap are unchanged: M10.2a's *done when* is still
ADR-395's, as this ADR amends it. 0.2 waits at most one session for Intel Macs.
