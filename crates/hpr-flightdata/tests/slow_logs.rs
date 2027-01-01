//! Logs that sample slowly or slow down, mains that open slowly, and logs that start near the top: the canopies' rates,
//! the times and the apogee hold the truth in their bounds, or are withheld with a reason (#2196, #2197, #2198).
//! Every log here is invented, and its truth is the flight it was sampled from.

use hpr_flightdata::log::{Channel, FlightLog, LogFormat, Quantity, Stated};
use hpr_flightdata::readings::{self, Reading, Readings};

const G: f64 = 9.806_65;
/// Liftoff on every log's clock, s.
const LIFTOFF_S: f64 = 20.0;
const STEP_S: f64 = 0.005;
/// The pad above sea level on a track with no zero, m.
const PAD_MSL_M: f64 = 250.0;

/// A flight worked out in steps of 5 ms: one burn, drag as the square of the speed, a drogue at the top and a main.
#[derive(Clone, Copy)]
struct Flight {
    /// How long the motor burns, s, and how hard, m/s².
    burn: (f64, f64),
    /// The speeds it falls at with nothing out, under the drogue and under the main, m/s.
    falls_at_m_s: (f64, f64, f64),
    /// The height the main opens at, m.
    main_m: f64,
    opens: Opens,
}

/// How the main opens: at a rate of `at_m_s` for `for_s`, swinging by `share` of it every `every_s`; then it settles.
#[derive(Clone, Copy, Debug)]
struct Opens {
    at_m_s: f64,
    for_s: f64,
    share: f64,
    every_s: f64,
}

const AT_ONCE: Opens = Opens {
    at_m_s: 1.0,
    for_s: 0.0,
    share: 0.0,
    every_s: 1.0,
};

struct Flown {
    heights_m: Vec<f64>,
    apogee_m: f64,
    apogee_s: f64,
    /// The main's opening: how high, m, and when, s.
    opened: (f64, f64),
    landing_s: f64,
}

impl Flight {
    fn flown(&self) -> Flown {
        let (nose_first, drogue, main) = self.falls_at_m_s;
        let (mut height, mut speed, mut t) = (0.0_f64, 0.0_f64, 0.0_f64);
        let mut heights_m = vec![0.0];
        let mut apogee: Option<(f64, f64)> = None;
        let mut opened: Option<(f64, f64)> = None;
        while apogee.is_none() || height > 0.0 {
            let thrust = if t < self.burn.0 { self.burn.1 } else { 0.0 };
            let falls_at = match (apogee, opened) {
                (_, Some((_, at))) if t - at < self.opens.for_s => {
                    let turn = std::f64::consts::TAU * (t - at) / self.opens.every_s;
                    self.opens.at_m_s * (1.0 + self.opens.share * turn.sin())
                }
                (_, Some(_)) => main,
                (Some(_), None) => drogue,
                (None, None) => nose_first,
            };
            // A canopy half opened takes no more than the speed it slows.
            let most = speed.abs() / STEP_S;
            let drag = (G * speed * speed.abs() / (falls_at * falls_at)).clamp(-most, most);
            speed += (thrust - G - drag) * STEP_S;
            height += speed * STEP_S;
            t += STEP_S;
            if apogee.is_none() && speed <= 0.0 && t > self.burn.0 {
                apogee = Some((height, t));
            }
            if apogee.is_some() && opened.is_none() && height < self.main_m {
                opened = Some((height, t));
            }
            heights_m.push(height.max(0.0));
        }
        let (Some((apogee_m, top_s)), Some((opened_m, at_s))) = (apogee, opened) else {
            unreachable!("it lands under its main, past its top")
        };
        Flown {
            heights_m,
            apogee_m,
            apogee_s: LIFTOFF_S + top_s,
            opened: (opened_m, LIFTOFF_S + at_s),
            landing_s: LIFTOFF_S + t,
        }
    }
}

