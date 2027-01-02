# The app

Open a rocket design in a window, look at it from the side and in 3D, and read what its flight
would be.

The app is the simulator behind `hpr sim` with a window in front. It opens OpenRocket's `.ork`
files and HPR's own `.hpr` and `.hprz` files on macOS, Windows and Linux. It works with no network,
and it changes nothing in the file you open. This is its first piece: it doesn't edit, plot or save
yet ([what is not here yet](#what-is-not-here-yet)).

> **How far to trust it.** The app adds no physics. On every change, a test opens the repository's
> 20 public `.ork` files, which hold 22 motor configurations. The app flies 13 of them, each to `hpr sim`'s
> own numbers, and says why it doesn't fly the other nine. So a number here is worth what
> `hpr sim`'s is: [Accuracy](accuracy.md#real-flights) says how far its apogees were from real flights'.
> Every flight starts from a vertical 1.5 m (4.9 ft) rail in no wind at sea level, which isn't your
> field. From a higher site, or on a day warmer than the standard atmosphere, a rocket can climb
> higher than it shows. The motor's own instructions and your range safety officer decide.

It isn't published yet, so you build it from this repository. The app's own code is
source-available, not open source: anyone may read, run and change it, but not sell a competing
product made from it, and each version becomes Apache-2.0 two years after it ships
([its license](https://github.com/nrdptel/fusionspace-eridanus/blob/main/apps/LICENSE.md)). The
simulator inside it stays under MIT or Apache-2.0.

## Build it

You need macOS 14 or later, Windows or Linux. You also need the Rust toolchain
([what you need](getting-started.md#what-you-need)) and [Node.js](https://nodejs.org/) 24 or later.
Linux needs the system's web view too: `libwebkit2gtk-4.1-dev` and `librsvg2-dev` on Debian and
Ubuntu. On Windows, run the commands below in Git Bash, which comes with
[Git for Windows](https://gitforwindows.org/): one of them is a shell script.

Get the repository ([getting started](getting-started.md)). The app's screen is a web page inside
the program. From the repository's root, install that page's packages, then build it:

```bash
cd apps/ui
npm ci --ignore-scripts
npm run engine
npm run build
```

Then build the program and open it:

```bash
cd ../desktop
cargo run --release
```

The same page also runs in a browser, on the engine built as
[WebAssembly](c-and-the-browser.md): `npm run dev` in `apps/ui` prints its address.

## Read a first flight

1. Choose **Open the example rocket**. It is the rocket of [Fly your .ork](fly-your-ork.md). To
   open your own, choose **Open…**, or drop the file on the window.
2. The drawing shows the rocket to scale, its nose to the left. What the airframe hides is dashed.
   Two marks show the [center of gravity](glossary.md#center-of-gravity-cg) (CG) and the
   [center of pressure](glossary.md#center-of-pressure-cp) (CP) as the rocket leaves the rail.
3. The result is on the right. The apogee comes first, about 1,040 m (3,410 ft) for the example.
   That is rounded here, and the app shows it to the meter or the foot, so its digits differ. Its
   range takes a few seconds more, or longer on a slow computer: it comes from a thousand flights
   with the inputs varied a little.
4. Click a part, in the list or in the drawing, to read its sizes and its mass. Escape puts them
   away.
5. The **Motor** list holds the file's motor configurations. Choose another to fly it.

Units and theme are in the **View** menu, and in a browser at the window's foot. The *field* theme
is for reading a screen in full sun.

## What the numbers say

- **Apogee** is the height of the rocket's center of gravity above the launch site, or above ground
  level (*AGL*) on a flat field. Under it are two ranges, with how many logged flights such ranges
  held. A "90% range" held 51 of 60 logged flights, not 90% of them ([the apogee's
  ranges](cli.md#the-apogees-ranges)). Where a rocket has motors in more than one mount, a note under the
  ranges says that they may be too narrow. The air is thinner at a higher site, so a rocket climbs higher
  there: from a site at 1,200 m (3,940 ft), `hpr sim` flies the example about 80 m (260 ft) higher.
- **Static margin** is how far the CP is behind the CG, in body diameters, called calibers (*cal*;
  [stability margin](glossary.md#stability-margin)). It is given on the pad, off the rail and at its
  least before apogee, each rounded down. The drawing's CG and CP are the ones off the rail. The
  margin on the pad may read high, because the app takes the motor's center of mass at its middle.
  For most 54 to 98 mm (2.1 to 3.9 in) motors, a model finds that this adds 0.01 to 0.30 calibers of
  margin that isn't there. No smaller motor has been sized
  ([which way that errs](physics/motor.md#which-way-the-mid-length-center-errs)). The app says so
  under the number, and also where a motor is drawn further forward than a real case would sit. With
  one fin set behind another, as on most two-stage rockets, every margin shown reads high. Then the app
  gives how low each can go ([a fin set behind another](physics/aero.md#a-fin-set-behind-another)). A
  file can count its margins in less than the widest body's diameter, which makes each one read
  larger. The app then gives both diameters beside the margin.
- **Speed off the rail** is rounded down too, so rounding never lifts it over a limit. It can still
  read high, as for a design with no rail buttons. Then it says *At most*, and why. For a design with
  two or more rail guides, the slower speed *with one guide left* stands under it. That is the moment
  the rocket is first free to turn, and some competitions count it
  ([the command line](cli.md) gives both too).
- *This file was set to fly another launch* appears when the file's own OpenRocket simulations have
  another rod, lean, site height or wind. The app flies its own launch and not that one. A shorter rod, for
  one, means less speed off the rail than the app shows.
- **Top speed** is rounded up, since a fin is judged by it. If it came in a fall from apogee with no
  parachute open, the app says it is no prediction.
- *Cautions* name what makes a number less sure. The app shows each warning in the
  flight's report ([C and the browser](c-and-the-browser.md) says which those are).
- A rocket that is unstable under power gets the words *Not a prediction* in place of an apogee.

If a file doesn't open, the app says what happened, why, and what to do. The design you had open
stays open. If the app left something out of a file, the count is under the parts. Click it to
read them. A file whose airframe wasn't read whole is drawn and not flown, and the app says which
part is missing.

## What is not here yet

- The rail, the wind and the site's height can't be changed yet. In the command
  line they can ([the command line](cli.md)).
- Editing and saving, plots, a landing spread, motor and part pickers, and flight logs aren't here.
  They come in [M9.1's next increments](decisions-and-roadmap.md#m9-1).
- A motor that is neither in the app's built-in catalog nor carried in the file isn't flown, even one `hpr sim` has fetched
  ([how `hpr sim` gets one](fly-your-ork.md#fetch-a-motor-the-simulator-doesnt-have)). The design is
  still drawn.
- Rockets that come apart in flight, such as two-stage ones, are drawn and not flown, and the app
  says so. `hpr sim` flies them.
- No installer is published. The first download is planned with [the beta](decisions-and-roadmap.md#m10-5).
- No person has yet tried it by hand. So far only automated runs on macOS, Windows and Linux open
  and fly two rockets, draw one of them, and refuse a damaged file. On Linux the 3D view has been tried only on a software renderer.

## How long it takes to open

It should show a result within 10 seconds the first time it is opened, and within 2 after that. It
has been timed only on rented test machines, and on some it misses that ([the
measurements][adr-465]):

- On Linux it took up to 3.3 seconds the first time and about half a second after. On a machine
  whose desktop services never started, it waited about 25 seconds for them first.
- On sixteen new Windows machines, whose web view had never run, the first launch took 5.6 to 30.3
  seconds and the second 0.9 to 13.9. Most of the later ones took under 2.
- On Macs the later launches mostly took 1 to 3 seconds. On those where an empty window was
  timed beside the app, it alone took 1.4 to 2.5 seconds.

So on a Mac most of a later launch looks like the system starting its web view. On Windows, nearly
all of a slow first launch comes before the app's own page begins, and could still be partly the app's. The automated check
warns when the first launch, or the middle one of the five after it, is over its time, and lets it
pass within set limits. One slow launch among the five passes with no warning. No one has timed it on an ordinary computer yet
([evidence row G43](evidence.md#g43)).

[adr-465]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0465-m9-1-the-desktop-app-in-six-increments.md
