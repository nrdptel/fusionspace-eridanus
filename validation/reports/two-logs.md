# Two logs of one flight: the clock offset

Written by `cargo xtask two-logs`; don't edit it by hand. How the offset is read: [reading a flight log](../../docs/reading-a-flight-log.md). What it checks: each flight carries two simulated loggers, each with a clock of its own, and the offset their two liftoffs give is held to the true one. It says how well a shared liftoff recovers a clock offset on HPR Sim's flights, not on a real airframe. The two-logger sets fly the loggers whose files may hold a liftoff: an RRC3's starts in the climb and a GNSS tracker's holds no pressure, so neither gives an offset. The staged set draws them all.

The offset's 90% interval takes the shares -0.0532 and 0.0498 of its bound, fitted on 787 offsets of the two-logger calibration set. It is wider by what a pad that drifted, a gap by liftoff or a log's first samples may add, as on 332 more of that set's.

| Set | Flights | Offsets given | Within the bound | Largest share of the bound | Median error, s | 90% of errors under, s | Largest error, s | Median bound, s |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| pair-a | 1000 | 569 | 569 | 0.129 | 0.0322 | 0.0788 | 0.198 | 1.49 |
| pair-b | 1000 | 570 | 570 | 0.142 | 0.0313 | 0.0717 | 0.195 | 1.49 |
| staged | 200 | 33 | 33 | 0.0481 | 0.0128 | 0.0426 | 0.0662 | 1.49 |

## The 90% interval

ADR-257's test: per tail a 99.9% Clopper–Pearson band holding 5%, the count inside holding 90%; the probes must fail it. It is on the intervals made of the shares alone. The wider ones must miss no more than they state: at least 9 truths in 10 inside and no more than 1 in 20 on a side.

| Set | Below | Inside | Above | Passes | narrowed to 0.8 | widened to 1.25 | shifted down one standard error | Wider ones, below / inside / above |
|---|--:|--:|--:|---|---|---|---|---|
| pair-a | 23 | 372 | 15 | passes | fails | fails | fails | 2 / 156 / 1 |
| pair-b | 17 | 407 | 17 | passes | fails | fails | fails | 0 / 128 / 1 |

## Offsets withheld

A log with no liftoff sits on no timeline.

| Set | Reason | Flights |
|---|---|--:|
| pair-calibration | ShortPad | 881 |
| pair-a | ShortPad | 431 |
| pair-b | ShortPad | 430 |
| staged | ReceiverDropout | 51 |
| staged | ShortPad | 116 |

## By logger pair

| Set | Loggers | Offsets | Largest share of the bound |
|---|---|--:|--:|
| pair-a | altos + altos | 36 | 0.0731 |
| pair-a | altos + eggtimer | 40 | 0.0703 |
| pair-a | altos + imu-500hz | 91 | 0.0888 |
| pair-a | altos + perfectflite | 69 | 0.129 |
| pair-a | eggtimer + eggtimer | 13 | 0.0478 |
| pair-a | eggtimer + imu-500hz | 57 | 0.0804 |
| pair-a | eggtimer + perfectflite | 49 | 0.126 |
| pair-a | imu-500hz + imu-500hz | 58 | 0.07 |
| pair-a | imu-500hz + perfectflite | 111 | 0.0891 |
| pair-a | perfectflite + perfectflite | 45 | 0.0717 |
| pair-b | altos + altos | 36 | 0.0655 |
| pair-b | altos + eggtimer | 33 | 0.071 |
| pair-b | altos + imu-500hz | 97 | 0.142 |
| pair-b | altos + perfectflite | 84 | 0.104 |
| pair-b | eggtimer + eggtimer | 8 | 0.042 |
| pair-b | eggtimer + imu-500hz | 48 | 0.0617 |
| pair-b | eggtimer + perfectflite | 46 | 0.0885 |
| pair-b | imu-500hz + imu-500hz | 69 | 0.0649 |
| pair-b | imu-500hz + perfectflite | 106 | 0.0754 |
| pair-b | perfectflite + perfectflite | 43 | 0.0671 |
| staged | altos + altos | 1 | 0.00293 |
| staged | altos + imu-500hz | 7 | 0.0481 |
| staged | altos + perfectflite | 2 | 0.0245 |
| staged | eggtimer + imu-500hz | 2 | 0.0241 |
| staged | eggtimer + perfectflite | 4 | 0.019 |
| staged | imu-500hz + imu-500hz | 7 | 0.0344 |
| staged | imu-500hz + perfectflite | 9 | 0.0295 |
| staged | perfectflite + perfectflite | 1 | 0.0271 |