impl Flown {
    fn at(&self, t: f64) -> f64 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time in the flight over its step, from 0"
        )]
        let step = ((t - LIFTOFF_S).max(0.0) / STEP_S).round() as usize;
        self.heights_m.get(step).copied().unwrap_or(0.0)
    }

    /// The times of a log from `from_s` to 20 s after landing, `every(t)` apart.
    fn times(&self, from_s: f64, every: impl Fn(f64) -> f64) -> Vec<f64> {
        std::iter::successors(Some(from_s), |t| Some(t + every(*t)))
            .take_while(|t| *t < self.landing_s + 20.0)
            .collect()
    }

    /// Its log at `times`, with noise of up to `noise_m` either way and heights in steps of `step_m`, 0 for none.
    fn log(&self, times: &[f64], noise_m: f64, step_m: f64) -> FlightLog {
        let heights = (0_u32..).zip(times).map(|(k, t)| {
            let height = self.at(*t) + noise(k, noise_m);
            if step_m > 0.0 {
                (height / step_m).round() * step_m
            } else {
                height
            }
        });
        log(times.to_vec(), heights.collect())
    }

    /// The mean rates the legs truly fell at: the drogue's from the top to the opening, the main's from there down.
    fn rates_m_s(&self) -> (f64, f64) {
        let (opened_m, opened_s) = self.opened;
        (
            (self.apogee_m - opened_m) / (opened_s - self.apogee_s),
            opened_m / (self.landing_s - opened_s),
        )
    }
}

/// Noise of up to `most_m` either way, the same on every run.
fn noise(k: u32, most_m: f64) -> f64 {
    most_m * (f64::from(k.wrapping_mul(2_654_435_761) >> 16) / 32_767.5 - 1.0)
}

/// A log on the logger's own zero.
fn log(time_s: Vec<f64>, altitude_m: Vec<f64>) -> FlightLog {
    FlightLog {
        format: LogFormat::PerfectFlitePf2,
        logger: "invented".to_owned(),
        serial_number: None,
        firmware: None,
        flight_number: None,
        stated: Stated::default(),
        time_s,
        altitude_m,
        vertical_speed_m_s: None,
        temperature_k: None,
        battery_v: None,
        channels: Vec::new(),
        events: Vec::new(),
        notes: Vec::new(),
    }
}

/// Whether a reading is given, once it is held to the truth.
fn holds(what: &str, read: Option<(f64, f64)>, truth: f64) -> bool {
    if let Some((value, bound)) = read {
        assert!(
            (value - truth).abs() <= bound,
            "{what}: read {value:.2} within {bound:.2}, of {truth:.2}"
        );
    }
    read.is_some()
}

/// Asserts that the log shows two canopies, each at its true rate within its bound.
fn shows_both(what: &str, log: &FlightLog, flown: &Flown) {
    let read = readings::read(log);
    let (drogue, main) = flown.rates_m_s();
    for (leg, rate, truth) in [
        ("drogue", &read.drogue_descent, drogue),
        ("main", &read.main_descent, main),
    ] {
        let what = format!("{what}, {leg}");
        let given = rate.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
        assert!(holds(&what, given, truth), "{what}: {rate:?}");
    }
}

/// Whether a reading is withheld as `code`.
fn withheld_as<T>(reading: &Reading<T>, code: &str) -> bool {
    reading
        .reason()
        .is_some_and(|reason| format!("{reason:?}") == code)
}

/// A logger that drops its rate soon after the top, to the landing. The slow first second of the fall then holds more
/// samples than the drogue's whole leg. Counted by samples, a main such as this read 14.0 m/s within 1.2 for a true 7.5, as one
/// canopy (#2196).
#[test]
fn a_logger_that_slows_after_the_top_still_shows_two_canopies() {
    let flight = Flight {
        burn: (1.5, 90.0),
        falls_at_m_s: (120.0, 23.2, 7.5),
        main_m: 60.0,
        opens: AT_ONCE,
    };
    for main_m in [60.0, 150.0, 300.0] {
        let flown = Flight { main_m, ..flight }.flown();
        for (fast_s, slow_s) in [(0.01, 0.2), (0.01, 0.1), (0.02, 0.2), (0.05, 0.2)] {
            for after_s in [0.2, 0.6, 1.1, 2.0, 3.0] {
                let slows_s = flown.apogee_s + after_s;
                let times = flown.times(0.0, |t| if t < slows_s { fast_s } else { slow_s });
                let what = format!(
                    "from {main_m} m, every {fast_s} s to {slow_s} s from {after_s} s after the top"
                );
                shows_both(&what, &flown.log(&times, 0.2, 0.0), &flown);
            }
        }
        // Once a second holds no fit of the main's rate. That is the reason given, not one canopy.
        let slows_s = flown.apogee_s + 1.1;
        let times = flown.times(0.0, |t| if t < slows_s { 0.01 } else { 1.0 });
        let read = readings::read(&flown.log(&times, 0.2, 0.0));
        for leg in [&read.drogue_descent, &read.main_descent] {
            assert!(withheld_as(leg, "SampledTooSlowly"), "{leg:?}");
        }
    }
}

