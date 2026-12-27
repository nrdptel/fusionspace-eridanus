# One design, edited together: a scoping note for later

**Bottom line:** a school team could work on one rocket at the same time, each on their own
computer, through a shared link and with no account. Nothing is built yet. It comes after release
1.0, once the web app it runs in is out ([M9.3][m9-3]). This note says what [M9.9][m9-9] should do,
what has to be built and what today's work must keep possible ([ADR-470][adr-470]). It was written
on December 26, 2026, and nothing in it has been tried.

## What a team would do

Today a team passes one design file around. When two members change it at once, one of them has to
make their changes again by hand. With M9.9:

1. One member shares the open design and sends the link.
2. A teammate opens the link in a browser. The rocket is there, already flown, with nothing to
   install.
3. Each sees the others' changes within a second, and who is on which part.
4. Someone who loses the connection keeps working. Their changes join the others' when it is back.
5. Anyone saves the design as a file, as before.

Each person's own computer flies the rocket. The server in between, the relay, only passes small
messages on. It needs no simulator, so it stays cheap to run.

## What has to be built

The planned edit model ([M8.2][m8-2]) will make each change a command on one part, named by an id that never
changes. Two people who change different values don't clash. What is missing is the rest:

- One order for changes that do clash. When two people change one value, everyone ends with the same
  one, and both are told which stood.
- Undo of your own last change, never a teammate's.
- Ids that can't collide when two people add a part in the same moment.
- A relay that can't read the design. The browser encrypts it, and the key travels in the link after
  the `#`, the part a browser never sends to a server. The relay still sees each member's network
  address, and when a message passes and how long it is.

## What it might cost to run

On Cloudflare's [free plan][pricing], as read on December 26, 2026, a relay may take 100,000 requests
a day, and 20 incoming live messages count as one. Ten people who each make a change a second for two
hours send 72,000 messages, which count as 3,600 requests. The paid plan starts at $5 a month. This is
arithmetic, not a measurement.

## When M9.9 is done

1. In a property test, two to ten editors add, change, remove, move and undo in any order, some of
   them offline for a while, and all end with the same saved file.
2. Undo takes back your own last change, and a test shows that a teammate's stays.
3. A test reads every request the page sends and finds neither the key nor any part of the design in
   the clear. A link can also be made that only shows the design.
4. Without the relay, everything else in the app works. The relay's code is in this repository, so a
   team can run its own.
5. The monthly cost at 100 teams and at 1,000 teams is measured, and whether to host it is decided on
   those numbers.
6. Two windows side by side pass the design tasks of [M9.1][m9-1] in Chromium, Firefox and WebKit.

## What today's work must keep possible

- A screen changes a design only through a command of the edit model, never by writing the whole
  design over.
- An editor can be given a random start of its own for new ids.
- The [privacy page](../privacy.md) says that HPR Sim never uploads your designs. That stays true for
  every design nobody shares. For a shared one, the page has to say what is passed on and to whom.

[adr-470]: ../decisions/0470-work-that-is-ready-goes-first-in-the-queue.md
[m8-2]: ../decisions-and-roadmap.md#m8-2
[m9-1]: ../decisions-and-roadmap.md#m9-1
[m9-3]: ../decisions-and-roadmap.md#m9-3
[m9-9]: ../decisions-and-roadmap.md#m9-9
[pricing]: https://developers.cloudflare.com/durable-objects/platform/pricing/
