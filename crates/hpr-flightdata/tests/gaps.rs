//! Gaps in a log's heights: samples a radio or a card lost, blank cells, and a clock that jumps
//! on. Each reading beside a gap holds the truth in its bound, or is withheld for the gap; a
//! reading the gap can't move is left as it was. Every log here is invented.

use hpr_flightdata::log::{FlightLog, LogFormat, Stated};
use hpr_flightdata::readings::{self, Reading, Readings};
use hpr_flightdata::smoother;

const G: f64 = 9.806_65;
/// Liftoff, burnout, the top speed, apogee and landing of [`flight`].
const LIFTOFF_S: f64 = 10.0;
const BURNOUT_S: f64 = 12.0;
const TOP_SPEED_M_S: f64 = 160.0;
const DROGUE_M_S: f64 = 20.0;
const MAIN_M_S: f64 = 6.0;
const MAIN_M: f64 = 150.0;

fn apogee_s() -> f64 {
    BURNOUT_S + TOP_SPEED_M_S / G
}

fn apogee_m() -> f64 {
    160.0 + TOP_SPEED_M_S * TOP_SPEED_M_S / (2.0 * G)
}

/// How far a body falls from rest in `fall` s, no faster than `rate_m_s`: a canopy slows a fall
/// from the apogee, which starts no quicker than gravity's.
fn fallen(fall: f64, rate_m_s: f64) -> f64 {
    let free_s = rate_m_s / G;
    if fall < free_s {
        0.5 * G * fall * fall
    } else {
        rate_m_s * (fall - 0.5 * free_s)
    }
}

/// When the main opens in [`flight`], after apogee.
fn main_after_s() -> f64 {
    (apogee_m() - MAIN_M) / DROGUE_M_S + 0.5 * DROGUE_M_S / G
}

fn landing_s() -> f64 {
    apogee_s() + main_after_s() + MAIN_M / MAIN_M_S
}

/// On the pad to 10 s, 80 m/s² to 12 s, a coast without drag to apogee at 28.3 s, 20 m/s under a
/// drogue and 6 m/s under a main from 150 m.
fn flight(t: f64) -> f64 {
    let climb = t - LIFTOFF_S;
    let coast = t - BURNOUT_S;
    let fall = t - apogee_s();
    if climb < 0.0 {
        0.0
    } else if coast < 0.0 {
        40.0 * climb * climb
    } else if fall < 0.0 {
        160.0 + TOP_SPEED_M_S * coast - 0.5 * G * coast * coast
    } else if fall < main_after_s() {
        apogee_m() - fallen(fall, DROGUE_M_S)
    } else {
        (MAIN_M - MAIN_M_S * (fall - main_after_s())).max(0.0)
    }
}

/// The low flight of the readings' own tests, four seconds on: off the pad at 5 s, its top 98.1 m
/// up at 10 s, then a fall from rest that a canopy holds to `descent` m/s.
fn low_flight(descent: f64) -> impl Fn(f64) -> f64 {
    move |t| {
        let t = t - 5.0;
        if t < 0.0 {
            0.0
        } else if t < 1.0 {
            2.0 * G * t * t
        } else if t < 5.0 {
            let c = t - 1.0;
            2.0 * G + 4.0 * G * c - 0.5 * G * c * c
        } else {
            (10.0 * G - fallen(t - 5.0, descent)).max(0.0)
        }
    }
}