/// A logger that slows for a stretch and speeds up again: from 10 samples a second to 2.5 for the two seconds before the
/// main opens, in steps of 1 m. With the running median kept to rates near in time, it read as one canopy, the main at
/// 9.2 m/s for 7.8. And one that slows to 2, 1 and 0.5 a second for 4 to 15 s anywhere in the descent.
#[test]
fn a_logger_that_slows_for_a_stretch_shows_two_canopies() {
    let flight = Flight {
        burn: (1.0, 82.0),
        falls_at_m_s: (100.0, 29.8, 7.6),
        main_m: 174.0,
        opens: AT_ONCE,
    };
    let flown = flight.flown();
    for before_s in [1.6, 1.8, 2.0, 2.2, 2.4] {
        let slow = flown.opened.1 - before_s..flown.opened.1;
        let times = flown.times(0.0, |t| if slow.contains(&t) { 0.4 } else { 0.1 });
        let what = format!("slow for {before_s} s to the opening");
        shows_both(&what, &flown.log(&times, 0.3, 1.0), &flown);
    }
    let flown = Flight {
        burn: (2.0, 70.0),
        falls_at_m_s: (110.0, 18.0, 6.0),
        main_m: 150.0,
        opens: AT_ONCE,
    }
    .flown();
    let (mut given, mut asked) = (0, 0);
    for slow_s in [0.5, 1.0, 2.0] {
        for lasts_s in [4.0, 8.0, 15.0] {
            for place in 0..24 {
                let from_s = flown.apogee_s + 2.0 * f64::from(place);
                let slow = from_s..from_s + lasts_s;
                let times = flown.times(0.0, |t| if slow.contains(&t) { slow_s } else { 0.05 });
                let read = readings::read(&flown.log(&times, 0.3, 0.0));
                let what = format!("every {slow_s} s from {from_s:.1} s for {lasts_s} s");
                let one = withheld_as(&read.drogue_descent, "OneCanopy");
                assert!(!one, "{what}: {:?}", read.drogue_descent);
                let (drogue, main) = flown.rates_m_s();
                let rate = |leg: &Reading<readings::Descent>| {
                    leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s))
                };
                asked += 2;
                given += i32::from(holds(&what, rate(&read.drogue_descent), drogue));
                given += i32::from(holds(&what, rate(&read.main_descent), main));
            }
        }
    }
    println!("{given} of {asked} rates given");
    assert!(4 * given > 3 * asked, "{given} of {asked}");
}

