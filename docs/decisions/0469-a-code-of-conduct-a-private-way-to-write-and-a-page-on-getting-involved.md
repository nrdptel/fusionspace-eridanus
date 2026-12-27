# ADR-469: A code of conduct, a private way to write, and a page on getting involved (2026-12-27)

- **Status:** accepted; carries out [ADR-275][adr-275] §7 for [M0.13b][m0-13b]
- **Summary:** The repository has a code of conduct, the Contributor Covenant (version 3.0). A report about someone's conduct goes to the maintainer through GitHub's private report form, which is now switched on, or to GitHub's own staff. A new page, Getting involved, lists club finders, youth programs in ten countries, and mentoring, each by its organizer's own page. It gives no fees and no single age for high power, and a test fails it a year after its rows were read. An issue form asks for barriers to access, which are answered like bugs.

[adr-275]: 0275-the-2026-10-14-awareness-and-care.md
[m0-13b]: ../decisions-and-roadmap.md#m0-13b

**Context.** [ADR-275][adr-275] §7 asked for the things a notice strip can't do: a code of conduct
with a way to reach the maintainer, a page on getting involved, and an issue form for a barrier to
access. A code of conduct is only as good as its way to report, and until now the project had no
private one: every way to write was a public issue.

**Decision.**

1. **Private reports go through GitHub's own form.** *Private vulnerability reporting* is switched
   on for the repository. Its form opens a draft that the reporter and the maintainer can read and the
   public can't. It needs no address to publish and no mailbox to watch. It has two costs: the
   reporter needs a GitHub account, and GitHub words the form for security holes, so the code of
   conduct says to use it anyway. The form also gives a real security hole a private way in, which
   the project lacked.
2. **The code of conduct is the Contributor Covenant, version 3.0,** changed in two places only: the ways to
   report are filled in, and the template's note to its editor is taken out. The project has one
   maintainer, so the text says so, and sends a report about the maintainer to GitHub. The file
   keeps its own license, CC BY-SA 4.0 ([third-party notices][notices]).
3. **[Getting involved][page] links organizers and restates few facts.** Each row was read on its
   organizer's own page ([the research][research]). Fees are left out, since most change each
   season. The page gives no single age for high power under 18, because the bodies' rules differ: it gives each
   body's own.
   Programs known only from news reports, and bodies whose sites are down, are left out.
4. **Pages of outside rows go stale after a year.** Getting involved and [Help lines][help] each
   name the one day their rows were read. The awareness table's check, `cargo xtask awareness`, and its
   test now fail either page a year after that day.
5. **A barrier to access has its own form,** labeled `accessibility`. It doesn't ask for a reason or a
   condition, and it names the private form for anyone who would rather not write in public.

**Consequences.** Someone has to read the page's rows again each year. The maintainer now
gets private reports on GitHub and has to answer them. With M0.13b done, [M0.13][m0-13] is complete.

[help]: ../help.md
[m0-13]: ../decisions-and-roadmap.md#m0-13
[notices]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/THIRD-PARTY-NOTICES.md
[page]: ../getting-involved.md
[research]: ../research/getting-involved-programs.md
