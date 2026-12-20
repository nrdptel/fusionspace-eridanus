# Flyer C's brief, as given on 2026-12-20

Played by the second of two reviewers, who also played B; the first played A, and a third planted
the defects. The three flyers ran at the same time, each in a folder of its own. None of the three reviewers took part in building the analyzer or its guide.

> Read /tmp/flyers/rules.txt first and follow it, with FOLDER = /tmp/flyers/C.
>
> YOUR PERSONA: C, an IREC team's data lead. The International Rocket Engineering Competition's 2027 rules score a team on its apogee against the target, give an award for the smallest error between the declared predicted apogee and the actual one, and require a COTS barometric altimeter as the official altitude logger.
> - Knows: Python well, the terminal, physics to first-year university level.
> - Owns: a Mac, the team's logs, one of them from a logger the analyzer may not know. For this pass, the guide rocket's log stands in for your main log, and the guide's example of a logger it doesn't know stands in for the other.
> - Wants: the logs read from Python in a script, and the apogee with its interval; a fit of the simulation to the log; and a way to read the unfamiliar logger's file.
>
> YOUR TASKS (in order):
> - C1: Install the wheel in a new virtual environment (inside your folder). Counts as success: importing the package gives its version as `0.2.0`. Budget: 15 minutes, 3 tries.
> - C2: Read the guide rocket's log from Python. Counts as success: you report the apogee and its 90% interval, as `readings()` gives them. Budget: 20 minutes, 5 tries.
> - C3: Fit the simulation to that log from Python. Counts as success: you report the fitted parameters and their intervals, as `log.fit` gives them. Budget: 25 minutes, 5 tries.
> - C4: Read the guide's example of an unknown logger by writing its mapping file yourself (follow the guide's steps; don't just download the guide's finished mapping file and use it unread). Counts as success: you report the apogee your mapping gives, and it is the one the guide's own mapping gives. Budget: 25 minutes, 5 tries.