/// A main that opens slowly: for some seconds it falls near the mark that tells a drogue from it, 1.6 times its rate, or
/// swings about that, and then it settles. The descent isn't fast right up to the opening then found, so it read as one
/// canopy: a public log's main came out at 17.6 m/s within 1.4 for about 4.
#[test]
fn a_main_that_opens_slowly_shows_two_canopies() {
    let (mut floors, mut late) = (0, 0);
    let (mut followed, mut intervals) = (0, 0);
    for (drogue_m_s, main_m_s) in [(25.0, 4.0), (20.0, 6.0), (30.0, 7.0)] {
        // The mark is 1.6 times the main's rate, or 3 m/s more if that is more.
        let mark = f64::max(1.6 * main_m_s, main_m_s + 3.0);
        for (at, share, every_s) in [
            (0.95, 0.0, 1.0),
            (1.05, 0.0, 1.0),
            (0.95, 0.2, 3.0),
            (1.0, 0.15, 5.0),
            (1.05, 0.25, 4.0),
        ] {
            for for_s in [3.0, 5.0, 8.0] {
                let opens = Opens {
                    at_m_s: at * mark,
                    for_s,
                    share,
                    every_s,
                };
                let flown = Flight {
                    burn: (2.0, 90.0),
                    falls_at_m_s: (110.0, drogue_m_s, main_m_s),
                    main_m: 220.0,
                    opens,
                }
                .flown();
                for every_s in [0.05, 0.1] {
                    let times = flown.times(0.0, |_| every_s);
                    let what =
                        format!("{drogue_m_s} to {main_m_s} m/s, {opens:?}, every {every_s} s");
                    let read = readings::read(&flown.log(&times, 0.2, 0.0));
                    let (drogue, _) = flown.rates_m_s();
                    let legs = (&read.drogue_descent, &read.main_descent);
                    let (Some(first), Some(last)) = (legs.0.value(), legs.1.value()) else {
                        panic!("{what}: {legs:?}");
                    };
                    holds(&what, Some((first.rate_m_s, first.bound_m_s)), drogue);
                    // The main's leg is read from the opening found, so it is held to the mean from there.
                    let opening = last.opening.expect("two canopies have an opening");
                    let (from_s, opened_s) = (opening.time_s, flown.opened.1);
                    // Where the opening is followed back to the drogue's rate, its bound holds the truth, and so does its 90%
                    // interval, which reaches back past that place (ADR-493). A main that hangs under the mark isn't followed
                    // back, and its opening can be read later than either says (#779).
                    if opening.height_is_floor {
                        followed += 1;
                        let held = (from_s - opened_s).abs() <= opening.bound_s;
                        assert!(held, "{what}: opened at {opened_s:.2} s, {opening:?}");
                        if let Some(stated) = opening.interval_s {
                            intervals += 1;
                            let held = stated.low <= opened_s && opened_s <= stated.high;
                            assert!(held, "{what}: opened at {opened_s:.2} s, {opening:?}");
                        }
                    }
                    let main = flown.at(from_s) / (flown.landing_s - from_s);
                    holds(&what, Some((last.rate_m_s, last.bound_m_s)), main);
                    // An opening followed back is read low, so its height is a floor, and truly under the main's.
                    let opening = last.opening.expect("a main's opening");
                    assert!(
                        !opening.height_is_floor || opening.height_m < 220.0,
                        "{what}: {opening:?}"
                    );
                    floors += i32::from(opening.height_is_floor);
                    late += i32::from((opening.time_s - flown.opened.1).abs() > opening.bound_s);
                }
            }
        }
    }
    println!("{floors} of 90 openings are floors");
    assert!(floors > 50, "{floors} of 90");
    println!("{late} of 90 opening times are past their bounds");
    assert!(late < 40, "{late} of 90");
    println!("{followed} of 90 followed back, {intervals} with an interval");
    assert!(
        followed >= 45 && intervals >= 45,
        "{followed} followed back, {intervals} intervals"
    );
}

/// A main whose rate swings past its mark and back as it opens. The two seconds before the opening found aren't fast then, and
/// the descent read as one canopy. The drogue is found further back.
#[test]
fn a_main_that_swings_about_its_mark_shows_two_canopies() {
    let mut late = 0;
    for (burn, falls_at_m_s, main_m, at_m_s, for_s, share, every_s) in [
        (
            (1.15, 120.0),
            (117.0, 34.9, 8.0),
            430.0,
            12.8,
            6.8,
            0.18,
            5.2,
        ),
        ((2.19, 113.0), (84.0, 11.7, 3.8), 608.0, 7.3, 5.0, 0.29, 2.6),
        ((1.92, 132.0), (94.0, 22.8, 5.4), 659.0, 9.5, 4.2, 0.23, 2.9),
        (
            (1.71, 110.0),
            (132.0, 22.5, 8.5),
            593.0,
            14.1,
            6.9,
            0.29,
            2.8,
        ),
    ] {
        for later in 0..5 {
            let opens = Opens {
                at_m_s,
                for_s: for_s + 0.3 * f64::from(later),
                share,
                every_s,
            };
            let flown = Flight {
                burn,
                falls_at_m_s,
                main_m,
                opens,
            }
            .flown();
            let read = readings::read(&flown.log(&flown.times(0.0, |_| 0.05), 0.2, 0.0));
            let what = format!("{falls_at_m_s:?}, {opens:?}");
            let rate = read.drogue_descent.value();
            let rate = rate.map(|leg| (leg.rate_m_s, leg.bound_m_s));
            let (drogue, _) = flown.rates_m_s();
            assert!(
                holds(&what, rate, drogue),
                "{what}: {:?}",
                read.drogue_descent
            );
            let opening = read.main_descent.value().and_then(|leg| leg.opening);
            let opening = opening.unwrap_or_else(|| panic!("{what}: no opening"));
            late += i32::from((opening.time_s - flown.opened.1).abs() > opening.bound_s);
        }
    }
    println!("{late} of 20 opening times are past their bounds");
    assert!(late < 15, "{late} of 20");
}