fn log(rows: impl Iterator<Item = (f64, f64)>) -> FlightLog {
    let (time_s, altitude_m) = rows.unzip();
    FlightLog {
        format: LogFormat::PerfectFlitePf2,
        logger: "PerfectFlite Pnut".to_owned(),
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

/// `flight` at 20 samples a second to `end_s`.
fn rows(end_s: f64, flight: impl Fn(f64) -> f64) -> impl Iterator<Item = (f64, f64)> {
    (0..)
        .map(|k| f64::from(k) * 0.05)
        .take_while(move |t| *t < end_s)
        .map(move |t| (t, flight(t)))
}

/// The log with its samples from `from_s` to `to_s` lost: their rows gone, or their cells blank.
fn lost(flight: impl Fn(f64) -> f64, (from_s, to_s): (f64, f64), blank: bool) -> FlightLog {
    let inside = |t: f64| t > from_s && t < to_s;
    log(
        rows(130.0, flight).filter_map(|(t, h)| match (inside(t), blank) {
            (false, _) => Some((t, h)),
            (true, true) => Some((t, f64::NAN)),
            (true, false) => None,
        }),
    )
}

/// The log with its clock on by `jump_s` from `at_s`, nothing lost.
fn jumped(at_s: f64, jump_s: f64) -> FlightLog {
    log(rows(130.0, flight).map(|(t, h)| (if t < at_s { t } else { t + jump_s }, h)))
}

/// A flight whose drogue and main are as given: straight up to `top_m` at 20 s, off the pad at
/// 10 s, then down at `drogue_m_s` to the main's opening `main_m` up.
#[derive(Clone, Copy)]
struct Descent {
    top_m: f64,
    drogue_m_s: f64,
    main_m_s: f64,
    main_m: f64,
}

impl Descent {
    /// When the main opens.
    fn opens_s(&self) -> f64 {
        20.0 + (self.top_m - self.main_m) / self.drogue_m_s + 0.5 * self.drogue_m_s / G
    }

    fn lands_s(&self) -> f64 {
        self.opens_s() + self.main_m / self.main_m_s
    }

    /// Each leg's rate, its height over its time.
    fn rates_m_s(&self) -> (f64, f64) {
        let drogue = (self.top_m - self.main_m) / (self.opens_s() - 20.0);
        (drogue, self.main_m_s)
    }

    fn at(&self, t: f64) -> f64 {
        // A coast of up to 5 s, on a climb at the speed it starts at.
        let coast_s = 5.0;
        let start_m = self.top_m - 0.5 * G * coast_s * coast_s;
        if t < 10.0 {
            0.0
        } else if t < 20.0 - coast_s {
            start_m * (t - 10.0) / (10.0 - coast_s)
        } else if t < 20.0 {
            self.top_m - 0.5 * G * (20.0 - t).powi(2)
        } else if t < self.opens_s() {
            self.top_m - fallen(t - 20.0, self.drogue_m_s)
        } else {
            (self.main_m - self.main_m_s * (t - self.opens_s())).max(0.0)
        }
    }
}

/// The log with its samples from `from_s` to `to_s` lost, at one every `every_s`.
fn lost_at(
    every_s: f64,
    flight: impl Fn(f64) -> f64,
    (from_s, to_s): (f64, f64),
    blank: bool,
) -> FlightLog {
    let inside = move |t: f64| t > from_s && t < to_s;
    log((0..)
        .map(|k| f64::from(k) * every_s)
        .take_while(|t| *t < 130.0)
        .filter(|t| blank || !inside(*t))
        .map(|t| (t, if inside(t) { f64::NAN } else { flight(t) })))
}

/// Whether a reading is withheld for a gap: by its code, so the test reads the same on a build
/// that has no such reason.
fn for_a_gap<T>(reading: &Reading<T>) -> bool {
    withheld_as(reading, "TrackGap")
}

fn withheld_as<T>(reading: &Reading<T>, code: &str) -> bool {
    reading
        .reason()
        .is_some_and(|reason| format!("{reason:?}") == code)
}

/// Holds a reading to the truth: within its bound, or withheld for a gap. Returns whether it was
/// given.
fn holds(what: &str, read: Option<(f64, f64)>, gap: bool, truth: f64) -> bool {
    match read {
        Some((value, bound)) => {
            assert!(
                (value - truth).abs() <= bound,
                "{what}: {value:.2} within {bound:.2}, true {truth:.2}"
            );
            true
        }
        None => {
            assert!(gap, "{what}: withheld, but not for the gap");
            false
        }
    }
}

fn apogee_holds(what: &str, read: &Readings, truth_m: f64, truth_s: f64) -> bool {
    let apogee = read.apogee.value();
    let gap = for_a_gap(&read.apogee);
    let given = holds(what, apogee.map(|a| (a.height_m, a.bound_m)), gap, truth_m);
    holds(
        what,
        apogee.map(|a| (a.time_s, a.time_bound_s)),
        gap,
        truth_s,
    );
    if let Some(apogee) = apogee {
        for (interval, truth) in [
            (apogee.height_interval_m, truth_m),
            (apogee.time_interval_s, truth_s),
        ] {
            assert!(
                interval.is_some_and(|i| i.low <= truth && truth <= i.high),
                "{what}: {interval:?}, true {truth:.2}"
            );
        }
    }
    given
}

/// Samples lost across the top, from either side of it or both, for as long as a coast through what
/// is left could have topped out past the bound: the highest height left isn't the apogee, and no
/// bound on it says so. The rest of the climb still reads.
#[test]
fn samples_lost_over_the_top_never_read_a_low_apogee() {
    let whole = readings::read(&log(rows(130.0, flight)));
    for hole in [(23.0, 43.0), (20.0, 50.0), (18.0, 45.0), (28.0, 58.0)] {
        for blank in [false, true] {
            let what = format!("{hole:?}, blank {blank}");
            let log = lost(flight, hole, blank);
            let read = readings::read(&log);
            assert!(
                !apogee_holds(&what, &read, apogee_m(), apogee_s()),
                "{what}: {:?}",
                read.apogee
            );
            let Reading::Withheld(withheld) = &read.apogee else {
                unreachable!("just held withheld")
            };
            assert!(
                withheld.detail.contains("holds no height for"),
                "{withheld:?}"
            );
            assert!(for_a_gap(&read.landing), "{what}: {:?}", read.landing);
            assert!(for_a_gap(&read.drogue_descent), "{what}");
            assert!(for_a_gap(&read.flight_time), "{what}");
            let smoothed = smoother::smooth(&log);
            assert!(smoothed.is_err(), "{what}: the smoother gave an apogee");
            // The gap is nowhere near liftoff or the speed's peak.
            assert_eq!(read.liftoff, whole.liftoff, "{what}");
            assert_eq!(read.max_speed, whole.max_speed, "{what}");
        }
    }
}

/// A shorter gap across the top leaves the apogee, its bound and interval stretched to hold the
/// highest a coast through the gap's ends could have reached; the smoothed one holds in it too.
#[test]
fn a_shorter_gap_across_the_top_goes_in_the_bound() {
    let whole = readings::read(&log(rows(130.0, flight)));
    let was = whole.apogee.value().unwrap().bound_m;
    for hole in [(28.0, 31.0), (25.8, 28.4), (26.0, 30.0), (25.0, 32.0)] {
        for blank in [false, true] {
            let what = format!("{hole:?}, blank {blank}");
            let log = lost(flight, hole, blank);
            let read = readings::read(&log);
            assert!(
                apogee_holds(&what, &read, apogee_m(), apogee_s()),
                "{what}: {:?}",
                read.apogee
            );
            let bound_m = read.apogee.value().unwrap().bound_m;
            assert!(
                bound_m >= was - 5.0 && bound_m < 2.0 * was,
                "{what}: {bound_m}"
            );
            let smoothed = smoother::smooth(&log).unwrap();
            let top_m = smoothed.at(smoothed.apogee_time_s).unwrap().height_m;
            assert!((top_m - apogee_m()).abs() <= bound_m, "{what}: {top_m}");
            assert_eq!(read.max_speed, whole.max_speed, "{what}");
        }
    }
}

/// A logger whose clock stands still while it stalls: the track climbs into the gap faster than a
/// coast to the height after it, so the speed says how high the rocket could have gone.
#[test]
fn a_clock_that_stood_still_across_the_top_holds_the_truth_or_withholds() {
    // The flight's seconds from `from_s` to `to_s` lost, on three seconds of the log's clock.
    let stalled = |from_s: f64, to_s: f64| {
        let kept = rows(130.0, flight).filter(move |(t, _)| *t < from_s || *t > to_s);
        let clock = move |t: f64| {
            if t < from_s {
                t
            } else {
                t - (to_s - from_s - 3.0)
            }
        };
        readings::read(&log(kept.map(move |(t, h)| (clock(t), h))))
    };
    let read = stalled(23.0, 33.0);
    let apogee = read.apogee.value().unwrap();
    assert!((apogee.height_m - apogee_m()).abs() <= apogee.bound_m);
    let interval = apogee.height_interval_m.unwrap();
    assert!(
        interval.low <= apogee_m() && apogee_m() <= interval.high,
        "{apogee:?}"
    );
    let read = stalled(20.0, 45.0);
    assert!(for_a_gap(&read.apogee), "{:?}", read.apogee);
}

/// Every gap of 0.5 to 4.25 s near a low flight's top, its rows gone or blank: 152 of these 1,248
/// apogees once lay outside their bounds, by up to 14.6 m.
#[test]
fn a_gap_near_a_low_top_holds_the_truth_or_withholds() {
    let (mut given, mut withheld) = (0, 0);
    for blank in [false, true] {
        for descent in [5.0, 10.0, 25.0] {
            for length in 0..16 {
                for place in 0..13 {
                    let length_s = 0.5 + 0.25 * f64::from(length);
                    let middle_s = 10.0 - 0.9 + 0.15 * f64::from(place);
                    let hole = (middle_s - 0.5 * length_s, middle_s + 0.5 * length_s);
                    let read = readings::read(&lost(low_flight(descent), hole, blank));
                    let what = format!("{hole:?}, {descent} m/s, blank {blank}");
                    if apogee_holds(&what, &read, 10.0 * G, 10.0) {
                        given += 1;
                    } else {
                        withheld += 1;
                    }
                }
            }
        }
    }
    println!("{given} given, {withheld} withheld");
    // A gap the bounds were checked at, or shorter, still gives an apogee.
    assert!(given >= 1_000, "{given} given, {withheld} withheld");
}

/// Samples lost in the boost: the fits left beside the gap read 82 to 139 m/s of 160, and burnout
/// up to 4 s late. The apogee, seen whole, is as it was.
#[test]
fn samples_lost_in_the_boost_never_read_a_low_top_speed() {
    let whole = readings::read(&log(rows(130.0, flight)));
    let apogee = whole.apogee.value().unwrap().height_m;
    for hole in [(10.5, 14.0), (11.0, 16.0), (11.2, 20.0), (11.5, 13.0)] {
        for blank in [false, true] {
            let what = format!("{hole:?}, blank {blank}");
            let read = readings::read(&lost(flight, hole, blank));
            let top = read.max_speed.value();
            assert!(
                !holds(
                    &what,
                    top.map(|top| (top.speed_m_s, top.bound_m_s)),
                    for_a_gap(&read.max_speed),
                    TOP_SPEED_M_S
                ),
                "{what}: {top:?}"
            );
            assert!(for_a_gap(&read.burnout), "{what}: {:?}", read.burnout);
            let read = read.apogee.value().unwrap().height_m;
            assert!((read - apogee).abs() < 0.01, "{what}: {read} m");
        }
    }
    // Two seconds blank from liftoff on once read 25.5 m/s within 12.0 of a true 39.2.
    let read = readings::read(&lost(low_flight(10.0), (4.99, 6.99), true));
    let top = read
        .max_speed
        .value()
        .map(|top| (top.speed_m_s, top.bound_m_s));
    holds("from liftoff", top, for_a_gap(&read.max_speed), 4.0 * G);
}

/// Liftoff or landing inside a gap: anywhere in it, so withheld past the longest interval the
/// bounds were checked at and held by the bound short of it.
#[test]
fn a_time_read_beside_a_gap_holds_the_truth_or_is_withheld() {
    let landed_s = 10.0 + G + 5.0 / G;
    for blank in [false, true] {
        for hole in [(3.0, 5.5), (4.2, 5.4), (4.9, 6.5), (4.99, 9.0)] {
            let what = format!("liftoff, {hole:?}, blank {blank}");
            let read = readings::read(&lost(low_flight(10.0), hole, blank));
            let liftoff = read.liftoff.value();
            let gap = for_a_gap(&read.liftoff);
            holds(&what, liftoff.map(|l| (l.time_s, l.bound_s)), gap, 5.0);
        }
        for hole in [(18.8, 25.0), (18.8, 20.5), (17.0, 19.9), (14.0, 24.0)] {
            let what = format!("landing, {hole:?}, blank {blank}");
            let read = readings::read(&lost(low_flight(10.0), hole, blank));
            let landing = read.landing.value();
            let gap = for_a_gap(&read.landing);
            holds(&what, landing.map(|l| (l.time_s, l.bound_s)), gap, landed_s);
        }
    }
}

/// Samples lost where no reading is taken, on a clock that ran on, move no reading but the bounds
/// of what spans them: the flight time, the mean rate and the drogue's.
#[test]
fn a_gap_that_moves_nothing_leaves_the_readings() {
    let whole = readings::read(&log(rows(130.0, flight)));
    for hole in [(14.0, 19.0), (22.0, 25.0), (32.0, 37.0), (50.0, 65.0)] {
        for blank in [false, true] {
            let what = format!("{hole:?}, blank {blank}");
            let log = lost(flight, hole, blank);
            let read = readings::read(&log);
            assert_eq!(read.liftoff, whole.liftoff, "{what}");
            let apogee = read.apogee.value().unwrap();
            assert_eq!(apogee, whole.apogee.value().unwrap(), "{what}");
            let top = read.max_speed.value().unwrap();
            assert_eq!(top, whole.max_speed.value().unwrap(), "{what}");
            let landing = read.landing.value().unwrap();
            let was = whole.landing.value().unwrap();
            assert_eq!((landing.time_s, landing.bound_s), (was.time_s, was.bound_s));
            let time = read.flight_time.value().unwrap();
            let true_s = landing_s() - LIFTOFF_S;
            assert!((time.time_s - true_s).abs() <= time.bound_s, "{what}");
            let drogue = read.drogue_descent.value().unwrap();
            assert!((drogue.rate_m_s - DROGUE_M_S).abs() <= drogue.bound_m_s);
            assert!(drogue.bound_m_s < 2.0, "{what}: {drogue:?}");
            assert_eq!(read.main_descent, whole.main_descent, "{what}");
            assert!(smoother::smooth(&log).is_ok(), "{what}");
        }
    }
}

/// A logger that samples its pad every 5 s and the flight fast has no gap at liftoff: the interval
/// is its rate, and the bound holds it.
#[test]
fn a_slowly_sampled_pad_is_not_a_gap() {
    let pad = (0..=12).map(|k| (f64::from(k) * 5.0, 0.0));
    let climb = rows(130.0, flight)
        .filter(|(t, _)| *t > LIFTOFF_S + 0.3)
        .map(|(t, h)| (t + 51.0, h));
    let read = readings::read(&log(pad.chain(climb)));
    let liftoff = read.liftoff.value().unwrap();
    assert!(
        (liftoff.time_s - 61.0).abs() <= liftoff.bound_s,
        "{liftoff:?}"
    );
    assert!(read.flight_time.value().is_some());
}

/// A clock that jumps on in the drogue's descent, no height lost: height over the log's time read
/// 18.5 down to 1.9 m/s of a true 20, and the flight time long by the jump. The main's
/// leg, whose clock is whole, still reads.
#[test]
fn a_clock_that_jumps_in_the_descent_never_reads_it_slow() {
    let flight_s = landing_s() - LIFTOFF_S;
    for jump_s in [2.2, 5.0, 30.0, 100.0, 655.36, 1e5, 1e9] {
        for at_s in [33.0, 60.0, 80.0] {
            let what = format!("{jump_s} s at {at_s} s");
            let read = readings::read(&jumped(at_s, jump_s));
            let gap = for_a_gap(&read.drogue_descent);
            let drogue = read.drogue_descent.value();
            holds(
                &what,
                drogue.map(|leg| (leg.rate_m_s, leg.bound_m_s)),
                gap,
                DROGUE_M_S,
            );
            let time = read
                .flight_time
                .value()
                .map(|time| (time.time_s, time.bound_s));
            holds(&what, time, for_a_gap(&read.flight_time), flight_s);
            let mean = read.landing.value().map(|landing| {
                (
                    landing.mean_descent_rate_m_s,
                    landing.mean_descent_rate_bound_m_s,
                )
            });
            let true_mean = apogee_m() / (landing_s() - apogee_s());
            holds(&what, mean, for_a_gap(&read.landing), true_mean);
            let main = read.main_descent.value().expect(&what);
            assert!((main.rate_m_s - MAIN_M_S).abs() <= main.bound_m_s, "{what}");
            assert!(read.apogee.value().is_some(), "{what}");
            if jump_s >= 5.0 {
                assert!(
                    for_a_gap(&read.flight_time),
                    "{what}: {:?}",
                    read.flight_time
                );
            }
        }
    }
}

/// A clock that jumps on in the coast: the apogee's height stands, its time after liftoff and the
/// flight time don't.
#[test]
fn a_clock_that_jumps_in_the_coast_gives_no_time_across_it() {
    let read = readings::read(&jumped(15.0, 30.0));
    let apogee = read.apogee.value().unwrap();
    assert!((apogee.height_m - apogee_m()).abs() < 1.0);
    assert_eq!(apogee.time_after_liftoff_s, None);
    assert!(for_a_gap(&read.flight_time), "{:?}", read.flight_time);
    let drogue = read.drogue_descent.value().unwrap();
    assert!((drogue.rate_m_s - DROGUE_M_S).abs() <= drogue.bound_m_s);
}

/// The main's opening inside a gap: no leg's rate mixes the two canopies past its bound, and the
/// descent isn't said to show one (it once read the main at 16.2 m/s of 6).
#[test]
fn an_opening_lost_in_a_gap_mixes_no_canopies() {
    for hole in [(40.0, 100.0), (80.0, 100.0), (85.0, 96.0), (91.0, 97.0)] {
        for blank in [false, true] {
            let what = format!("{hole:?}, blank {blank}");
            let read = readings::read(&lost(flight, hole, blank));
            for (reading, truth) in [
                (&read.drogue_descent, DROGUE_M_S),
                (&read.main_descent, MAIN_M_S),
            ] {
                let leg = reading.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
                holds(&what, leg, for_a_gap(reading), truth);
            }
        }
    }
}

/// The fall no rocket makes is still refused, its blank rows no excuse: 98 m in 2.25 s, where a
/// fall from rest in vacuum takes 4.5 s.
#[test]
fn blank_rows_dont_excuse_a_fall_faster_than_gravity() {
    let mut log = lost(low_flight(10.0), (10.05, 12.25), true);
    for (t, h) in log.time_s.iter().zip(&mut log.altitude_m) {
        if *t >= 12.25 {
            *h = 0.0;
        }
    }
    let read = readings::read(&log);
    assert!(read.landing.value().is_none(), "{:?}", read.landing);
}

/// Samples lost from the boost to the top, or past it: the only fits left are the first of the
/// boost, at 24 to 50 m/s of 160. The climb ends at rest, so nothing says it was no faster.
#[test]
fn samples_lost_from_the_boost_past_the_top_never_read_a_low_top_speed() {
    for every_s in [0.02, 0.05, 0.1] {
        for from in 0..8 {
            for to in 0..10 {
                for blank in [false, true] {
                    let hole = (10.5 + 0.1 * f64::from(from), 26.0 + 0.7 * f64::from(to));
                    let what = format!("{hole:?}, every {every_s} s, blank {blank}");
                    let read = readings::read(&lost_at(every_s, flight, hole, blank));
                    let top = read
                        .max_speed
                        .value()
                        .map(|top| (top.speed_m_s, top.bound_m_s));
                    let gap = read.max_speed.value().is_none();
                    holds(&what, top, gap, TOP_SPEED_M_S);
                }
            }
        }
    }
}

/// One bad sample, a sensor's first after a restart or its last before it, stands 100 m above the
/// top beside a gap. No median has two sides there, and it was read as the apogee.
#[test]
fn a_bad_sample_beside_a_gap_isnt_the_apogee() {
    for (hole, bad_s) in [((32.0, 40.02), 40.05), ((32.02, 40.0), 32.0)] {
        for blank in [false, true] {
            let what = format!("{hole:?}, blank {blank}");
            let mut log = lost(flight, hole, blank);
            let bad = log.time_s.iter().position(|t| (t - bad_s).abs() < 0.01);
            log.altitude_m[bad.expect("a sample there")] = apogee_m() + 100.0;
            let read = readings::read(&log);
            assert!(
                apogee_holds(&what, &read, apogee_m(), apogee_s()),
                "{what}: {:?}",
                read.apogee
            );
        }
    }
}

/// Heights that go blank for good on the climb end the log there: its apogee is a floor, as where
/// the rows end.
#[test]
fn heights_that_stop_on_the_climb_make_the_apogee_a_floor() {
    for blank in [false, true] {
        for end_s in [13.0, 18.0, 24.0] {
            let read = readings::read(&lost(flight, (end_s, 200.0), blank));
            let what = format!("blank {blank} from {end_s} s");
            let apogee = read.apogee.value().expect(&what);
            assert!(apogee.is_floor, "{what}: {apogee:?}");
            assert!(apogee.height_interval_m.is_none(), "{what}");
            let top = read.max_speed.value();
            assert!(top.is_none_or(|top| top.is_floor), "{what}: {top:?}");
            assert!(withheld_as(&read.landing, "EndsBeforeLanding"), "{what}");
        }
    }
}

/// A clock that jumps on within a sample of liftoff or touchdown, the track still within the pad's
/// allowance on the near side of the jump: the truth is on the other, up to 100 s off.
#[test]
fn a_clock_that_jumps_at_liftoff_or_touchdown_gives_neither_time() {
    for jump_s in [2.5, 29.0, 100.0] {
        for late in 0..10 {
            let late_s = 0.05 * f64::from(late);
            let read = readings::read(&jumped(LIFTOFF_S + late_s, jump_s));
            let what = format!("{jump_s} s, {late_s:.2} s after liftoff");
            let truth = if late == 0 { jump_s } else { 0.0 } + LIFTOFF_S;
            let liftoff = read.liftoff.value().map(|l| (l.time_s, l.bound_s));
            holds(&what, liftoff, for_a_gap(&read.liftoff), truth);

            let read = readings::read(&jumped(landing_s() - late_s, jump_s));
            let what = format!("{jump_s} s, {late_s:.2} s before touchdown");
            let landing = read.landing.value().map(|l| (l.time_s, l.bound_s));
            holds(
                &what,
                landing,
                for_a_gap(&read.landing),
                landing_s() + jump_s,
            );
        }
    }
}

/// A rocket that comes down on ground above the pad's allowance, 2.7 m up, and whose barometer
/// then drifts down through it: the track is back at the pad when the day's air says so, 27 to
/// 100 s after touchdown. Read as landing, that made the flight long and the descent slow, by up
/// to a third of its rate. The same with the touchdown itself lost, on ground 1.5 or 2 m up.
#[test]
fn a_landing_on_ground_above_the_pad_isnt_read_late() {
    let on = |ground_m: f64, drift_m_s: f64| {
        let falling = move |t: f64| t < apogee_s() || flight(t) > ground_m;
        let down_s = landing_s() - ground_m / MAIN_M_S;
        move |t: f64| {
            if falling(t) {
                flight(t)
            } else {
                ground_m - drift_m_s * (t - down_s)
            }
        }
    };
    for drift_m_s in [0.004, 0.01, 0.015] {
        let read = readings::read(&log(rows(230.0, on(2.7, drift_m_s))));
        let what = format!("drift {drift_m_s} m/s");
        assert!(
            withheld_as(&read.landing, "DownAboveThePad"),
            "{what}: {:?}",
            read.landing
        );
        assert!(read.flight_time.value().is_none(), "{what}");
        assert!(read.main_descent.value().is_none(), "{what}");
        assert!(read.apogee.value().is_some(), "{what}");
    }
    for ground_m in [0.0, 1.5, 2.2] {
        let down_s = landing_s() - ground_m / MAIN_M_S;
        let mean = (apogee_m() - ground_m) / (down_s - apogee_s());
        for hole in [None, Some((down_s - 0.5, down_s + 5.5))] {
            let what = format!("ground {ground_m} m, lost {hole:?}");
            let track = on(ground_m, 0.0);
            let read = readings::read(&match hole {
                None => log(rows(130.0, track)),
                Some(hole) => lost(track, hole, false),
            });
            let landing = read.landing.value();
            let withheld = landing.is_none();
            assert_eq!(withheld, hole.is_some(), "{what}: {:?}", read.landing);
            let time = landing.map(|l| (l.time_s, l.bound_s));
            holds(&what, time, withheld, down_s);
            let rate = landing.map(|l| (l.mean_descent_rate_m_s, l.mean_descent_rate_bound_m_s));
            holds(&what, rate, withheld, mean);
        }
    }
}

/// Up to 2 s of cells lost about touchdown, blank or gone, end no canopy's leg late: with rows
/// that hold no height counted as time on the ground, a drogue read 12.0 m/s of 21.9. Nor do gaps
/// that hold the main's opening, or end as it opens, read a leg slow or mix the two.
#[test]
fn gaps_about_the_canopies_ends_read_neither_slow() {
    let flights = [
        Descent {
            top_m: 290.0,
            drogue_m_s: 30.0,
            main_m_s: 7.0,
            main_m: 120.0,
        },
        Descent {
            top_m: 205.0,
            drogue_m_s: 15.0,
            main_m_s: 6.0,
            main_m: 90.0,
        },
        Descent {
            top_m: 700.0,
            drogue_m_s: 25.0,
            main_m_s: 6.0,
            main_m: 200.0,
        },
    ];
    let mut given = 0;
    for descent in flights {
        let mut holes = Vec::new();
        for place in 0..20 {
            for length_s in [0.7, 1.2, 1.9] {
                let from_s = descent.lands_s() - 1.5 + 0.13 * f64::from(place);
                holes.push((from_s, from_s + length_s));
            }
            for length_s in [2.5, 3.0, 5.0, 8.0] {
                let to_s = descent.opens_s() - 1.0 + 0.25 * f64::from(place);
                holes.push((to_s - length_s, to_s));
            }
        }
        for hole in holes {
            for (blank, every_s) in [(false, 0.05), (true, 0.05), (false, 0.1), (true, 0.1)] {
                let what = format!("{hole:?}, every {every_s} s, blank {blank}");
                let read = readings::read(&lost_at(every_s, |t| descent.at(t), hole, blank));
                let (drogue, main) = descent.rates_m_s();
                for (name, reading, truth) in [
                    ("drogue", &read.drogue_descent, drogue),
                    ("main", &read.main_descent, main),
                ] {
                    let leg = reading.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
                    let what = format!("{name}, {what}");
                    let withheld = for_a_gap(reading) || withheld_as(reading, "ShortLeg");
                    given += usize::from(holds(&what, leg, withheld, truth));
                }
            }
        }
    }
    println!("{given} of 3,360 legs given");
    assert!(given > 1_500, "{given}");
}

/// A flight worked out in steps of 5 ms: burns, each from one time after liftoff to another at a
/// constant acceleration, drag as the square of the speed, a drogue at the top and a main below `main_m`.
struct Rocket {
    burns: &'static [(f64, f64, f64)],
    /// The speed it would fall at with nothing out: the drag's size.
    terminal_m_s: f64,
    drogue_m_s: f64,
    main_m_s: f64,
    main_m: f64,
    /// The ground where it comes down, above the pad.
    ground_m: f64,
}

/// What a [`Rocket`] flew, off the pad at [`LIFTOFF_S`].
struct Flown {
    heights_m: Vec<f64>,
    ground_m: f64,
    top_speed_m_s: f64,
    apogee_m: f64,
    apogee_s: f64,
    /// The drogue's leg, its height over its time.
    drogue_m_s: Option<f64>,
    opened_s: Option<f64>,
    landing_s: f64,
}

const STEP_S: f64 = 0.005;
const FOOT_M: f64 = 0.304_8;

impl Rocket {
    fn flown(&self) -> Flown {
        let (mut height, mut speed, mut t) = (0.0_f64, 0.0_f64, 0.0_f64);
        let mut heights_m = vec![0.0];
        let mut top_speed_m_s = 0.0_f64;
        let burnt_s = self.burns.last().map_or(0.0, |burn| burn.1);
        let (mut apogee, mut opened) = (None, None);
        while apogee.is_none() || height > self.ground_m {
            let thrust: f64 = self
                .burns
                .iter()
                .filter(|(from, to, _)| (*from..*to).contains(&t))
                .map(|burn| burn.2)
                .sum();
            let falls_at = match (apogee, opened) {
                (_, Some(_)) => self.main_m_s,
                (Some(_), None) => self.drogue_m_s,
                (None, None) => self.terminal_m_s,
            };
            let drag = G * speed * speed.abs() / (falls_at * falls_at);
            // A canopy half opened takes no more than the speed it slows.
            let drag = drag.clamp(-speed.abs() / STEP_S, speed.abs() / STEP_S);
            speed += (thrust - G - drag) * STEP_S;
            height += speed * STEP_S;
            t += STEP_S;
            top_speed_m_s = top_speed_m_s.max(speed);
            if apogee.is_none() && speed <= 0.0 && t > burnt_s {
                apogee = Some((height, t));
            }
            if apogee.is_some() && opened.is_none() && height < self.main_m {
                opened = Some((height, t));
            }
            heights_m.push(height);
        }
        // The loop ran past the top, so it holds one.
        let (apogee_m, top_s) = apogee.unwrap_or((f64::NAN, f64::NAN));
        Flown {
            heights_m,
            ground_m: self.ground_m,
            top_speed_m_s,
            apogee_m,
            apogee_s: LIFTOFF_S + top_s,
            drogue_m_s: opened.map(|(h, at)| (apogee_m - h) / (at - top_s)),
            opened_s: opened.map(|(_, at)| LIFTOFF_S + at),
            landing_s: LIFTOFF_S + t,
        }
    }
}

impl Flown {
    fn at(&self, t: f64) -> f64 {
        let mut before = 0.0;
        for (k, height) in (0_u32..).zip(&self.heights_m) {
            if LIFTOFF_S + f64::from(k) * STEP_S > t {
                return before;
            }
            before = *height;
        }
        self.ground_m
    }

    /// Its log, a sample every `every_s` in feet to `end_s`, none of them from one time of `hole` to
    /// the other. The heights read `share` of the truth, as on a warm day, and `moved` more.
    fn log(
        &self,
        every_s: f64,
        end_s: f64,
        hole: (f64, f64),
        share: f64,
        moved: impl Fn(u32, f64) -> f64,
    ) -> FlightLog {
        log((0..)
            .map(|k| (k, f64::from(k) * every_s))
            .take_while(|(_, t)| *t < end_s)
            .filter(|(_, t)| !(hole.0 < *t && *t < hole.1))
            .map(|(k, t)| {
                let height = share * self.at(t) + moved(k, t);
                (t, (height / FOOT_M).round() * FOOT_M)
            }))
    }
}

/// The least of a true height a barometer reads on a day 15 K warmer than the standard, the most the
/// bounds allow for: `216.65 K / 231.65 K`, in the standard's coldest air.
const WARM_DAY: f64 = 0.935;

/// Two motors, the second lit and burnt out in the gap. The first motor's speed is not the top speed, 57 m/s where
/// the rocket reached 161, though it falls off before the gap: the heights climb 99 m/s across it.
#[test]
fn a_motor_lit_in_a_gap_withholds_the_top_speed() {
    let rocket = Rocket {
        burns: &[(0.0, 1.2, 60.0), (3.4, 5.2, 90.0)],
        terminal_m_s: 110.0,
        drogue_m_s: 20.0,
        main_m_s: 6.0,
        main_m: 150.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let read = |hole| readings::read(&flown.log(0.05, 130.0, hole, 1.0, |_, _| 0.0));
    for hole in [(13.3, 15.4), (13.3, 18.0), (13.3, 21.0), (12.9, 24.0)] {
        let read = read(hole);
        assert!(for_a_gap(&read.max_speed), "{hole:?}: {:?}", read.max_speed);
        assert!(read.burnout.value().is_none(), "{hole:?}");
    }
    // With no gap it reads, and with one in the coast after both.
    for hole in [(0.0, 0.0), (19.0, 23.0)] {
        let read = read(hole);
        let given = read.max_speed.value().map(|v| (v.speed_m_s, v.bound_m_s));
        let what = format!("{hole:?}: {:?}", read.max_speed);
        assert!(holds(&what, given, false, flown.top_speed_m_s), "{what}");
    }
}

/// The apogee with a second motor lit in the gap beside it, on a warm day: the coast into the gap
/// says nothing of the top after it. A gap that began before the second motor read 1,022 m within 96 of
/// 1,153.
#[test]
fn a_motor_lit_in_a_gap_beside_the_top_hides_no_higher_one() {
    let rocket = Rocket {
        burns: &[(0.0, 1.9, 80.5), (3.6, 5.1, 180.0)],
        terminal_m_s: 95.0,
        drogue_m_s: 15.0,
        main_m_s: 5.0,
        main_m: 0.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let mut given = 0;
    for from in 0..12 {
        for to in 0..12 {
            let hole = (
                12.0 + 0.3 * f64::from(from),
                flown.apogee_s - 1.0 + 0.6 * f64::from(to),
            );
            for share in [1.0, WARM_DAY] {
                let read = readings::read(&flown.log(0.05, 130.0, hole, share, |_, _| 0.0));
                let what = format!("{hole:?}, heights read {share}");
                let apogee = read.apogee.value().map(|a| (a.height_m, a.bound_m));
                given += usize::from(holds(
                    &what,
                    apogee,
                    for_a_gap(&read.apogee),
                    flown.apogee_m,
                ));
            }
        }
    }
    println!("{given} of 288 given");
}

/// A gap from the boost to past the top in a log of 1, 2 or 5 samples a second, on a warm day: the
/// filter's window is seconds long there, and took the boost's one sample for a bad one. The apogee
/// then read 342 m within 56 of 407.
#[test]
fn a_gap_from_the_boost_in_a_slow_log_hides_no_higher_top() {
    let rocket = Rocket {
        burns: &[(0.0, 2.0, 120.0)],
        terminal_m_s: 45.0,
        drogue_m_s: 15.0,
        main_m_s: 6.0,
        main_m: 0.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    for every_s in [0.2, 0.5, 1.0] {
        for after_s in [0.3, 0.6, 1.0, 1.4, 1.9] {
            for past_s in [1.0, 2.0, 3.0, 4.0] {
                for share in [1.0, WARM_DAY] {
                    let hole = (LIFTOFF_S + after_s, flown.apogee_s + past_s);
                    let read = readings::read(&flown.log(every_s, 130.0, hole, share, |_, _| 0.0));
                    let what = format!("{hole:?}, every {every_s} s, heights read {share}");
                    let apogee = read.apogee.value().map(|a| (a.height_m, a.bound_m));
                    holds(&what, apogee, for_a_gap(&read.apogee), flown.apogee_m);
                }
            }
        }
    }
}

/// The main opens in a gap that starts 2 to 3 s after apogee, while the rocket still gathers speed under
/// its drogue: the drogue's leg read 11.0 m/s within 2.6 of 16.1. The rate it had by the gap isn't
/// the rate it went on at.
#[test]
fn a_main_that_opens_in_a_gap_soon_after_the_top_reads_no_slow_drogue() {
    let rocket = Rocket {
        burns: &[(0.0, 1.0, 60.0)],
        terminal_m_s: 100.0,
        drogue_m_s: 25.0,
        main_m_s: 4.0,
        main_m: 60.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let truth = flown.drogue_m_s.unwrap();
    for from in 0..25 {
        for length_s in [2.5, 4.0, 6.25, 8.0] {
            let from_s = flown.apogee_s + 1.0 + 0.2 * f64::from(from);
            let hole = (from_s, from_s + length_s);
            let read = readings::read(&flown.log(0.05, 130.0, hole, 1.0, |_, _| 0.0));
            let drogue = read
                .drogue_descent
                .value()
                .map(|d| (d.rate_m_s, d.bound_m_s));
            let what = format!("{hole:?}: {:?}", read.drogue_descent);
            holds(&what, drogue, drogue.is_none(), truth);
        }
    }
}

/// The main opens in a gap, and the first few samples after it are taken for the drogue's: the opening's
/// bound still reaches back over the gap. It read 48.75 s within 1.05 of 25.22, from a gap that ends
/// 1.1 s before landing. Two gaps with one sample between them hide it alike.
#[test]
fn a_main_that_opens_in_a_gap_is_timed_across_it() {
    let mut given = 0;
    for (drogue_m_s, main_m_s, main_m) in
        [(20.0, 6.0, 150.0), (25.0, 8.0, 90.0), (16.0, 6.0, 240.0)]
    {
        let rocket = Rocket {
            burns: &[(0.0, 1.0, 80.0)],
            terminal_m_s: 100.0,
            drogue_m_s,
            main_m_s,
            main_m,
            ground_m: 0.0,
        };
        let flown = rocket.flown();
        let truth = flown.opened_s.unwrap();
        for before in [0.7, 3.0] {
            for to in 0..40 {
                let hole = (truth - before, flown.landing_s - 0.6 - 0.25 * f64::from(to));
                for every_s in [0.05, 0.2] {
                    for middle in [None, Some(0.5 * (hole.0 + hole.1))] {
                        let whole = flown.log(every_s, 130.0, (0.0, 0.0), 1.0, |_, _| 0.0);
                        let kept = |t: f64| {
                            !(hole.0 < t && t < hole.1)
                                || middle.is_some_and(|m| (t - m).abs() < 0.5 * every_s)
                        };
                        let read = readings::read(&log(whole
                            .time_s
                            .iter()
                            .zip(&whole.altitude_m)
                            .filter(|(t, _)| kept(**t))
                            .map(|(t, h)| (*t, *h))));
                        let opening = read.main_descent.value().and_then(|main| main.opening);
                        let what = format!("{hole:?}, every {every_s} s, {middle:?}: {opening:?}");
                        let opening = opening.map(|opening| (opening.time_s, opening.bound_s));
                        given += usize::from(holds(&what, opening, true, truth));
                    }
                }
            }
        }
    }
    println!("{given} of 960 openings given");
    assert!(given > 100, "{given}");
}

/// A clock that jumps on by more than the speeds beside it bear out, but less than the flight time's bound: the
/// interval's lower end goes back by the jump too, so it holds the truth the clock hides.
#[test]
fn a_small_jump_goes_in_the_flight_times_interval() {
    let whole = readings::read(&jumped(60.0, 0.0));
    let whole = whole.flight_time.value().unwrap();
    let read = readings::read(&jumped(60.0, 2.5));
    let read = read.flight_time.value().unwrap();
    let (was, now) = (whole.interval_s.unwrap(), read.interval_s.unwrap());
    assert!((read.time_s - whole.time_s - 2.5).abs() < 1e-6, "{read:?}");
    assert!(read.bound_s > whole.bound_s + 2.0, "{read:?}");
    assert!(now.low < was.low + 0.5, "{was:?}, {now:?}");
}

/// Noise of up to 0.6 m either way, the same on every run.
fn noise_m(k: u32) -> f64 {
    let mixed = k
        .wrapping_mul(2_654_435_761)
        .rotate_left(13)
        .wrapping_mul(1_597_334_677)
        >> 8;
    1.2 * (f64::from(mixed) / f64::from(1_u32 << 24) - 0.5)
}

/// Down on ground 10 m above the pad, over the landing's ceiling, with 20 min on the ground while the
/// barometer drifts down 0.012 m/s: the track rests, and comes to the pad's level ten minutes late. The landing read
/// 619 s within 536 of 58, and the mean descent 0.72 m/s of 11.1.
#[test]
fn a_landing_well_above_the_pad_isnt_read_as_the_day_drifts() {
    for ground_m in [6.0, 10.0] {
        let rocket = Rocket {
            burns: &[(0.0, 1.5, 80.0)],
            terminal_m_s: 100.0,
            drogue_m_s: 20.0,
            main_m_s: 6.0,
            main_m: 150.0,
            ground_m,
        };
        let flown = rocket.flown();
        for drift_m_s in [0.008, 0.012] {
            for noisy in [0.0, 1.0] {
                let log = flown.log(0.1, flown.landing_s + 1_400.0, (0.0, 0.0), 1.0, |k, t| {
                    noisy * noise_m(k) - drift_m_s * t
                });
                let read = readings::read(&log);
                let what = format!("{ground_m} m up, drift {drift_m_s}, noise {noisy}");
                assert!(
                    withheld_as(&read.landing, "DownAboveThePad"),
                    "{what}: {:?}",
                    read.landing
                );
                assert!(read.flight_time.value().is_none(), "{what}");
                assert!(read.apogee.value().is_some(), "{what}");
            }
        }
    }
}

/// Down on ground 2.4 to 3 m up, under the ceiling but over the mark, in a noisy log: the landing comes seconds
/// late. No canopy's leg takes in the time on the ground: a drogue read 9.8 m/s within 1.1 of 15.8.
#[test]
fn a_landing_a_little_above_the_pad_reads_no_canopy_slow() {
    let mut given = 0;
    for ground in 0..8 {
        let ground_m = 1.8 + 0.2 * f64::from(ground);
        for main_m in [60.0, 120.0] {
            let rocket = Rocket {
                burns: &[(0.0, 1.5, 80.0)],
                terminal_m_s: 100.0,
                drogue_m_s: 16.0,
                main_m_s: 5.0,
                main_m,
                ground_m,
            };
            let flown = rocket.flown();
            let truth = flown.drogue_m_s.unwrap();
            for shift in 0..10 {
                let log = flown.log(0.1, flown.landing_s + 60.0, (0.0, 0.0), 1.0, |k, t| {
                    noise_m(k + 1_000 * shift) - 0.004 * t
                });
                let read = readings::read(&log);
                let what = format!("{ground_m:.1} m up, main at {main_m} m, noise {shift}");
                let leg = |leg: &Reading<readings::Descent>| {
                    leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s))
                };
                let drogue = leg(&read.drogue_descent);
                let main = leg(&read.main_descent);
                given += usize::from(holds(&what, drogue, drogue.is_none(), truth));
                given += usize::from(holds(&what, main, main.is_none(), 5.0));
            }
        }
    }
    println!("{given} of 320 legs given");
    assert!(given > 100, "{given}");
}
