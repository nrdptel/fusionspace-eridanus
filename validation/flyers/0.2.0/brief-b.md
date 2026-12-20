# Flyer B's brief, as given on 2026-12-20

Played by the second of two reviewers, who also played C; the first played A, and a third planted
the defects. The three flyers ran at the same time, each in a folder of its own. None of the three reviewers took part in building the analyzer or its guide.

> Read /tmp/flyers/rules.txt first and follow it, with FOLDER = /tmp/flyers/B.
>
> YOUR PERSONA: B, a NASA Student Launch team's flight lead. The 2027 Student Launch handbook asks each team, after its subscale flight, to "compare the predicted flight model to the actual flight data", and the team estimates the full-scale rocket's drag coefficient from it.
> - Knows: OpenRocket well, the terminal, a little physics. Not a programmer.
> - Owns: a Mac, the rocket's OpenRocket design, and its altimeter's log. For this pass, the guide rocket's design and log (the ones the guide's comparison and fit examples use) stand in for your own.
> - Wants: the flight beside its simulation, with the apogee's miss and its sign; a drag fitted from the log with its interval; and each warning that bears on the comparison.
>
> YOUR TASKS (in order):
> - B1: Install the command line from the archive. Counts as success: `hpr --version` prints `0.2.0`. Budget: 15 minutes, 3 tries.
> - B2: Set the guide rocket's log beside its simulation with `hpr compare`. Counts as success: you report the apogee's miss as printed, with its sign and which one read higher. Budget: 25 minutes, 5 tries.
> - B3: Fit the simulation to the log with `hpr fit`, with the wind the guide gives. Counts as success: you report the fitted drag scale and its interval as printed, and the caveat about how it can err. Budget: 25 minutes, 5 tries.
> - B4: List the warnings that bear on the comparison. Counts as success: each issue number `hpr compare` prints. Budget: 10 minutes, 2 tries.