/// A rocket that falls fast at first and then slower, before its main opens, as under a drogue that comes out late. The log looks
/// like a main's that opens slowly, so the drogue's rate holds the truth to the main's opening too, and so does the
/// opening's time. Ended where the slower fall starts, the first flight's rate is 33.3 m/s for a true 27.6.
#[test]
fn a_late_drogues_rate_holds_to_the_mains_opening() {
    for (fast_m_s, slower_m_s, main_m_s) in
        [(40.0, 14.0, 6.0), (28.0, 13.0, 6.0), (35.0, 16.0, 5.0)]
    {
        for (from_m, for_s) in [(230.0, 8.0), (400.0, 15.0), (300.0, 4.0)] {
            let flown = Flight {
                burn: (2.0, 90.0),
                falls_at_m_s: (110.0, fast_m_s, main_m_s),
                main_m: from_m,
                opens: Opens {
                    at_m_s: slower_m_s,
                    for_s,
                    share: 0.0,
                    every_s: 1.0,
                },
            }
            .flown();
            let opens_s = flown.opened.1 + for_s;
            let truth = (flown.apogee_m - flown.at(opens_s)) / (opens_s - flown.apogee_s);
            for every_s in [0.02, 0.05, 0.1] {
                let times = flown.times(0.0, |_| every_s);
                let read = readings::read(&flown.log(&times, 0.2, 0.0));
                let what = format!(
                    "{fast_m_s}, {slower_m_s} from {from_m} m for {for_s} s, {main_m_s} m/s, every {every_s} s"
                );
                let rate = read.drogue_descent.value();
                let rate = rate.map(|leg| (leg.rate_m_s, leg.bound_m_s));
                assert!(
                    holds(&what, rate, truth),
                    "{what}: {:?}",
                    read.drogue_descent
                );
                let opening = read.main_descent.value().and_then(|leg| leg.opening);
                let opening = opening.map(|opening| (opening.time_s, opening.bound_s));
                assert!(holds(&what, opening, opens_s), "{what}: {opening:?}");
            }
        }
    }
}

/// Samples lost in a coast with drag, on a clock that ran on, leave the times. Drag slows a coast sooner than gravity does
/// later, so the mean of the speeds either side is more than the rocket's own in between.
#[test]
fn samples_lost_in_a_coast_with_drag_leave_the_times() {
    for (nose_first, every_s) in [(100.0, 0.05), (70.0, 0.05), (100.0, 0.02), (150.0, 0.2)] {
        let flown = Flight {
            burn: (2.0, 100.0),
            falls_at_m_s: (nose_first, 20.0, 6.0),
            main_m: 100.0,
            opens: AT_ONCE,
        }
        .flown();
        for lost_s in [1.0, 2.0] {
            let from_s = LIFTOFF_S + 4.0;
            let mut times = flown.times(0.0, |_| every_s);
            times.retain(|t| !(from_s < *t && *t < from_s + lost_s));
            let read = readings::read(&flown.log(&times, 0.2, 0.0));
            let what = format!("{lost_s} s lost, every {every_s} s, {nose_first} m/s nose first");
            assert_eq!(
                times_hold(&what, &read, &flown),
                3,
                "{what}: {:?}",
                read.apogee
            );
        }
    }
}

/// Holds the time to the top, the flight time and the mean descent to the truth, on a clock that jumps on by `jump_s` at
/// `at_s` with nothing lost. A time across the jump may be the rocket's or the clock's. Returns how many are given.
fn times_hold(what: &str, read: &Readings, flown: &Flown) -> i32 {
    let top_s = flown.apogee_s - LIFTOFF_S;
    let flight_s = flown.landing_s - LIFTOFF_S;
    let descent_m_s = flown.apogee_m / (flown.landing_s - flown.apogee_s);
    let to_top = read.apogee.value().and_then(|a| {
        Some((
            a.time_after_liftoff_s?,
            a.time_bound_s + read.liftoff.value()?.bound_s,
        ))
    });
    let flight = read.flight_time.value().map(|f| (f.time_s, f.bound_s));
    let mean = read
        .landing
        .value()
        .map(|l| (l.mean_descent_rate_m_s, l.mean_descent_rate_bound_m_s));
    i32::from(holds(&format!("{what}, time to the top"), to_top, top_s))
        + i32::from(holds(&format!("{what}, flight time"), flight, flight_s))
        + i32::from(holds(&format!("{what}, mean descent"), mean, descent_m_s))
}

/// A clock that jumps on near the top of a slow log, nothing lost. Between two samples a second or two apart a rocket's
/// speed changes by much of itself there, and the jump passed for a slow stretch: taken at the slower of the speeds either
/// side, the height between the two bore any time out. A 1.7 s jump then moved the time to the top by 4.3 s.
#[test]
fn a_clock_jump_near_the_top_of_a_slow_log_is_seen_or_held() {
    let (mut given, mut asked) = (0, 0);
    for every_s in [1.0, 2.0] {
        for (burn, main_m) in [
            ((1.5, 90.0), 80.0),
            ((2.0, 60.0), 150.0),
            ((0.8, 120.0), 60.0),
        ] {
            let flown = Flight {
                burn,
                falls_at_m_s: (100.0, 20.0, 6.5),
                main_m,
                opens: AT_ONCE,
            }
            .flown();
            for jump_s in [0.0, 0.5, 1.0, 1.7, 3.0, 6.0, 15.0, 45.0] {
                for place in -12_i32..=12 {
                    let at_s = flown.apogee_s + 0.7 * f64::from(place);
                    let times = flown.times(0.3, |_| every_s);
                    let mut log = flown.log(&times, 0.3, 0.0);
                    for t in log.time_s.iter_mut().filter(|t| **t >= at_s) {
                        *t += jump_s;
                    }
                    let what = format!("every {every_s} s, {jump_s} s on at {at_s:.1} s");
                    let read = readings::read(&log);
                    let here = times_hold(&what, &read, &flown);
                    if jump_s <= 0.0 {
                        assert_eq!(here, 3, "{what}: {read:?}");
                    }
                    (given, asked) = (given + here, asked + 3);
                }
            }
        }
    }
    println!("{given} of {asked} readings given");
    assert!(4 * given > asked, "{given} of {asked}");
}

/// The same well before the top, under one canopy. Beside the jump the filtered heights lie on a line through five samples, 8 s of
/// them, and a climb bends too much for one: its ends stood so far apart that they bore the jump out, and the time to the top read
/// 20.7 s within 7.7 for a true 11.4. The heights as logged don't.
#[test]
fn a_clock_jump_in_a_slow_climb_is_seen_past_the_line_beside_it() {
    for (burn, nose_first, canopy, from_s, step_m, at_s, jump_s) in [
        ((2.06, 64.0), 138.0, 5.1, 0.48, 1.0, 25.81, 7.69),
        ((1.85, 138.0), 87.0, 7.7, 0.19, 0.3048, 25.31, 6.1),
    ] {
        let flown = Flight {
            burn,
            falls_at_m_s: (nose_first, canopy, canopy),
            main_m: 50.0,
            opens: AT_ONCE,
        }
        .flown();
        for later in 0..5 {
            let jump_s = jump_s + 0.2 * f64::from(later);
            let mut log = flown.log(&flown.times(from_s, |_| 2.0), 0.1, step_m);
            for t in log.time_s.iter_mut().filter(|t| **t >= at_s) {
                *t += jump_s;
            }
            let what = format!("{jump_s:.1} s on at {at_s} s");
            times_hold(&what, &readings::read(&log), &flown);
        }
    }
}

/// A file a receiver starts as the rocket nears its top: near it a slow log's first samples look as level as a pad's. The
/// apogee then read 44 m within 17 for a true 3,294 m. On pressures and on a height above sea level nothing places the
/// pad; on the logger's own zero, a `.pf2`'s or an AltOS telemetry CSV's, the top is read from that.
#[test]
fn a_log_that_starts_near_the_top_reads_no_low_apogee() {
    let mut given = [0; 4];
    for (burn, nose_first) in [
        ((1.5, 90.0), 100.0),
        ((3.0, 120.0), 150.0),
        ((0.8, 60.0), 80.0),
    ] {
        let flown = Flight {
            burn,
            falls_at_m_s: (nose_first, 18.0, 6.0),
            main_m: 60.0,
            opens: AT_ONCE,
        }
        .flown();
        for every_s in [0.05, 0.2, 0.5, 1.0, 2.0] {
            for place in 1..=18 {
                let from_s = flown.apogee_s - 0.5 * f64::from(place);
                if from_s < LIFTOFF_S + burn.0 + 0.3 {
                    continue;
                }
                let times = flown.times(from_s, |_| every_s);
                let own = flown.log(&times, 0.3, 0.0);
                let table = |channel: Channel| FlightLog {
                    format: LogFormat::GenericTable,
                    time_s: Vec::new(),
                    altitude_m: Vec::new(),
                    channels: vec![channel],
                    ..own.clone()
                };
                let above_sea = own.altitude_m.iter().map(|h| h + PAD_MSL_M);
                // The standard atmosphere's pressure at each height (US Standard Atmosphere, 1976), in steps of 2 Pa.
                let pressures = above_sea.clone().map(|h| {
                    let pressure = 101_325.0 * (1.0 - 0.006_5 * h / 288.15).powf(5.255_88);
                    (pressure / 2.0).round() * 2.0
                });
                let channel = |name: &str, quantity, values| {
                    table(Channel::new(name, quantity, times.clone(), values))
                };
                let logs = [
                    channel("pressure", Quantity::Pressure, pressures.collect()),
                    channel("altitude", Quantity::AltitudeMsl, above_sea.collect()),
                    own.clone(),
                    FlightLog {
                        format: LogFormat::AltosTelemetryCsv,
                        ..own.clone()
                    },
                ];
                for (kind, log) in logs.iter().enumerate() {
                    let what = format!(
                        "kind {kind}, every {every_s} s, {:.1} s before {:.0} m",
                        flown.apogee_s - from_s,
                        flown.apogee_m
                    );
                    let read = readings::read(log);
                    let apogee = read.apogee.value().filter(|apogee| !apogee.is_floor);
                    let apogee = apogee.map(|apogee| (apogee.height_m, apogee.bound_m));
                    given[kind] += i32::from(holds(&what, apogee, flown.apogee_m));
                }
            }
        }
    }
    println!("apogees given: {given:?}");
    assert_eq!(
        (given[0], given[1]),
        (0, 0),
        "a pad placed with nothing to place it by"
    );
    assert!(given[2] > 100 && given[3] > 100, "{given:?}");
}

/// A sensor that sticks early in the climb and lets go soon before the top, on flights with drag. The one stop is found from each
/// height the track climbs past, and one found from a height inside it has no climb before it to read a speed from. At one sample a second, the last interval into the top alone is near
/// level however the track came there.
#[test]
fn a_sensor_stuck_long_in_a_climb_with_drag_never_reads_a_low_apogee() {
    let mut low = Vec::new();
    for (burn, nose_first, stuck_m, lets_go_s, catches_up_m_s) in [
        ((3.0, 120.0), 250.0, 351.0, 25.93, 150.0),
        ((2.0, 150.0), 200.0, 712.0, 18.87, 80.0),
        ((5.0, 80.0), 300.0, 90.0, 26.73, 200.0),
        ((2.0, 90.0), 110.0, 300.0, 9.0, 60.0),
    ] {
        let flown = Flight {
            burn,
            falls_at_m_s: (nose_first, 25.0, 6.0),
            main_m: 200.0,
            opens: AT_ONCE,
        }
        .flown();
        for every_s in [0.02, 0.05, 0.1, 0.2, 0.4, 1.0] {
            // At one sample a second, a catch-up at up to 80 m/s can pass for a coast, as the page says.
            if every_s > 0.9 && catches_up_m_s < 100.0 {
                continue;
            }
            for later in 0..8 {
                let released_s = LIFTOFF_S + lets_go_s + 0.25 * f64::from(later - 4);
                for rate_m_s in [catches_up_m_s, 1.4 * catches_up_m_s] {
                    // At the height it stuck at until it lets go, then behind the rocket until it meets it, up or down.
                    let (mut stuck, mut met) = (false, false);
                    let times = flown.times(0.0, |_| every_s);
                    let heights = (0_u32..).zip(&times).map(|(k, t)| {
                        let true_m = flown.at(*t);
                        stuck |= true_m >= stuck_m;
                        let read_m = stuck_m + rate_m_s * (t - released_s).max(0.0);
                        met |= stuck && *t > released_s && read_m >= true_m;
                        let height = if stuck && !met { read_m } else { true_m };
                        height + noise(k, 0.2)
                    });
                    let log = log(times.clone(), heights.collect());
                    let read = readings::read(&log);
                    if let Some(apogee) = read.apogee.value().filter(|apogee| !apogee.is_floor)
                        && (apogee.height_m - flown.apogee_m).abs() > apogee.bound_m
                    {
                        low.push(format!(
                            "{burn:?} to {:.0} m, stuck at {stuck_m} m to {released_s:.2} s, then {rate_m_s:.0} m/s, every \
                             {every_s} s: {:.0} within {:.0}",
                            flown.apogee_m, apogee.height_m, apogee.bound_m
                        ));
                    }
                }
            }
        }
    }
    assert!(low.is_empty(), "{} low: {low:#?}", low.len());
}

/// A log reads the same whatever its clock counts from. At 4 samples a second the fit's window ends on a sample, and a time
/// that counts from 1970 is held to a quarter of a microsecond: the drogue read 31.3 m/s on one clock and 32.8 on the other.
#[test]
fn a_clock_that_counts_from_1970_reads_the_same_rates() {
    for (after_s, drogue_m_s) in [(0.25, 33.32), (0.5, 33.32), (0.25, 21.0), (0.5, 21.0)] {
        for before_s in [0.0625, 0.25] {
            let flown = Flight {
                burn: (2.0, 90.0),
                falls_at_m_s: (110.0, drogue_m_s, 6.0),
                main_m: 150.0,
                opens: AT_ONCE,
            }
            .flown();
            let slows_s = flown.apogee_s + 1.0;
            let times = flown.times(0.0, |t| if t < slows_s { before_s } else { after_s });
            let log = flown.log(&times, 0.2, 0.0);
            let mut unix = log.clone();
            for t in &mut unix.time_s {
                *t += 1_700_000_000.0;
            }
            let (one, other) = (readings::read(&log), readings::read(&unix));
            let what = format!("{drogue_m_s} m/s, every {before_s} then {after_s} s");
            for (one, other) in [
                (&one.drogue_descent, &other.drogue_descent),
                (&one.main_descent, &other.main_descent),
            ] {
                let (one, other) = (one.value(), other.value());
                assert_eq!(one.is_some(), other.is_some(), "{what}");
                if let (Some(one), Some(other)) = (one, other) {
                    assert!(
                        (one.rate_m_s - other.rate_m_s).abs() < 1e-3
                            && (one.bound_m_s - other.bound_m_s).abs() < 1e-3,
                        "{what}: {one:?}, {other:?}"
                    );
                }
            }
        }
    }
}

/// One canopy that swings, and lands slower than it fell, as in rising air. The last seconds set the mark, so the fall above
/// stands past it at times and may be taken for a drogue's. It isn't, as it is no more than 1.4 times as fast as the leg below.
#[test]
fn one_canopy_that_lands_slower_than_it_fell_shows_one() {
    // The rate, its rise to the top and its share in the last seconds; the swing's share, period and phase; the seconds and the top.
    for (falls_m_s, more, lands, (share, every_s, phase), last_s, top_m) in [
        (5.35, 0.342, 0.624, (0.065, 3.76, 3.58), 6.95, 168.0),
        (5.47, 0.229, 0.656, (0.056, 3.71, 1.76), 3.20, 521.0),
        (6.41, 0.347, 0.660, (0.139, 3.15, 4.27), 4.36, 183.0),
        (7.92, 0.377, 0.673, (0.198, 3.97, 4.53), 6.74, 577.0),
        (4.75, 0.274, 0.531, (0.244, 2.31, 2.54), 4.01, 389.0),
    ] {
        const EVERY_S: f64 = 0.1;
        // Built back from the landing.
        let (mut fall, mut t) = (vec![0.0_f64], 0.0);
        let mut height = 0.0;
        while height < top_m {
            let rate: f64 = if t < last_s {
                falls_m_s * lands
            } else {
                falls_m_s * (1.0 + more * height / top_m)
            };
            let swing = share * (std::f64::consts::TAU * t / every_s + phase).sin();
            height += rate * (1.0 + swing) * EVERY_S;
            fall.push(height);
            t += EVERY_S;
        }
        fall.reverse();
        let climb_s = (2.0 * height / G).sqrt();
        let climb = std::iter::successors(Some(0.0), |t| Some(t + EVERY_S))
            .take_while(|t| *t < climb_s)
            .map(|t| height - 0.5 * G * (climb_s - t).powi(2));
        let track = std::iter::repeat_n(0.0, 50)
            .chain(climb)
            .chain(fall.iter().copied())
            .chain(std::iter::repeat_n(0.0, 200));
        let (times, heights) = (0_u32..)
            .zip(track)
            .map(|(k, h)| (f64::from(k) * EVERY_S, h + noise(k, 0.1)))
            .unzip();
        let read = readings::read(&log(times, heights));
        let what = format!("{falls_m_s} m/s from {top_m} m");
        assert!(
            withheld_as(&read.drogue_descent, "OneCanopy"),
            "{what}: {:?}",
            read.drogue_descent
        );
    }
}
