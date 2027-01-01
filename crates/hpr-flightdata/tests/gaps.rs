//! Gaps in a log's heights: samples a radio or a card lost, blank cells, and a clock that jumps
//! on; and two that hide a top as a gap does, a sensor stuck at one height and a log that slows down.
//! Each reading beside a gap holds the truth in its bound, or is withheld for the gap; a reading the gap
//! can't move is left as it was. Every log here is invented.

use hpr_flightdata::log::{Channel, FlightLog, LogFormat, Quantity, Stated};
use hpr_flightdata::readings::interval::Interval;
use hpr_flightdata::readings::{self, Reading, Readings};
use hpr_flightdata::smoother;

const G: f64 = 9.806_65;
/// A flight: the height above the pad at a time, m.
type Height<'a> = &'a dyn Fn(f64) -> f64;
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
    let given = apogee_in_bounds(what, read, truth_m, truth_s);
    if let Some(apogee) = read.apogee.value() {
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

/// The apogee's height and time within their bounds, or withheld for a gap.
fn apogee_in_bounds(what: &str, read: &Readings, truth_m: f64, truth_s: f64) -> bool {
    let apogee = read.apogee.value();
    let gap = for_a_gap(&read.apogee);
    let given = holds(what, apogee.map(|a| (a.height_m, a.bound_m)), gap, truth_m);
    holds(
        what,
        apogee.map(|a| (a.time_s, a.time_bound_s)),
        gap,
        truth_s,
    );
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

/// Every gap of 0.5 to 4.25 s near a low flight's top, its rows gone or blank: 1,248 of them.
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

/// Samples lost in the boost: the fits left beside the gap read a lower speed than the top, and a later
/// one than burnout's. The apogee, seen whole, is as it was.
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
    // Two seconds blank from liftoff on.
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

/// A clock that jumps on in the drogue's descent, no height lost: height over the log's time
/// reads the descent slow, and the flight time long by the jump. The main's leg, whose clock is whole, still reads.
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

/// A jump of 2.2 s slows the drogue's rate by 0.6 m/s and the mean from apogee by 0.4. What it may have slowed them by goes
/// on the high side of the rate's 90% interval and in the mean's bound, on top of what the whole log has.
#[test]
fn a_small_jump_in_the_descent_widens_both_rates_by_what_it_slows_them() {
    let rates = |log: &FlightLog| {
        let read = readings::read(log);
        let drogue = read.drogue_descent.value().unwrap();
        let landing = read.landing.value().unwrap();
        let over_m_s = drogue.interval_m_s.unwrap().high - drogue.rate_m_s;
        [
            (drogue.rate_m_s, over_m_s),
            (
                landing.mean_descent_rate_m_s,
                landing.mean_descent_rate_bound_m_s,
            ),
        ]
    };
    let whole = rates(&log(rows(130.0, flight)));
    let slowed = rates(&jumped(60.0, 2.2));
    for ((rate, reaches), (slow_rate, slow_reaches)) in whole.into_iter().zip(slowed) {
        let by_m_s = rate - slow_rate;
        let said = format!("{whole:?} against {slowed:?}");
        assert!(by_m_s > 0.3, "{said}");
        assert!(slow_reaches - reaches > 0.7 * by_m_s, "{said}");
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
/// descent isn't said to show one.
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
        let top_speed = |hole: (f64, f64), blank: bool| {
            readings::read(&lost_at(every_s, flight, hole, blank)).max_speed
        };
        let whole = top_speed((0.0, 0.0), false);
        let top = whole.value().unwrap();
        assert!(
            (top.speed_m_s - TOP_SPEED_M_S).abs() <= top.bound_m_s,
            "{top:?}"
        );
        for from in 0..8 {
            for to in 0..10 {
                for blank in [false, true] {
                    let hole = (10.5 + 0.1 * f64::from(from), 26.0 + 0.7 * f64::from(to));
                    let read = top_speed(hole, blank);
                    let what = format!("{hole:?}, every {every_s} s, blank {blank}");
                    // Or the climb falls away in it, by what is left of the track.
                    let unseen = for_a_gap(&read) || withheld_as(&read, "NoisySpeed");
                    assert!(unseen, "{what}: {read:?}");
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
        // Past the top by no more than the median reaches, its last samples can't show a rocket that
        // climbs on from one that falls. A sample later they can.
        for (past_s, is_floor) in [(0.2, true), (0.25, true), (0.3, false)] {
            let read = readings::read(&lost(flight, (apogee_s() + past_s, 200.0), blank));
            let what = format!("blank {blank} from {past_s} s past the top");
            let apogee = read.apogee.value().expect(&what);
            assert_eq!(apogee.is_floor, is_floor, "{what}: {apogee:?}");
            assert_eq!(apogee.height_interval_m.is_none(), is_floor, "{what}");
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

/// Up to 2 s of cells lost about touchdown, blank or gone, end no canopy's leg late. Nor do gaps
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
/// says nothing of the top after it.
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
/// filter's window is seconds long there, and can take the boost's one sample for a bad one.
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
/// its drogue: the rate it had by the gap isn't the rate it went on at. A gap that starts sooner or
/// ends before the main opens leaves a rate to give.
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
    let main = rocket.main_m / (flown.landing_s - flown.opened_s.unwrap());
    let (mut given, mut mains) = (0, 0);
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
            given += usize::from(holds(&what, drogue, for_a_gap(&read.drogue_descent), truth));
            let what = format!("{hole:?}: {:?}", read.main_descent);
            let leg = read.main_descent.value();
            let leg = leg.map(|leg| (leg.rate_m_s, leg.bound_m_s));
            mains += usize::from(holds(&what, leg, for_a_gap(&read.main_descent), main));
        }
    }
    println!("{given} drogue's and {mains} main's legs of 100 given");
    assert!(given > 5 && mains > 50, "{given}, {mains}");
}

/// The main opens in a gap, and the first few samples after it are taken for the drogue's: the opening's
/// bound still reaches back over the gap. Two gaps with one sample between them hide it alike.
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
/// A clock that jumps on just before or after the top, nothing lost. A rocket hangs there: at next to no speed
/// the least height between two samples takes any time, and a jump of 3 s passed for the climb's.
#[test]
fn a_clock_that_jumps_by_the_top_gives_no_flight_time_past_its_bound() {
    for descent_m_s in [12.0, 24.0] {
        for late_s in [0.0, 0.03, 0.05, 0.07] {
            // The low flight twice as long and four times as high: 392 m up, 10 s off the pad.
            let low = low_flight(0.5 * descent_m_s);
            let flight = |t: f64| 4.0 * low(5.0 + 0.5 * (t - 5.0 - late_s));
            let whole = lost_at(0.1, flight, (0.0, 0.0), false);
            let flown_s = 10.0 + 40.0 * G / descent_m_s + 0.5 * descent_m_s / G;
            let read = readings::read(&whole);
            let time = |read: &Readings| read.flight_time.value().map(|f| (f.time_s, f.bound_s));
            assert!(holds("whole", time(&read), false, flown_s));
            for jump_s in [3.0, 4.0, 8.0] {
                for place in 0..31 {
                    let at_s = 15.0 + late_s - 0.75 + 0.05 * f64::from(place);
                    let on = |t: &f64| if *t < at_s { *t } else { t + jump_s };
                    let read = readings::read(&FlightLog {
                        time_s: whole.time_s.iter().map(on).collect(),
                        ..whole.clone()
                    });
                    let what = format!("{jump_s} s on at {at_s:.2} s, {descent_m_s} m/s");
                    holds(&what, time(&read), for_a_gap(&read.flight_time), flown_s);
                }
            }
        }
    }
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

/// Down on ground 2.1 to 2.5 m up, in a log to the foot, then a gap that starts while the rocket rests there,
/// so the landing is read a few samples after the gap: the legs run to the last height before it. Run
/// to the landing, they took the rest for the main's leg.
#[test]
fn a_gap_just_after_touchdown_leaves_the_legs_right() {
    let mut given = 0;
    for ground in 0..5 {
        let rocket = Rocket {
            burns: &[(0.0, 0.9, 117.6)],
            terminal_m_s: 127.0,
            drogue_m_s: 18.0,
            main_m_s: 6.0,
            main_m: 60.0,
            ground_m: 2.1 + 0.1 * f64::from(ground),
        };
        let flown = rocket.flown();
        let truth = flown.drogue_m_s.unwrap();
        let main = (rocket.main_m - rocket.ground_m) / (flown.landing_s - flown.opened_s.unwrap());
        for shift in 0..4 {
            let whole = flown.log(0.1, flown.landing_s + 60.0, (0.0, 0.0), 1.0, |k, _| {
                0.4 * noise_m(k + 1_000 * shift)
            });
            let feet = |h: &f64| (h / 0.3048).round() * 0.3048;
            let whole = log(whole
                .time_s
                .iter()
                .copied()
                .zip(whole.altitude_m.iter().map(feet)));
            for (from, length_s) in (0..4).flat_map(|from| [0.7, 1.5].map(|long| (from, long))) {
                let from_s = flown.landing_s + 0.1 + 0.2 * f64::from(from);
                let hole = (from_s, from_s + length_s);
                let read = readings::read(&without(&whole, &[hole]));
                let what = format!("{} m up, {hole:?}, noise {shift}", rocket.ground_m);
                for (leg, truth) in [(&read.drogue_descent, truth), (&read.main_descent, main)] {
                    let leg = leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
                    given += usize::from(holds(&what, leg, leg.is_none(), truth));
                }
            }
        }
    }
    println!("{given} of 320 legs by a gap after touchdown given");
    assert!(given > 100, "{given}");
}

/// Blank cells read as lost rows do, to the last bit, wherever they lie. Counted in the median's
/// window and in a rate's span, 1 s of them in the coast withheld the top speed for a motor lit there,
/// and 2.6 s of them before touchdown said the rocket had stopped falling.
#[test]
fn blank_cells_read_as_lost_rows() {
    for length_s in [0.6, 1.0, 1.9, 2.6] {
        for place in 0..54 {
            let from_s = 9.02 + 2.07 * f64::from(place);
            let hole = (from_s, from_s + length_s);
            let [gone, blank] =
                [false, true].map(|blank| readings::read(&lost(flight, hole, blank)));
            assert_eq!(gone, blank, "{hole:?}");
        }
    }
    for (every_s, hole) in [(0.05, (18.0, 19.0)), (0.02, (13.99, 14.61))] {
        let read = readings::read(&lost_at(every_s, flight, hole, true));
        let top = read.max_speed.value().unwrap();
        assert!(
            (top.speed_m_s - TOP_SPEED_M_S).abs() <= top.bound_m_s,
            "{hole:?}: {top:?}"
        );
    }
    // Several of them before the main opens, with less than a second between them.
    for first_s in [5.0, 4.6, 3.0] {
        let opened_s = apogee_s() + main_after_s();
        let holes = [(first_s, 1.1), (first_s - 1.35, 1.05), (first_s - 2.7, 0.7)]
            .map(|(before_s, length_s)| (opened_s - before_s, opened_s - before_s + length_s));
        let inside = |t: f64| holes.iter().any(|(from, to)| *from < t && t < *to);
        let read = |blank: bool| {
            readings::read(&log(rows(130.0, flight)
                .filter(|(t, _)| blank || !inside(*t))
                .map(|(t, h)| (t, if inside(t) { f64::NAN } else { h }))))
        };
        let blank = read(true);
        assert_eq!(read(false), blank, "{holes:?}");
        for (leg, truth) in [
            (&blank.drogue_descent, DROGUE_M_S),
            (&blank.main_descent, MAIN_M_S),
        ] {
            let leg = leg.value().unwrap_or_else(|| panic!("{holes:?}: {leg:?}"));
            assert!(
                (leg.rate_m_s - truth).abs() <= leg.bound_m_s,
                "{holes:?}: {leg:?}"
            );
        }
    }
    for hole in [(113.49, 116.11), (114.59, 115.21)] {
        let read = readings::read(&lost(flight, hole, true));
        let landing = read.landing.value().unwrap();
        assert!(
            (landing.time_s - landing_s()).abs() <= landing.bound_s,
            "{hole:?}: {landing:?}"
        );
    }
}

/// A log that samples its pad every 1 to 5 s and the flight 20 times a second, with nothing from the
/// pad's last sample to some way up the climb: lost, or blank. Up to twice the pad's interval that is
/// its rate and no gap, but it hides the boost as well as one does. So the top speed is given only
/// where the climb after it shows one, and liftoff may lie anywhere in it.
#[test]
fn a_boost_lost_after_a_slow_pad_withholds_the_top_speed() {
    let rocket = Rocket {
        burns: &[(0.0, 1.5, 88.0)],
        terminal_m_s: 100.0,
        drogue_m_s: 20.0,
        main_m_s: 6.0,
        main_m: 120.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let coast_s = flown.apogee_s - LIFTOFF_S;
    let (mut liftoffs, mut speeds) = ([0, 0], [0, 0]);
    for pad_s in [1.0, 2.0, 5.0] {
        for waited in [0.1, 0.5, 0.9] {
            for place in 0..30 {
                let past_s = 0.05 + 0.25 * f64::from(place);
                if past_s > coast_s - 1.0 {
                    continue;
                }
                let (from_s, to_s) = (LIFTOFF_S - waited * pad_s, LIFTOFF_S + past_s);
                // Four samples of it past the log's first three, which no reading rests on (#1103).
                let pad = (0..7).rev().map(|k| (from_s - f64::from(k) * pad_s, 0.0));
                let climb = |blank: bool| {
                    let first_s = if blank { from_s } else { to_s };
                    (1..)
                        .map(move |k| first_s + 0.05 * f64::from(k))
                        .take_while(|t| *t < 130.0)
                        .map(|t| (t, if t < to_s { f64::NAN } else { flown.at(t) }))
                };
                for blank in [false, true] {
                    let read = readings::read(&log(pad.clone().chain(climb(blank))));
                    let what =
                        format!("pad every {pad_s} s, {from_s} s to {to_s} s, blank {blank}");
                    let liftoff = read.liftoff.value().map(|l| (l.time_s, l.bound_s));
                    let given = holds(&what, liftoff, for_a_gap(&read.liftoff), LIFTOFF_S);
                    liftoffs[usize::from(!given)] += 1;
                    let top = read.max_speed.value();
                    let given = holds(
                        &what,
                        top.map(|top| (top.speed_m_s, top.bound_m_s)),
                        for_a_gap(&read.max_speed),
                        flown.top_speed_m_s,
                    );
                    speeds[usize::from(!given)] += 1;
                    let burnout = read.burnout.value();
                    assert!(
                        burnout.is_none_or(|b| b.time_s - b.bound_s <= LIFTOFF_S + 1.5),
                        "{what}: {burnout:?}"
                    );
                }
            }
        }
    }
    println!("liftoff {liftoffs:?}, top speed {speeds:?}: given, withheld");
    assert!(liftoffs[0] > 200, "{liftoffs:?}");
    assert!(speeds[0] > 50 && speeds[1] > 200, "{speeds:?}");
}

/// A log that samples the climb 50 times a second and the descent once every 0.5 to 2 s, with 5 or 8 s
/// of the main's leg lost. The heights beside that gap are read off the samples near it in time: as
/// many as the climb's window counts would run on to the rocket at rest on the ground.
#[test]
fn a_gap_in_a_slowly_sampled_descent_holds_the_landing() {
    let mut given = 0;
    for main_m_s in [4.0, 6.0, 8.0] {
        let rocket = Rocket {
            burns: &[(0.0, 1.5, 88.0)],
            terminal_m_s: 100.0,
            drogue_m_s: 20.0,
            main_m_s,
            main_m: 120.0,
            ground_m: 0.0,
        };
        let flown = rocket.flown();
        for slow_s in [0.5, 1.0, 1.5, 2.0] {
            for before_s in [3.0, 5.0, 8.0, 10.0, 14.0] {
                for length_s in [5.0, 8.0] {
                    for rests_s in [6.0, 12.0, 20.0] {
                        let to_s = flown.landing_s - before_s;
                        let fast = (0..).map(|k| 0.02 * f64::from(k));
                        let slow_from_s = flown.apogee_s + 1.0;
                        let slow = (1..).map(|k| slow_from_s + slow_s * f64::from(k));
                        let read = readings::read(&log(fast
                            .take_while(|t| *t < slow_from_s)
                            .chain(slow.take_while(|t| *t < flown.landing_s + rests_s))
                            .filter(|t| *t < to_s - length_s || *t >= to_s)
                            .map(|t| (t, flown.at(t)))));
                        let what = format!(
                            "{main_m_s} m/s, every {slow_s} s, {length_s} s to {before_s} s before \
                             landing, {rests_s} s of rest"
                        );
                        let what = format!("{what}: {:?}", read.landing);
                        let landing = read.landing.value().map(|l| (l.time_s, l.bound_s));
                        let ends = withheld_as(&read.landing, "EndsBeforeLanding");
                        let gap = for_a_gap(&read.landing) || ends;
                        given += usize::from(holds(&what, landing, gap, flown.landing_s));
                        let flight = read.flight_time.value().map(|f| (f.time_s, f.bound_s));
                        let gap = for_a_gap(&read.flight_time) || ends;
                        holds(&what, flight, gap, flown.landing_s - LIFTOFF_S);
                    }
                }
            }
        }
    }
    println!("{given} of 360 landings given");
    assert!(given > 200, "{given}");
}

/// `whole` without its samples in `holes`: their rows gone.
fn without(whole: &FlightLog, holes: &[(f64, f64)]) -> FlightLog {
    let kept = |t: f64| !holes.iter().any(|(from, to)| *from < t && t < *to);
    let rows = whole.time_s.iter().zip(&whole.altitude_m);
    log(rows.filter(|(t, _)| kept(**t)).map(|(t, h)| (*t, *h)))
}

/// The main's leg of a log with nothing lost, held to its truth: what a gap then withholds was there.
fn whole_main_holds(whole: &FlightLog, main_m_s: f64) {
    let read = readings::read(whole).main_descent;
    let holds = read
        .value()
        .map(|leg| (leg.rate_m_s - main_m_s).abs() <= leg.bound_m_s);
    assert_eq!(holds, Some(true), "{read:?}");
}

/// Noise of up to `most_m` either way, the same for the same sample.
fn noise(k: u32, most_m: f64) -> f64 {
    most_m * (f64::from(k.wrapping_mul(2_654_435_761) >> 16) / 32_767.5 - 1.0)
}

/// Up to nine gaps in a row with one to four samples between them, about the main's opening. Most
/// intervals there are gaps, so the rate the log samples at has to be told from further off, and the drogue
/// looked for further back. The descent isn't said to show one canopy, and no leg reads past its bound.
#[test]
fn gaps_in_a_row_hide_no_canopy() {
    let rocket = Rocket {
        burns: &[(0.0, 1.2, 120.0)],
        terminal_m_s: 150.0,
        drogue_m_s: 25.0,
        main_m_s: 5.0,
        main_m: 140.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let (drogue, opened_s) = (flown.drogue_m_s.unwrap(), flown.opened_s.unwrap());
    let main = rocket.main_m / (flown.landing_s - opened_s);
    let lengths = [2.0, 1.3, 0.6, 1.8, 2.4, 2.8, 0.7, 2.7, 1.1];
    let mut given = [0, 0];
    for every_s in [0.05, 0.1, 0.2] {
        let whole = flown.log(every_s, 130.0, (0.0, 0.0), 1.0, |_, _| 0.0);
        for count in 2..=lengths.len() {
            for between in 1..=4 {
                for place in 0..8 {
                    let mut from_s = opened_s - 8.0 + f64::from(place);
                    let holes: Vec<(f64, f64)> = lengths[..count]
                        .iter()
                        .map(|length_s| {
                            let hole = (from_s, from_s + length_s);
                            from_s = hole.1 + every_s * f64::from(between);
                            hole
                        })
                        .collect();
                    let read = readings::read(&without(&whole, &holes));
                    let what = format!("every {every_s} s, {between} between, {holes:?}");
                    for (n, (leg, truth)) in
                        [(&read.drogue_descent, drogue), (&read.main_descent, main)]
                            .into_iter()
                            .enumerate()
                    {
                        let what = format!("{what}: {leg:?}");
                        let rate = leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
                        given[n] += usize::from(holds(&what, rate, for_a_gap(leg), truth));
                    }
                }
            }
        }
    }
    println!("{given:?} of 768 legs given");
    assert!(given[0] > 300 && given[1] > 300, "{given:?}");
}

/// Two short gaps in a drogue's leg of 5 s, the first while the rocket still gathers speed from the top.
/// Before them it falls no faster than a main's mark, and after them it does: there was a drogue.
#[test]
fn gaps_in_a_short_drogues_leg_dont_hide_it() {
    let rocket = Rocket {
        burns: &[(0.0, 1.0, 105.0)],
        terminal_m_s: 100.0,
        drogue_m_s: 28.0,
        main_m_s: 5.8,
        main_m: 180.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let opened_s = flown.opened_s.unwrap();
    let main = rocket.main_m / (flown.landing_s - opened_s);
    let whole = flown.log(0.02, 130.0, (0.0, 0.0), 1.0, |k, _| noise(k, 0.4));
    let mut given = 0;
    for place in 0..30 {
        for (first_s, second_s) in [(0.9, 0.6), (0.6, 0.6), (1.2, 0.8)] {
            let from_s = flown.apogee_s + 1.0 + 0.1 * f64::from(place);
            let second = from_s + first_s + 0.36;
            let holes = [(from_s, from_s + first_s), (second, second + second_s)];
            let read = readings::read(&without(&whole, &holes));
            let what = format!("{holes:?}, open at {opened_s}: {:?}", read.main_descent);
            let leg = read.main_descent.value();
            let leg = leg.map(|leg| (leg.rate_m_s, leg.bound_m_s));
            given += usize::from(holds(&what, leg, for_a_gap(&read.main_descent), main));
        }
    }
    println!("{given} of 90 legs given");
    assert!(given > 45, "{given}");
}

/// A log that slows from 20 samples a second to 5 just after the top, so that most of a short drogue's leg
/// is its slow first second, with the main's opening lost in a gap: the rocket falls into it fast, so the
/// descent isn't said to show one canopy.
#[test]
fn a_fast_fall_into_a_gap_isnt_one_canopy() {
    let rocket = Rocket {
        burns: &[(0.0, 1.1, 105.0)],
        terminal_m_s: 66.0,
        drogue_m_s: 32.0,
        main_m_s: 8.6,
        main_m: 170.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let opened_s = flown.opened_s.unwrap();
    let main = rocket.main_m / (flown.landing_s - opened_s);
    let whole = flown.log(0.05, 130.0, (0.0, 0.0), 1.0, |_, _| 0.0);
    let slows_s = flown.apogee_s + 1.0;
    let rows = (0_u32..).zip(whole.time_s.iter().zip(&whole.altitude_m));
    let slowed = log(rows
        .filter(|(k, (t, _))| **t < slows_s || k % 4 == 0)
        .map(|(_, (t, h))| (*t, *h)));
    whole_main_holds(&slowed, main);
    let mut given = 0;
    for from in 0..14 {
        for length_s in [0.66, 1.0, 1.5, 2.5] {
            let from_s = opened_s - 1.3 + 0.1 * f64::from(from);
            let hole = (from_s, from_s + length_s);
            let read = readings::read(&without(&slowed, &[hole]));
            let what = format!("{hole:?}: {:?}", read.main_descent);
            let leg = read.main_descent.value();
            let leg = leg.map(|leg| (leg.rate_m_s, leg.bound_m_s));
            given += usize::from(holds(&what, leg, for_a_gap(&read.main_descent), main));
        }
    }
    println!("{given} of 56 legs given");
}

/// Gaps in a row from the top to past the main's opening, with 0.3 s of samples between them, too few for a
/// rate: the first rate known to be slow comes seconds after the top, so the descent isn't said to show one
/// canopy. The running median carried that rate back to the top.
#[test]
fn gaps_in_a_row_over_a_drogues_leg_arent_one_canopy() {
    let rocket = Rocket {
        burns: &[(0.0, 1.0, 75.0)],
        terminal_m_s: 60.0,
        drogue_m_s: 17.0,
        main_m_s: 7.5,
        main_m: 100.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let (opened_s, drogue) = (flown.opened_s.unwrap(), flown.drogue_m_s.unwrap());
    let main = rocket.main_m / (flown.landing_s - opened_s);
    let whole = flown.log(0.05, 130.0, (0.0, 0.0), 1.0, |_, _| 0.0);
    whole_main_holds(&whole, main);
    let mut given = 0;
    for from in 0..20 {
        for length_s in [1.0, 1.6, 2.4] {
            let from_s = flown.apogee_s - 1.0 + 0.1 * f64::from(from);
            let holes: Vec<(f64, f64)> = (0..)
                .map(|k| from_s + (length_s + 0.3) * f64::from(k))
                .take_while(|from_s| *from_s < opened_s + 3.0)
                .map(|from_s| (from_s, from_s + length_s))
                .collect();
            let read = readings::read(&without(&whole, &holes));
            for (leg, truth) in [(&read.drogue_descent, drogue), (&read.main_descent, main)] {
                let what = format!("{length_s} s from {from_s:.1} s: {leg:?}");
                let rate = leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
                let hidden = rate.is_none() && leg.reason() != Some(readings::Reason::OneCanopy);
                given += usize::from(holds(&what, rate, hidden, truth));
            }
        }
    }
    println!("{given} of 120 legs of a row of gaps given");
}
/// Samples lost in bursts from before the main opens until landing, as a radio loses them. The stretches between are
/// too short for a rate until some seconds after it opens, and the running median carries the main's rate back over
/// them, so the main may have opened in any gap after the start found for it. Rated from that start, its leg took
/// in the drogue's fall. It is rated from the first sample known to be under it.
#[test]
fn gaps_in_a_row_about_the_mains_opening_read_it_no_faster() {
    let mut given = 0;
    let (mut openings, mut intervals) = (0, 0);
    for (drogue_m_s, main_m_s) in [(22.0, 6.5), (30.0, 5.0)] {
        let rocket = Rocket {
            burns: &[(0.0, 1.2, 90.0)],
            terminal_m_s: 100.0,
            drogue_m_s,
            main_m_s,
            main_m: 80.0,
            ground_m: 0.0,
        };
        let flown = rocket.flown();
        let (opened_s, drogue) = (flown.opened_s.unwrap(), flown.drogue_m_s.unwrap());
        let main = rocket.main_m / (flown.landing_s - opened_s);
        let whole = flown.log(0.05, 130.0, (0.0, 0.0), 1.0, |k, _| noise(k, 0.2));
        whole_main_holds(&whole, main);
        for place in 0..20 {
            for (length_s, after_s) in [(1.4, 0.7), (1.0, 0.7), (1.0, 1.0)] {
                let mut holes = Vec::new();
                let mut from_s = opened_s - 6.0 + 0.1 * f64::from(place);
                while from_s < flown.landing_s - 2.0 {
                    let to_s = from_s + length_s;
                    holes.push((from_s, to_s));
                    from_s = to_s + if to_s < opened_s + 0.7 { 0.45 } else { after_s };
                }
                let read = readings::read(&without(&whole, &holes));
                let what = format!("{length_s} s lost at a time, {holes:?}");
                for (leg, truth) in [(&read.drogue_descent, drogue), (&read.main_descent, main)] {
                    let rate = leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
                    let hidden =
                        rate.is_none() && leg.reason() != Some(readings::Reason::OneCanopy);
                    let what = format!("{what}: {leg:?}");
                    given += usize::from(holds(&what, rate, hidden, truth));
                }
                let opening = read.main_descent.value().and_then(|leg| leg.opening);
                let time = opening.map(|opening| (opening.time_s, opening.bound_s));
                holds(
                    &format!("{what}: {opening:?}"),
                    time,
                    time.is_none(),
                    opened_s,
                );
                openings += usize::from(opening.is_some());
                intervals += usize::from(opening.is_some_and(|o| o.interval_s.is_some()));
            }
        }
    }
    println!("{given} of 240 legs with bursts about the opening given");
    assert!(given > 180, "{given}");
    // The rate at the opening is asked of the leg from there too. Asked from before the gaps it
    // took in the drogue's fall, passed the main's mark, and left no time bounded.
    println!("{intervals} of {openings} openings with an interval");
    assert!(
        openings > 60 && intervals == openings,
        "{intervals} of {openings}"
    );
}

/// A logger that slows from 50 samples a second to 2 for 13 s, from soon after the main opens, and speeds up again,
/// with nothing lost. The rates' running median spans longer there, and still tells two canopies.
#[test]
fn a_log_that_slows_for_a_stretch_still_shows_two_canopies() {
    for burns in [
        &[(0.0, 1.1, 85.0)],
        &[(0.0, 1.6, 60.0)],
        &[(0.0, 2.2, 45.0)],
    ] {
        let rocket = Rocket {
            burns,
            terminal_m_s: 100.0,
            drogue_m_s: 16.1,
            main_m_s: 5.7,
            main_m: 219.0,
            ground_m: 0.0,
        };
        let flown = rocket.flown();
        let (opened_s, drogue) = (flown.opened_s.unwrap(), flown.drogue_m_s.unwrap());
        let main = rocket.main_m / (flown.landing_s - opened_s);
        for after_s in [0.7, 0.8, 0.9, 1.0, 1.2] {
            let slow = opened_s + after_s..opened_s + after_s + 13.1;
            let mut times = vec![0.0];
            while let Some(t) = times
                .last()
                .copied()
                .filter(|t| *t < flown.landing_s + 15.0)
            {
                times.push(t + if slow.contains(&t) { 0.5 } else { 0.02 });
            }
            let rows = (0..).zip(times);
            let read = readings::read(&log(rows.map(|(k, t)| (t, flown.at(t) + noise(k, 0.3)))));
            for (leg, truth) in [(&read.drogue_descent, drogue), (&read.main_descent, main)] {
                let what = format!("slow from {after_s} s after the opening: {leg:?}");
                let rate = leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
                assert!(holds(&what, rate, false, truth), "{what}");
            }
        }
    }
}

/// A gap that starts from three seconds before the main opens to three after. Where the main may have opened in it, the
/// first height known to be under the main is given as a floor. That height was
/// given as the opening's.
#[test]
fn the_height_of_an_opening_a_gap_may_hide_is_a_floor() {
    let rocket = Rocket {
        burns: &[(0.0, 1.6, 78.5)],
        terminal_m_s: 100.0,
        drogue_m_s: 22.0,
        main_m_s: 6.5,
        main_m: 200.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let opened_s = flown.opened_s.unwrap();
    let whole = flown.log(0.05, 80.0, (0.0, 0.0), 1.0, |k, _| noise(k, 0.2));
    let opening = |log: &FlightLog| readings::read(log).main_descent.value()?.opening;
    assert!(!opening(&whole).unwrap().height_is_floor);
    let (mut floors, mut given) = (0, 0);
    for start in -30..=30 {
        for length_s in [1.0, 3.0, 8.0] {
            let from_s = opened_s + 0.1 * f64::from(start);
            let what = format!("{length_s} s lost from {from_s:.1} s, open at {opened_s:.1} s");
            let Some(opening) = opening(&without(&whole, &[(from_s, from_s + length_s)])) else {
                continue;
            };
            let past_m = opening.height_m - rocket.main_m;
            if opening.height_is_floor {
                assert!(past_m < 5.0, "{what}: {opening:?}");
                floors += 1;
            } else {
                assert!(past_m.abs() < 15.0, "{what}: {opening:?}");
            }
            if start >= 15 {
                assert!(!opening.height_is_floor, "{what}: {opening:?}");
            }
            given += 1;
        }
    }
    println!("{given} of 183 openings given, {floors} as a floor");
    assert!(given > 150 && floors > 80, "{given}, {floors}");
}

/// A logger that drops to a sample every 1.5 to 3 s as the rocket comes down: its last sample in the air is that
/// long before the first on the ground, and the rocket may have rested most of the time between. Timed to the one
/// on the ground, the main read slow. Its leg ends at the last in the air.
#[test]
fn a_log_that_slows_as_the_rocket_lands_reads_the_main_no_slower() {
    let rocket = Rocket {
        burns: &[(0.0, 2.36, 73.0)],
        terminal_m_s: 56.0,
        drogue_m_s: 36.0,
        main_m_s: 7.3,
        main_m: 86.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let main = rocket.main_m / (flown.landing_s - flown.opened_s.unwrap());
    for every_s in [1.5, 2.0, 3.0] {
        for before in 0..15 {
            let slows_s = flown.landing_s - 0.2 * f64::from(before);
            let fast = (0..)
                .map(|k| 0.05 * f64::from(k))
                .take_while(|t| *t < slows_s);
            let slow = (0..).map(|k| slows_s + every_s * f64::from(k));
            let times = (0..).zip(fast.chain(slow).take_while(|t| *t < 130.0));
            let read = readings::read(&log(times.map(|(k, t)| (t, flown.at(t) + noise(k, 0.1)))));
            let rate = read.main_descent.value();
            let what = format!("every {every_s} s from {slows_s:.2} s: {rate:?}");
            let rate = rate.map(|leg| (leg.rate_m_s, leg.bound_m_s));
            assert!(holds(&what, rate, false, main));
        }
    }
}

/// The main opens in the last of three gaps, about nine seconds after the top.
/// Its leg ended at the first and was followed through that one alone, as far as it could have run,
/// which read slow. It could have run through all three.
#[test]
fn a_drogue_is_followed_through_every_gap_the_main_may_open_in() {
    for (drogue_m_s, (last_s, between_s, middle_s, before_s, first_s)) in [
        (32.0, (1.34, 0.35, 1.34, 0.43, 1.03)),
        (36.0, (1.18, 0.36, 1.08, 0.48, 0.96)),
    ] {
        let rocket = Rocket {
            burns: &[(0.0, 1.4, 75.0)],
            terminal_m_s: 75.0,
            drogue_m_s,
            main_m_s: 6.0,
            main_m: 70.0,
            ground_m: 0.0,
        };
        let flown = rocket.flown();
        let (opened_s, drogue) = (flown.opened_s.unwrap(), flown.drogue_m_s.unwrap());
        let main = rocket.main_m / (flown.landing_s - opened_s);
        let whole = flown.log(0.05, 130.0, (0.0, 0.0), 1.0, |k, _| noise(k, 0.2));
        for late in 1..17 {
            let to_s = opened_s + 0.05 * f64::from(late);
            let last = (to_s - last_s - 1.0, to_s);
            let middle = (last.0 - between_s - middle_s, last.0 - between_s);
            let first = (middle.0 - before_s - first_s, middle.0 - before_s);
            let read = readings::read(&without(&whole, &[first, middle, last]));
            for (leg, truth) in [(&read.drogue_descent, drogue), (&read.main_descent, main)] {
                let rate = leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
                holds(
                    &format!("to {to_s:.2} s: {leg:?}"),
                    rate,
                    for_a_gap(leg),
                    truth,
                );
            }
        }
    }
}

/// A drogue 1.8 times as fast as the main, near the mark that tells the two apart, on a noisy log. One rate before the
/// gap passed for the main's by noise alone, so the gap was taken to hide no opening, and it was timed before it.
/// The main's rates must be slow by their median too.
#[test]
fn a_noisy_drogues_one_slow_rate_isnt_the_main() {
    let (mut given, mut flights) = (0, 0);
    for (drogue_m_s, main_m_s) in [(11.0, 6.0), (14.5, 8.0)] {
        let rocket = Rocket {
            burns: &[(0.0, 1.4, 90.0)],
            terminal_m_s: 100.0,
            drogue_m_s,
            main_m_s,
            main_m: 120.0,
            ground_m: 0.0,
        };
        let flown = rocket.flown();
        let opened_s = flown.opened_s.unwrap();
        let track: Vec<(f64, f64)> = (0..1_300)
            .map(|k| 0.1 * f64::from(k))
            .map(|t| (t, flown.at(t)))
            .collect();
        for before_s in [1.0, 1.5, 2.0, 2.5, 3.0, 4.0] {
            for after_s in [0.5, 1.5, 3.0, 4.5] {
                for _ in 0..8 {
                    flights += 1;
                    let hole = (opened_s - before_s, opened_s + after_s);
                    let rows = (97 * flights..).zip(&track);
                    let noisy = log(rows.map(|(k, (t, h))| (*t, h + noise(k, 1.0))));
                    let read = readings::read(&without(&noisy, &[hole]));
                    let opening = read.main_descent.value().and_then(|leg| leg.opening);
                    let time = opening.map(|opening| (opening.time_s, opening.bound_s));
                    let what = format!("{hole:?}: {opening:?}");
                    given += u32::from(holds(&what, time, time.is_none(), opened_s));
                }
            }
        }
    }
    println!("{given} of {flights} openings in a noisy log's gap given");
    assert!(given > 40, "{given}");
}

/// A pad sampled every 3 s by a noisy barometer, its last slow sample and the first fast ones lost: 6 s with none, no
/// gap on that pad. Liftoff read a sample before by noise, and its bound stopped short.
#[test]
fn a_liftoff_read_early_on_a_slow_pad_reaches_across_a_lost_sample() {
    let rocket = Rocket {
        burns: &[(0.0, 1.4, 90.0)],
        terminal_m_s: 75.0,
        drogue_m_s: 20.0,
        main_m_s: 6.0,
        main_m: 100.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    // Four samples of it past the log's first three, which no reading rests on (#1103).
    let pad = (0..7).rev().map(|k| 4.63 - 3.0 * f64::from(k));
    let climb = (0..2_400).map(|k| 10.48 + 0.05 * f64::from(k));
    let track: Vec<(f64, f64)> = pad.chain(climb).map(|t| (t, flown.at(t))).collect();
    let mut early = 0;
    for turn in 0..60 {
        let rows = (97 * turn..).zip(&track);
        let read = readings::read(&log(rows.map(|(k, (t, h))| (*t, h + noise(k, 2.5)))));
        let liftoff = read.liftoff.value().map(|read| (read.time_s, read.bound_s));
        let what = format!("turn {turn}: {:?}", read.liftoff);
        assert!(holds(&what, liftoff, false, LIFTOFF_S));
        early += usize::from(liftoff.is_some_and(|(time_s, _)| time_s < 4.0));
    }
    println!("{early} of 60 liftoffs read a slow sample early");
    assert!(early > 0, "{early}");
}

/// A pulse on the pad that takes it far down for a second or two, on a flight that comes down fast to its main: the pad's reach is as
/// deep as the pulse, and a landing marked that high read seconds early, on a bound at the drogue's rate.
#[test]
fn a_deep_dip_on_the_pad_times_no_landing_by_its_depth() {
    let flown = Rocket {
        burns: &[(0.0, 1.5, 98.07)],
        terminal_m_s: 1_000.0,
        drogue_m_s: 25.0,
        main_m_s: 5.0,
        main_m: 150.0,
        ground_m: 0.0,
    }
    .flown();
    let mut timed = 0;
    for dip_m in [0.0, 30.0, 100.0, 300.0] {
        for (from_s, to_s) in [(3.0, 4.5), (5.0, 6.0)] {
            let dipped = |t: f64| {
                flown.at(t)
                    - if (from_s..to_s).contains(&t) {
                        dip_m
                    } else {
                        0.0
                    }
            };
            let times = (0..4_000)
                .map(|k| 0.1 * f64::from(k))
                .take_while(|t| *t < flown.landing_s + 20.0);
            let read = readings::read(&log(times.map(|t| (t, dipped(t))))).landing;
            let Some(landing) = read.value() else {
                continue;
            };
            timed += 1;
            assert!(
                (landing.time_s - flown.landing_s).abs() <= landing.bound_s,
                "{dip_m} m from {from_s} s: {} {landing:?}",
                flown.landing_s
            );
        }
    }
    assert!(timed > 2, "{timed}");
}

/// The same pad of two slow samples alone: they may both be bad, so liftoff isn't read, but the smoother still starts
/// from them. Its liftoff reaches across the lost sample too. And with samples lost by liftoff on a fast log, where the
/// clock may have jumped, it starts from none.
#[test]
fn a_smoother_started_from_two_slow_samples_reaches_across_a_lost_one() {
    let rocket = Rocket {
        burns: &[(0.0, 1.4, 90.0)],
        terminal_m_s: 75.0,
        drogue_m_s: 20.0,
        main_m_s: 6.0,
        main_m: 100.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let climb = |from_s: f64| (0..2_400).map(move |k| from_s + 0.05 * f64::from(k));
    let made = |times: Vec<f64>, turn: u32, noise_m: f64| {
        let rows = (97 * turn..).zip(times);
        log(rows.map(|(k, t)| (t, flown.at(t) + noise(k, noise_m))))
    };
    let mut early = 0;
    for turn in [0, 32, 52] {
        let log = made(
            [1.63, 4.63].into_iter().chain(climb(10.48)).collect(),
            turn,
            2.5,
        );
        let read = readings::read(&log).liftoff;
        assert_eq!(read.reason(), Some(readings::Reason::ShortPad), "{read:?}");
        let liftoff = smoother::smooth(&log).unwrap().liftoff;
        assert!(
            (liftoff.time_s - LIFTOFF_S).abs() <= liftoff.bound_s,
            "{turn}: {liftoff:?}"
        );
        early += u32::from(liftoff.time_s < 4.0);
    }
    assert!(early > 0, "{early}");
    // Three slow pad samples, unevenly spaced, and one every 2 s in the climb: the second reads above the allowance, so
    // liftoff reads at the first. The rocket had left the pad by the fourth, so the liftoff reaches there.
    let mut early = 0;
    for (pad, next_s) in [
        ([(-10.73, -0.97), (-6.0, 2.31), (-1.1, 1.73)], 2.11),
        ([(-11.21, -2.06), (-6.27, 2.37), (-1.41, 1.97)], 2.52),
        ([(-9.65, -1.65), (-5.64, 2.32), (-1.03, 1.49)], 2.06),
        ([(-12.43, -1.23), (-7.76, 2.32), (-1.17, 2.02)], 2.52),
    ] {
        let pad = pad.map(|(t, h)| (LIFTOFF_S + t, h));
        let up = (0..40).map(|k| LIFTOFF_S + next_s + 2.0 * f64::from(k));
        let uneven = log(pad.into_iter().chain(up.map(|t| (t, flown.at(t)))));
        let read = readings::read(&uneven).liftoff;
        assert_eq!(read.reason(), Some(readings::Reason::ShortPad), "{read:?}");
        let liftoff = smoother::smooth(&uneven).unwrap().liftoff;
        let off_s = LIFTOFF_S - liftoff.time_s;
        assert!(off_s.abs() <= liftoff.bound_s, "{next_s}: {liftoff:?}");
        early += u32::from(off_s > 8.8);
        // With the fourth sample lost, its row blank, the liftoff reaches to the fifth.
        let up = (0..40).map(|k| LIFTOFF_S + next_s + 2.0 * f64::from(k));
        let blank = (LIFTOFF_S - 0.1, f64::NAN);
        let uneven = log(pad
            .into_iter()
            .chain([blank])
            .chain(up.map(|t| (t, flown.at(t)))));
        let liftoff = smoother::smooth(&uneven).unwrap().liftoff;
        let off_s = LIFTOFF_S - liftoff.time_s;
        assert!(
            off_s.abs() <= liftoff.bound_s,
            "{next_s}, blank: {liftoff:?}"
        );
    }
    assert!(early > 0, "{early}");
    let lost = made(
        [9.85, 9.9, 9.95].into_iter().chain(climb(12.95)).collect(),
        0,
        0.2,
    );
    let read = readings::read(&lost).liftoff;
    assert_eq!(read.reason(), Some(readings::Reason::TrackGap), "{read:?}");
    let withheld = smoother::smooth(&lost).unwrap_err();
    assert_eq!(withheld.reason, smoother::Reason::NoLiftoff);
}

/// Gaps close together just before touchdown leave stretches under half a second between them, over which
/// a noisy barometer's slope is mostly noise. No rate near the ground is read off them.
#[test]
fn short_stretches_before_touchdown_give_no_rate() {
    let rocket = Rocket {
        burns: &[(0.0, 1.5, 90.0)],
        terminal_m_s: 150.0,
        drogue_m_s: 9.5,
        main_m_s: 5.5,
        main_m: 220.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let main = rocket.main_m / (flown.landing_s - flown.opened_s.unwrap());
    let whole = flown.log(0.05, 230.0, (0.0, 0.0), 1.0, |k, _| noise(k, 1.4));
    whole_main_holds(&whole, main);
    let mut given = 0;
    for place in 0..40 {
        for stretch_s in [0.3, 0.4, 0.45] {
            let mut from_s = flown.landing_s - 8.0 + 0.1 * f64::from(place);
            let holes = [2.5, 0.8, 1.6, 0.7, 1.1].map(|length_s| {
                let hole = (from_s, from_s + length_s);
                from_s = hole.1 + stretch_s;
                hole
            });
            let read = readings::read(&without(&whole, &holes));
            let what = format!("{stretch_s} s between, {holes:?}: {:?}", read.main_descent);
            let leg = read.main_descent.value();
            let leg = leg.map(|leg| (leg.rate_m_s, leg.bound_m_s));
            given += usize::from(holds(&what, leg, for_a_gap(&read.main_descent), main));
        }
    }
    println!("{given} of 120 legs given");
}

/// A bad sample just before a gap of 1.2 s that liftoff falls in: the median there reaches across the gap,
/// and reads the pad's last samples in the climb. Liftoff is then read a few samples before the gap, and
/// may lie anywhere in it all the same.
#[test]
fn a_liftoff_read_just_before_a_short_gap_reaches_across_it() {
    let rocket = Rocket {
        burns: &[(0.0, 1.4, 84.0)],
        terminal_m_s: 66.0,
        drogue_m_s: 15.0,
        main_m_s: 7.0,
        main_m: 110.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let (mut before, mut outside) = (0, 0);
    for from in 0..22 {
        for bad in 0..4 {
            let hole = (LIFTOFF_S - 1.12 + 0.05 * f64::from(from), 0.0);
            let hole = (hole.0, hole.0 + 1.2);
            let bad_s = hole.0 - 0.05 * f64::from(bad);
            let moved = |k: u32, t: f64| {
                let bad = (bad_s - 0.05 < t && t <= bad_s).then_some(2.6);
                bad.unwrap_or_else(|| if t < LIFTOFF_S { noise(k, 0.4) } else { 0.0 })
            };
            let read = readings::read(&flown.log(0.05, 130.0, hole, 1.0, moved));
            let liftoff = read.liftoff.value().unwrap();
            let what = format!("{hole:?}, bad at {bad_s:.2} s: {liftoff:?}");
            let interval = liftoff.interval_s.unwrap();
            assert!(
                (liftoff.time_s - LIFTOFF_S).abs() <= liftoff.bound_s,
                "{what}"
            );
            let inside = interval.low <= LIFTOFF_S && LIFTOFF_S <= interval.high;
            outside += usize::from(!inside);
            if liftoff.time_s < hole.0 - 0.06 {
                assert!(inside, "{what}");
                before += 1;
            }
        }
    }
    println!("{before} of 88 read samples before the gap, {outside} outside their interval");
    assert!(before > 5 && outside < 9, "{before}, {outside}");
}

/// Two motors, the second still burning as a gap opens that runs on past the top: the first's speed,
/// though it falls off before the second lights, isn't the top speed.
#[test]
fn a_second_motor_burning_into_a_gap_withholds_the_top_speed() {
    let rocket = Rocket {
        burns: &[(0.0, 1.5, 77.0), (2.3, 3.9, 92.0)],
        terminal_m_s: 41.0,
        drogue_m_s: 15.0,
        main_m_s: 6.0,
        main_m: 100.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let whole = readings::read(&flown.log(0.1, 130.0, (0.0, 0.0), 1.0, |_, _| 0.0));
    let top = whole.max_speed.value().unwrap();
    assert!(
        (top.speed_m_s - flown.top_speed_m_s).abs() <= top.bound_m_s,
        "{top:?}"
    );
    let mut given = 0;
    for from in 0..20 {
        for length_s in [1.0, 3.0, 5.0, 6.9, 8.0] {
            let from_s = LIFTOFF_S + 2.65 + 0.1 * f64::from(from);
            let hole = (from_s, from_s + length_s);
            let read = readings::read(&flown.log(0.1, 130.0, hole, 1.0, |_, _| 0.0));
            let what = format!("{hole:?}: {:?}", read.max_speed);
            let top = read
                .max_speed
                .value()
                .map(|top| (top.speed_m_s, top.bound_m_s));
            let gap = for_a_gap(&read.max_speed);
            given += usize::from(holds(&what, top, gap, flown.top_speed_m_s));
        }
    }
    println!("{given} of 100 given");
}
/// The same with the heights over the top lost, or a spike by it as a charge's: the apogee is withheld, and burnout's
/// time after liftoff, off the top speed or the accelerometer, still holds no jump.
#[test]
fn a_clock_that_jumps_below_a_withheld_top_gives_no_time_after_liftoff_past_its_bounds() {
    let (mut given, mut refused) = (0, 0);
    for jump_s in [0.0, 1.2, 1.9, 3.0, 20.0] {
        for at_s in [10.62, 11.02, 11.52, 13.42, 16.02] {
            let on = |t: f64| if t < at_s { t } else { t + jump_s };
            for (lost, with_one) in [(true, false), (true, true), (false, false), (false, true)] {
                let near = |t: f64| t - apogee_s();
                let heights = log(rows(130.0, flight)
                    .filter(|(t, _)| !lost || near(*t).abs() > 6.0)
                    .map(|(t, h)| {
                        let charge = !lost && (0.4..0.8).contains(&near(t));
                        (on(t), if charge { h + 400.0 } else { h })
                    }));
                let read = readings::read(&if with_one {
                    with_accelerometer(heights, 0.02, (at_s, jump_s))
                } else {
                    heights
                });
                let what = format!("{jump_s} s on at {at_s:.2} s, lost {lost}, {with_one}");
                assert!(read.apogee.value().is_none(), "{what}: {:?}", read.apogee);
                let Some((liftoff, burnout)) = read.liftoff.value().zip(read.burnout.value())
                else {
                    continue;
                };
                let Some(after_s) = burnout.time_after_liftoff_s else {
                    refused += 1;
                    continue;
                };
                given += 1;
                let bound_s = burnout.bound_s + liftoff.bound_s;
                let true_s = BURNOUT_S - LIFTOFF_S;
                // A floor says only that the thrust ended no sooner.
                let soon = burnout.is_floor || after_s + bound_s >= true_s;
                assert!(after_s - bound_s <= true_s && soon, "{what}: {burnout:?}");
            }
        }
    }
    println!("{given} burnouts below a withheld top given, {refused} refused");
    assert!(given > 10 && refused > 5, "{given}, {refused}");
}

/// `log` with an accelerometer on its clock, gravity taken out as its format says: the thrust and then a
/// drag that falls off with the speed. Its clock is on by `jump_s` from `at_s`, as the heights' is.
fn with_accelerometer(mut log: FlightLog, every_s: f64, (at_s, jump_s): (f64, f64)) -> FlightLog {
    let (time_s, values) = (0..)
        .map(|k| f64::from(k) * every_s)
        .take_while(|t| *t < 60.0)
        .map(|t| {
            let value = if t < LIFTOFF_S {
                0.0
            } else if t < BURNOUT_S {
                80.0
            } else if t < apogee_s() {
                let slowed = 1.0 - (t - BURNOUT_S) / (apogee_s() - BURNOUT_S);
                -G - 15.0 * slowed * slowed
            } else {
                0.0
            };
            (if t < at_s { t } else { t + jump_s }, value)
        })
        .unzip();
    log.format = LogFormat::Marsa;
    let channel = Channel::new("acceleration", Quantity::Acceleration, time_s, values);
    log.channels.push(channel);
    log
}

/// A clock that jumps on in the climb, by 0.6 s or by 10, at 50 samples a second or at 2: a time after
/// liftoff stands within the two times' bounds, or isn't given.
#[test]
fn a_clock_that_jumps_in_the_climb_gives_no_time_after_liftoff_past_its_bounds() {
    let mut refused = [0, 0];
    for every_s in [0.02, 0.05, 0.5] {
        for jump_s in [0.6, 1.2, 1.9, 3.0, 10.0] {
            for place in 0..14 {
                let at_s = 10.45 + 1.27 * f64::from(place);
                let heights = lost_at(every_s, flight, (0.0, 0.0), false);
                let on = |t: f64| if t < at_s { t } else { t + jump_s };
                let heights = FlightLog {
                    time_s: heights.time_s.iter().map(|t| on(*t)).collect(),
                    ..heights
                };
                let read = readings::read(&with_accelerometer(heights, 0.02, (at_s, jump_s)));
                let what = format!("{jump_s} s on at {at_s:.2} s, every {every_s} s");
                let Some(liftoff) = read.liftoff.value() else {
                    continue;
                };
                let apogee = read.apogee.value();
                let burnout = read.burnout.value().filter(|burnout| !burnout.is_floor);
                let times = [
                    apogee.map(|a| (a.time_after_liftoff_s, a.time_bound_s, apogee_s())),
                    burnout.map(|b| (b.time_after_liftoff_s, b.bound_s, BURNOUT_S)),
                ];
                for (time, refused) in times.into_iter().zip(&mut refused) {
                    match time {
                        Some((Some(after_s), bound_s, true_s)) => {
                            let bound_s = bound_s + liftoff.bound_s;
                            holds(&what, Some((after_s, bound_s)), true, true_s - LIFTOFF_S);
                        }
                        Some((None, ..)) => *refused += 1,
                        None => {}
                    }
                }
            }
        }
    }
    assert!(refused.iter().all(|refused| *refused > 5), "{refused:?}");
    // Samples lost on a clock that ran on leave both times.
    for hole in [(12.6, 13.4), (14.0, 19.0), (22.0, 25.0), (10.8, 11.5)] {
        let log = with_accelerometer(lost(flight, hole, false), 0.02, (0.0, 0.0));
        let read = readings::read(&log);
        assert!(
            read.apogee.value().unwrap().time_after_liftoff_s.is_some(),
            "{hole:?}"
        );
        assert!(
            read.burnout.value().unwrap().time_after_liftoff_s.is_some(),
            "{hole:?}"
        );
    }
}

/// Samples lost, or a clock that jumps, about liftoff and about landing: the 90% intervals on liftoff,
/// landing and the flight time hold the truth wherever they are given. Their shares are of a bound with no
/// gap, and taken of one with a gap in it they moved whole past the truth.
#[test]
fn an_interval_beside_a_gap_holds_the_truth() {
    let descent_m_s = 10.0;
    let landed_s = 10.0 + G + 0.5 * descent_m_s / G;
    let flight = low_flight(descent_m_s);
    let mut given = [0, 0, 0];
    let mut check = |what: &str, read: &Readings, [left_s, landed_s, flight_s]: [f64; 3]| {
        let intervals: [Option<Interval>; 3] = [
            read.liftoff.value().map(|l| l.interval_s.unwrap()),
            read.landing.value().map(|l| l.interval_s.unwrap()),
            read.flight_time.value().map(|f| f.interval_s.unwrap()),
        ];
        let names = ["liftoff", "landing", "the flight time"];
        for (k, truth) in [left_s, landed_s, flight_s].into_iter().enumerate() {
            let Some(interval) = intervals[k] else {
                continue;
            };
            assert!(
                interval.low <= truth && truth <= interval.high,
                "{what}: {} {interval:?}, true {truth:.2}",
                names[k]
            );
            given[k] += 1;
        }
    };
    let whole = readings::read(&lost(&flight, (0.0, 0.0), false));
    check("no gap", &whole, [5.0, landed_s, landed_s - 5.0]);
    for length_s in [0.55, 1.0, 1.5, 1.98] {
        for place in 0..45 {
            let ends = [5.0, landed_s].map(|event_s| event_s - 1.2 + 0.1 * f64::from(place) + 0.02);
            for end_s in ends {
                let hole = (end_s - length_s, end_s);
                let read = readings::read(&lost(&flight, hole, false));
                let truth = [5.0, landed_s, landed_s - 5.0];
                check(&format!("{hole:?} lost"), &read, truth);
                let on = |t: f64| if t < end_s { t } else { t + length_s };
                let read = readings::read(&log(rows(130.0, &flight).map(|(t, h)| (on(t), h))));
                let truth = [on(5.0), on(landed_s), landed_s - 5.0];
                check(&format!("{length_s} s on at {end_s:.2} s"), &read, truth);
            }
        }
    }
    println!("{given:?} given");
    assert!(given.iter().all(|given| *given > 400), "{given:?}");
}

/// The main's opening beside a gap, the same: samples lost or a clock that jumps, before it, over it and
/// after it.
#[test]
fn an_openings_interval_beside_a_gap_holds_the_truth() {
    let opened_s = apogee_s() + main_after_s();
    let mut given = 0;
    for length_s in [0.55, 1.0, 1.98, 3.0, 5.0] {
        for place in 0..40 {
            let end_s = opened_s - 1.5 + 0.2 * f64::from(place) + 0.02;
            let on = |t: f64| if t < end_s { t } else { t + length_s };
            for (what, read, truth) in [
                (
                    "lost",
                    readings::read(&lost(flight, (end_s - length_s, end_s), false)),
                    opened_s,
                ),
                (
                    "on",
                    readings::read(&log(rows(130.0, flight).map(|(t, h)| (on(t), h)))),
                    on(opened_s),
                ),
            ] {
                let Some(opening) = read.main_descent.value().and_then(|main| main.opening) else {
                    continue;
                };
                let interval = opening.interval_s.unwrap();
                assert!(
                    interval.low <= truth && truth <= interval.high,
                    "{length_s} s {what} to {end_s:.2} s: {opening:?}, true {truth:.2}"
                );
                given += 1;
            }
        }
    }
    println!("{given} given");
    assert!(given > 250, "{given}");
}

/// `flight` at one sample every `every_s`, its heights to the nearest `step_m` where that is over zero. A Pnut
/// writes whole feet, and its log says so. A coarser one is a table's, whose step is read off its heights.
fn stepped(every_s: f64, step_m: f64, flight: impl Fn(f64) -> f64) -> FlightLog {
    stepped_to(260.0, every_s, step_m, flight)
}

/// [`stepped`], for `ends_s`.
fn stepped_to(ends_s: f64, every_s: f64, step_m: f64, flight: impl Fn(f64) -> f64) -> FlightLog {
    let round = |h: f64| {
        if step_m > 0.0 {
            (h / step_m).round() * step_m
        } else {
            h
        }
    };
    let mut log = log((0..)
        .map(|k| f64::from(k) * every_s)
        .take_while(|t| *t < ends_s)
        .map(|t| (t, round(flight(t)))));
    if step_m > 0.3048 {
        log.format = LogFormat::GenericTable;
    }
    log
}

/// [`boosted`] at 80 m/s² for `burn_s`.
fn thrown(burn_s: f64, descent: f64) -> (impl Fn(f64) -> f64, f64, f64) {
    boosted(80.0, burn_s, descent)
}

/// Off the pad at 10 s at `accel` m/s² for `burn_s`, a coast without drag, then a fall from rest that a canopy holds
/// to `descent` m/s: the height at a time, and the top's height and time, each in closed form.
fn boosted(accel: f64, burn_s: f64, descent: f64) -> (impl Fn(f64) -> f64, f64, f64) {
    let (burnt_m, speed) = (0.5 * accel * burn_s * burn_s, accel * burn_s);
    let (top_m, top_s) = (
        burnt_m + speed * speed / (2.0 * G),
        10.0 + burn_s + speed / G,
    );
    let height = move |t: f64| {
        if t < 10.0 {
            0.0
        } else if t < 10.0 + burn_s {
            0.5 * accel * (t - 10.0).powi(2)
        } else if t < top_s {
            top_m - 0.5 * G * (top_s - t).powi(2)
        } else {
            (top_m - fallen(t - top_s, descent)).max(0.0)
        }
    };
    (height, top_m, top_s)
}

/// Holds a log's apogee to the truth as [`within_bound`] does, and a whole one under its interval's end too.
/// Returns whether it was read whole.
fn never_low(what: &str, log: &FlightLog, truth_m: f64) -> bool {
    let Some(high_m) = within_bound(what, log, truth_m) else {
        return false;
    };
    assert!(truth_m <= high_m, "{what}: {truth_m:.1} over {high_m:.1}");
    true
}

/// Holds a log's apogee, the reading's and the smoother's, to the truth. A whole one is within its bound, a floor
/// states no interval, and one withheld takes the landing with it. Returns the end of a whole one's interval.
fn within_bound(what: &str, log: &FlightLog, truth_m: f64) -> Option<f64> {
    let read = readings::read(log);
    let smoothed = smoother::smooth(log);
    let Some(apogee) = read.apogee.value() else {
        assert!(!for_a_gap(&read.apogee) || smoothed.is_err(), "{what}");
        assert!(read.landing.value().is_none(), "{what}: {:?}", read.landing);
        return None;
    };
    if apogee.is_floor {
        assert!(apogee.height_interval_m.is_none(), "{what}: {apogee:?}");
        assert!(
            truth_m >= apogee.height_m - apogee.bound_m,
            "{what}: {apogee:?}"
        );
        assert!(smoothed.is_ok_and(|s| s.apogee_is_floor), "{what}");
        return None;
    }
    assert!(
        (apogee.height_m - truth_m).abs() <= apogee.bound_m,
        "{what}: {truth_m:.1} of {apogee:?}"
    );
    if let Ok(smoothed) = smoothed {
        let top = smoothed.at(smoothed.apogee_time_s);
        let smoothed_m = top.map_or(f64::NAN, |state| state.height_m);
        assert!(
            (smoothed_m - truth_m).abs() <= apogee.bound_m,
            "{what}: {smoothed_m:.1} of {truth_m:.1}, {apogee:?}"
        );
    }
    Some(apogee.height_interval_m.map_or(f64::NAN, |i| i.high))
}

/// Holds the climb's other readings to the truth: the top speed and liftoff's time are within their bounds, or
/// aren't given. Returns whether the top speed was.
fn climb_holds(what: &str, read: &Readings, truth_m_s: f64, lifts_s: f64) -> bool {
    if let Some(liftoff) = read.liftoff.value() {
        assert!(
            (liftoff.time_s - lifts_s).abs() <= liftoff.bound_s,
            "{what}: {liftoff:?}"
        );
    }
    let speed = read.max_speed.value();
    if let Some(speed) = speed {
        assert!(
            (speed.speed_m_s - truth_m_s).abs() <= speed.bound_m_s,
            "{what}: {truth_m_s:.1} of {speed:?}"
        );
    }
    speed.is_some()
}

/// A barometer whose range ends below the top holds one height through it: at 185 m under a 1,465 m top, for
/// 16 s. That read as a whole apogee, 1,280 m within 96, with an interval, and the drogue at 17.4 m/s of 20.
/// The truth is the flight's own closed form. A coast from the stop to the top, `d` higher, and a fall back
/// from rest take at least `√(2d/g)` each, so the heights can't be a flight's.
#[test]
fn a_sensor_stuck_through_the_top_never_reads_a_low_apogee() {
    let mut given = 0;
    for under_m in [2.0, 5.0, 10.0, 20.0, 40.0, 70.0, 100.0, 185.0, 400.0, 800.0] {
        for (every_s, step_m) in [
            (0.05, 0.0),
            (0.05, 0.3048),
            (0.2, 0.3048),
            (0.1, 1.0),
            (1.0, 0.1),
        ] {
            // As stuck as a part goes: at its stop, or a little off it and back as it warms.
            for wander_m in [0.0, 0.8] {
                let what =
                    format!("{under_m} m under, every {every_s} s, to {step_m} m, {wander_m}");
                let stop_m = apogee_m() - under_m;
                let log = stepped(every_s, step_m, |t| {
                    let wander = 0.5 * wander_m * (0.7 * t).sin();
                    flight(t).min(stop_m + wander)
                });
                let whole = never_low(&what, &log, apogee_m());
                let read = readings::read(&log);
                if whole {
                    given += 1;
                    let apogee = read.apogee.value().unwrap();
                    assert!(
                        (apogee.time_s - apogee_s()).abs() <= apogee.time_bound_s,
                        "{what}: {apogee:?}"
                    );
                    if let Some(landing) = read.landing.value() {
                        let truth = apogee_m() / (landing_s() - apogee_s());
                        assert!(
                            landing.mean_descent_rate_m_s + landing.mean_descent_rate_bound_m_s
                                > truth,
                            "{what}: {landing:?}"
                        );
                    }
                } else {
                    assert!(under_m > 10.0, "{what}: {:?}", read.apogee);
                    // A value that creeps up in the stay loses too little before its top for a coast, which
                    // withholds the lot.
                    if !withheld_as(&read.apogee, "SlowerThanFreeCoast") {
                        assert!(for_a_gap(&read.apogee), "{what}: {:?}", read.apogee);
                        assert!(for_a_gap(&read.drogue_descent), "{what}");
                        assert!(
                            read.max_speed.value().is_some() || every_s > 0.125,
                            "{what}"
                        );
                    }
                }
                assert!(!whole || under_m <= 100.0, "{what}: {:?}", read.apogee);
            }
        }
    }
    println!("{given} of 100 apogees given");
}

/// A barometer left on the pad reads the weather, and its level drifts by tens of meters. That is no sensor stuck in the climb:
/// the apogee is given, and holds the truth. One that does stick, after the same drift, is still told.
#[test]
fn a_pad_that_drifts_for_long_hides_no_apogee() {
    let (accel, burn_s, liftoff_s) = (98.07, 1.5, 3000.0);
    let burnt_m_s = accel * burn_s;
    let burnt_m = 0.5 * accel * burn_s * burn_s;
    let top_m = burnt_m + burnt_m_s * burnt_m_s / (2.0 * G);
    let top_s = liftoff_s + burn_s + burnt_m_s / G;
    let flown = |t: f64| {
        if t < liftoff_s {
            0.0
        } else if t < liftoff_s + burn_s {
            0.5 * accel * (t - liftoff_s).powi(2)
        } else if t < top_s {
            top_m - 0.5 * G * (top_s - t).powi(2)
        } else {
            (top_m - fallen(t - top_s, 15.0)).max(0.0)
        }
    };
    // Evenly, or by a sixth in the first tenth, then level for a while.
    let even = |share: f64| share;
    let soon = |share: f64| f64::max(share.min(0.1) / 0.6, (share - 0.4) / 0.6);
    let drifts: [fn(f64) -> f64; 2] = [even, soon];
    for (drifts_m, by) in [-30.0, -14.0, -5.0, 5.0, 9.0, 14.0, 20.0, 30.0]
        .into_iter()
        .flat_map(|drifts_m| drifts.map(|by| (drifts_m, by)))
    {
        for step_m in [0.0, 0.3048] {
            let drift = |t: f64| drifts_m * by((t / liftoff_s).min(1.0));
            let log = stepped_to(liftoff_s + 250.0, 0.1, step_m, |t| flown(t) + drift(t));
            let what = format!("drifts {drifts_m} m, half way {}, to {step_m} m", by(0.5));
            let read = readings::read(&log);
            let apogee = read.apogee.value().unwrap_or_else(|| {
                panic!("{what}: {:?}", read.apogee);
            });
            assert!(!apogee.is_floor, "{what}: {apogee:?}");
            assert!(
                (apogee.height_m - top_m).abs() <= apogee.bound_m,
                "{what}: {apogee:?}"
            );
            // Stuck above the pad's allowance from the climb to 2 s before the top, then catching up, or right again after it.
            for stuck_m in [8.0, 20.0, 60.0, 500.0] {
                for catches_up_m_s in [60.0, 200.0, f64::INFINITY] {
                    let log = stepped_to(liftoff_s + 250.0, 0.1, step_m, |t| {
                        let height_m = flown(t).min(stuck_m);
                        let read_m = if catches_up_m_s.is_finite() {
                            stuck_m + catches_up_m_s * (t - top_s + 2.0).max(0.0)
                        } else if t < top_s + 5.0 {
                            stuck_m
                        } else {
                            f64::INFINITY
                        };
                        (if t < liftoff_s + burn_s {
                            height_m
                        } else {
                            flown(t).min(read_m)
                        }) + drift(t)
                    });
                    let read = readings::read(&log);
                    if let Some(apogee) = read.apogee.value().filter(|a| !a.is_floor) {
                        assert!(
                            (apogee.height_m - top_m).abs() <= apogee.bound_m,
                            "{what}, stuck at {stuck_m} m, then {catches_up_m_s} m/s: {apogee:?}"
                        );
                    }
                }
            }
        }
    }
}

/// A pad's level that jumps up or down long before the flight, as the rocket is carried about or its bay opened, is followed on
/// from there: up, where the track goes on from the new level for over 20 minutes. So its rest above where it began hides no apogee here.
#[test]
fn a_pad_that_jumps_long_before_the_flight_hides_no_apogee() {
    let (accel, burn_s, liftoff_s) = (98.07, 1.5, 3000.0);
    let burnt_m_s = accel * burn_s;
    let burnt_m = 0.5 * accel * burn_s * burn_s;
    let top_m = burnt_m + burnt_m_s * burnt_m_s / (2.0 * G);
    let top_s = liftoff_s + burn_s + burnt_m_s / G;
    let flown = |t: f64| {
        if t < liftoff_s {
            0.0
        } else if t < liftoff_s + burn_s {
            0.5 * accel * (t - liftoff_s).powi(2)
        } else if t < top_s {
            top_m - 0.5 * G * (top_s - t).powi(2)
        } else {
            (top_m - fallen(t - top_s, 15.0)).max(0.0)
        }
    };
    for jump_m in [-12.0, -8.0, -5.0, -2.5, 2.5, 5.0, 8.0, 12.0] {
        // Down by 6 m in the first 20 minutes, then the jump, then up to 14 m over where it began.
        let pad = |t: f64| {
            if t < 1200.0 {
                -6.0 * t / 1200.0
            } else {
                let from_m = -6.0 + jump_m;
                from_m + (14.0 - from_m) * ((t - 1200.0) / 1200.0).min(1.0)
            }
        };
        let log = stepped_to(liftoff_s + 250.0, 0.1, 0.3048, |t| flown(t) + pad(t));
        let read = readings::read(&log);
        let apogee = read.apogee.value().unwrap_or_else(|| {
            panic!("jumps {jump_m} m: {:?}", read.apogee);
        });
        assert!(
            !apogee.is_floor && (apogee.height_m - top_m).abs() <= apogee.bound_m,
            "jumps {jump_m} m: {apogee:?}"
        );
    }
}

/// A flight with no drag, at one acceleration for the burn and at `down_m_s` once a fall reaches it: its top, m and s after
/// liftoff, and its height by the time since.
fn dragless(accel: f64, burn_s: f64, down_m_s: f64) -> (f64, f64, impl Fn(f64) -> f64 + Copy) {
    let burnt_m_s = accel * burn_s;
    let burnt_m = 0.5 * accel * burn_s * burn_s;
    let top_m = burnt_m + burnt_m_s * burnt_m_s / (2.0 * G);
    let top_s = burn_s + burnt_m_s / G;
    let flown = move |t: f64| {
        if t < 0.0 {
            0.0
        } else if t < burn_s {
            0.5 * accel * t * t
        } else if t < top_s {
            top_m - 0.5 * G * (top_s - t).powi(2)
        } else {
            (top_m - fallen(t - top_s, down_m_s)).max(0.0)
        }
    };
    (top_m, top_s, flown)
}

/// Two stops with a dip in them give no top speed of the sensor's: what it reads as it jumps on, or back up from the dip. And one
/// that lets go twice before the top is still asked whether it had caught up.
#[test]
fn a_dip_in_a_stop_gives_no_speed_of_the_sensors() {
    let (_, _, flown) = dragless(80.0, 2.0, 15.0);
    let burnt_m_s = 160.0;
    for (stuck_m, dips_m, dips_at_s, dips_s, lets_go_s) in
        [(500.0, 8.0, 7.29, 0.2, 8.29), (300.0, 20.0, 5.89, 0.5, 6.9)]
    {
        let log = stepped_to(250.0, 0.05, 0.0, |t| {
            let flight_s = t - 15.0;
            let dips = flight_s >= dips_at_s && flight_s < dips_at_s + dips_s;
            let level_m = if dips { stuck_m - dips_m } else { stuck_m };
            flown(flight_s).min(level_m + 200.0 * (flight_s - lets_go_s).max(0.0))
        });
        let top = readings::read(&log).max_speed;
        if let Some(top) = top.value() {
            assert!(
                (top.speed_m_s - burnt_m_s).abs() <= top.bound_m_s,
                "stuck at {stuck_m} m: {top:?}"
            );
        }
    }
    let (top_m, _, flown) = dragless(36.9, 2.23, 16.9);
    let log = stepped_to(200.0, 0.2, 0.0, |t| {
        let flight_s = t - 80.0;
        let first_m = (322.0 + 65.4 * (flight_s - 7.82).max(0.0)).min(364.2);
        let dips_m = if (9.3..10.09).contains(&flight_s) {
            16.4
        } else {
            0.0
        };
        flown(flight_s).min(first_m - dips_m + 12.5 * (flight_s - 11.48).max(0.0))
    });
    if let Some(apogee) = readings::read(&log).apogee.value() {
        assert!(
            (apogee.height_m - top_m).abs() <= apogee.bound_m,
            "{apogee:?}"
        );
    }
}

/// A stop that a longer one holds hides none of it. This sensor sticks twice. It creeps up in the first stop, so that one is
/// found from two heights, and jumps on from it faster than the rocket ever climbed.
#[test]
fn a_stop_found_twice_gives_no_speed_of_the_sensors() {
    let (_, _, flown) = dragless(80.0, 2.0, 15.0);
    for (lets_go_s, late_s) in [(9.3, 2.0), (9.3, 3.0), (8.8, 3.0)] {
        let log = stepped_to(165.0, 0.05, 0.0, |t| {
            let flight_s = t - 15.0;
            let crept_m = if flight_s > 7.3 { 701.5 } else { 700.0 };
            let first_m = crept_m + 200.0 * (flight_s - lets_go_s).max(0.0);
            let last_m = 1400.0 + 40.0 * (flight_s - 14.5 - late_s).max(0.0);
            flown(flight_s).min(first_m).min(last_m)
        });
        let top = readings::read(&log).max_speed;
        if let Some(top) = top.value() {
            assert!(
                (top.speed_m_s - 160.0).abs() <= top.bound_m_s,
                "lets go at {lets_go_s} s, then {late_s} s late: {top:?}"
            );
        }
    }
}

/// A fall beside a stop counts against the top speed. Without that, this sensor's readings pass for the rocket's speed.
#[test]
fn a_fall_beside_a_stop_gives_no_speed_of_the_sensors() {
    let (_, _, flown) = dragless(22.5, 4.23, 10.4);
    let burnt_m_s = 22.5 * 4.23;
    let log = stepped_to(175.0, 0.01, 0.0, |t| {
        let flight_s = t - 80.0;
        let first_m = (210.0 + 70.0 * (flight_s - 7.25).max(0.0)).min(442.0);
        let dips_m = if (6.22..6.65).contains(&flight_s) {
            32.0
        } else if (7.31..8.21).contains(&flight_s) {
            29.0
        } else {
            0.0
        };
        flown(flight_s).min(first_m + 12.0 * (flight_s - 12.2).max(0.0) - dips_m)
    });
    if let Some(top) = readings::read(&log).max_speed.value() {
        assert!(
            (top.speed_m_s - burnt_m_s).abs() <= top.bound_m_s,
            "{top:?}"
        );
    }
}

/// The pad's own jump half an hour before a low flight is no climb of the rocket's, though the level read lies below it. And
/// three sensors that stick and then jump on, two on pads that move, give no top speed outside its bound.
#[test]
fn the_top_speed_is_asked_from_the_level_the_pad_is_followed_to() {
    let (_, _, flown) = dragless(25.0, 0.9, 10.0);
    let log = stepped_to(2230.0, 0.1, 0.0, |t| {
        let pad_m = if t < 350.0 { 0.0 } else { 40.0 };
        pad_m + flown(t - 2155.6)
    });
    if let Some(top) = readings::read(&log).max_speed.value() {
        assert!((top.speed_m_s - 22.5).abs() <= top.bound_m_s, "{top:?}");
    }
    // Each pad as times and its levels then, with the rocket's burn and when it flies, where its sensor sticks, what it dips to
    // and when, when and how fast it jumps on, and how the log is written. The last pad stays at one level.
    let cases = [
        (
            [
                (374.0, 0.0),
                (3029.0, -30.0),
                (3029.0, -30.0),
                (3029.0, -30.0),
            ],
            (65.0, 1.3, 3033.8),
            (15.4, 15.4, 2.0),
            (4.4, 200.0),
            (0.1, 1.0),
        ),
        (
            [(192.0, 0.0), (192.0, -15.0), (792.0, -15.0), (792.0, 46.0)],
            (44.0, 1.7, 2116.7),
            (20.5, 11.9, 1.7),
            (3.1, 200.0),
            (0.05, 0.3048),
        ),
        (
            [(60.0, 0.0); 4],
            (29.7, 2.54, 66.0),
            (111.9, 104.0, 3.07),
            (4.73, 120.0),
            (0.02, 0.3048),
        ),
    ];
    for (
        levels,
        (accel, burn_s, up_s),
        (stuck_m, dips_m, dips_s),
        (lets_go_s, jumps_m_s),
        (every_s, step_m),
    ) in cases
    {
        let (_, _, flown) = dragless(accel, burn_s, 15.0);
        let pad_m = |t: f64| match levels.partition_point(|(at_s, _)| *at_s <= t) {
            0 => levels[0].1,
            4 => levels[3].1,
            next => {
                let ((from_s, from_m), (to_s, to_m)) = (levels[next - 1], levels[next]);
                from_m + (to_m - from_m) * (t - from_s) / (to_s - from_s)
            }
        };
        let log = stepped_to(up_s + 60.0, every_s, step_m, |t| {
            let flight_s = t - up_s;
            let held_m = if flight_s < dips_s { stuck_m } else { dips_m };
            pad_m(t) + flown(flight_s).min(held_m + jumps_m_s * (flight_s - lets_go_s).max(0.0))
        });
        if let Some(top) = readings::read(&log).max_speed.value() {
            assert!(
                (top.speed_m_s - accel * burn_s).abs() <= top.bound_m_s,
                "stuck at {stuck_m} m: {top:?}"
            );
        }
    }
}

/// A log whose first samples stand far off the logger's own zero, and whose sensor sticks later, is refused
/// though the pad's level is followed down from them.
#[test]
fn a_level_read_far_off_the_zero_is_refused_though_the_pad_is_followed() {
    let (top_m, top_s, flown) = dragless(90.0, 1.82, 9.2);
    for stuck_m in [100.0, 200.0, 300.0] {
        for first_s in [0.3, 20.0] {
            for every_s in [0.05, 0.1] {
                let log = stepped_to(300.0, every_s, 0.0, |t| {
                    let flight_s = t - 80.0;
                    if t < first_s - 1e-9 {
                        return 300.0;
                    }
                    flown(flight_s).min(stuck_m + 3000.0 * (flight_s - top_s + 4.0).max(0.0))
                });
                if let Some(apogee) = readings::read(&log).apogee.value() {
                    assert!(
                        (apogee.height_m - top_m).abs() <= apogee.bound_m,
                        "stuck at {stuck_m} m, the first {first_s} s high, every {every_s} s: {apogee:?}"
                    );
                }
            }
        }
    }
}

/// A pad whose level jumps up, then back down soon before the flight, leaves no level above the pad that a stuck sensor could
/// pass for. Nor does a sensor stuck for minutes in the flight, which lets go on the way down.
#[test]
fn a_pad_that_jumps_about_hides_no_stuck_sensor() {
    let flight = dragless;
    let holds = |log: &FlightLog, top_m: f64, what: &str| {
        let read = readings::read(log);
        if let Some(apogee) = read.apogee.value().filter(|apogee| !apogee.is_floor) {
            assert!(
                (apogee.height_m - top_m).abs() <= apogee.bound_m,
                "{what}: {apogee:?}"
            );
        }
    };
    let (top_m, top_s, flown) = flight(98.07, 1.5, 15.0);
    let pads = [
        (vec![(-14.0, 200.0), (30.0, 200.0), (0.0, 60.0)], 35.0),
        (vec![(-8.0, 100.0), (8.0, 600.0), (0.0, 15.0)], 12.0),
        (vec![(-14.0, 200.0), (30.0, 1500.0), (0.0, 60.0)], 35.0),
        (vec![(0.0, 1500.0), (30.0, 1500.0), (0.0, 60.0)], 35.0),
        (
            vec![(-14.0, 200.0), (30.0, 1500.0), (45.0, 300.0), (0.0, 60.0)],
            35.0,
        ),
        (
            vec![(0.0, 100.0), (30.0, 1500.0), (45.0, 30.0), (0.0, 60.0)],
            20.0,
        ),
        (vec![(30.0, 200.0), (0.0, 60.0)], 20.0),
        (vec![(-14.0, 200.0), (30.0, 200.0), (0.0, 60.0)], 20.0),
        // A dip leaves the level low, and a rise after it, long or short, stands above where the sensor sticks.
        (
            vec![(0.0, 1500.0), (-14.0, 100.0), (30.0, 100.0), (0.0, 60.0)],
            20.0,
        ),
        (
            vec![(0.0, 300.0), (-8.0, 30.0), (30.0, 5.0), (0.0, 120.0)],
            20.0,
        ),
    ];
    // Each level comes at once, or over 4 s from the one before.
    for ((levels, stuck_m), comes_in_s) in pads.iter().flat_map(|pad| [(pad, 0.0), (pad, 4.0)]) {
        let liftoff_s: f64 = levels.iter().map(|(_, lasts_s)| lasts_s).sum();
        let pad = |t: f64| {
            let (mut from_s, mut last_m) = (0.0, levels[0].0);
            for &(level_m, lasts_s) in levels {
                if t < from_s + lasts_s {
                    let still = (1.0 - (t - from_s) / f64::max(comes_in_s, 1e-6)).max(0.0);
                    return level_m + (last_m - level_m) * still;
                }
                (from_s, last_m) = (from_s + lasts_s, level_m);
            }
            0.0
        };
        for every_s in [0.05, 0.1, 0.5] {
            for catches_up_m_s in [30.0, 60.0, 100.0] {
                let log = stepped_to(liftoff_s + 200.0, every_s, 0.0, |t| {
                    let flight_s = t - liftoff_s;
                    let behind_m = stuck_m + catches_up_m_s * (flight_s - top_s + 4.0).max(0.0);
                    flown(flight_s).min(behind_m) + pad(t)
                });
                let what = format!(
                    "{levels:?} in {comes_in_s} s, stuck at {stuck_m} m, {catches_up_m_s} m/s"
                );
                holds(&log, top_m, &what);
            }
        }
    }
    // A sensor that sticks, reads lower for a while, and lets go from there: what it stayed at before counts too.
    for (stuck_m, dips_s) in [(200.0, 0.4), (200.0, 1.0), (500.0, 0.4), (500.0, 1.0)] {
        for dips_m in [8.0, 20.0, 60.0] {
            for catches_up_m_s in [30.0, 60.0, 200.0] {
                let log = stepped_to(300.0, 0.05, 0.0, |t| {
                    let flight_s = t - 60.0;
                    let lets_go_s = top_s - 1.0;
                    if flight_s < lets_go_s - dips_s {
                        flown(flight_s).min(stuck_m)
                    } else {
                        let low_m = stuck_m - dips_m;
                        flown(flight_s)
                            .min(low_m + catches_up_m_s * (flight_s - lets_go_s).max(0.0))
                    }
                });
                let what = format!(
                    "stuck at {stuck_m} m, {dips_m} m lower for {dips_s} s, {catches_up_m_s} m/s"
                );
                holds(&log, top_m, &what);
            }
        }
    }
    // Stops with a dip in them. Each reads lower for a while, some come back to where they stuck, and all let go within a few
    // seconds of the top.
    for (
        accel,
        burn_s,
        down_m_s,
        every_s,
        step_m,
        stuck_m,
        (dips_at_s, dips_s, dips_m),
        (lets_go_s, catches_up_m_s),
    ) in [
        (
            81.2,
            1.39,
            28.6,
            0.5,
            0.0,
            291.2,
            (10.2, 1.3, 20.0),
            (14.9, 34.0),
        ),
        (
            40.0,
            1.39,
            28.6,
            1.0,
            0.0,
            31.4,
            (4.76, 1.3, 20.0),
            (7.06, 100.0),
        ),
        (
            55.6,
            1.78,
            22.5,
            1.0,
            0.3048,
            394.4,
            (9.7, 1.57, 60.0),
            (11.27, 60.0),
        ),
    ] {
        let (top_m, _, flown) = flight(accel, burn_s, down_m_s);
        let comes_back = dips_at_s + dips_s < lets_go_s - 1e-9;
        let log = stepped_to(250.0, every_s, step_m, |t| {
            let flight_s = t - 60.0;
            let dips = flight_s >= dips_at_s && (flight_s < dips_at_s + dips_s || !comes_back);
            let level_m = if dips { stuck_m - dips_m } else { stuck_m };
            flown(flight_s).min(level_m + catches_up_m_s * (flight_s - lets_go_s).max(0.0))
        });
        let what =
            format!("stuck at {stuck_m} m, {dips_m} m lower at {dips_at_s} s, every {every_s} s");
        holds(&log, top_m, &what);
    }
    // A clock that jumps by over 20 minutes in the stay doesn't make it last as long.
    for stuck_m in [20.0, 35.0, 100.0] {
        for jumps_s in [600.0, 1300.0, 5000.0] {
            let mut log = stepped_to(300.0, 0.1, 0.0, |t| {
                let flight_s = t - 100.0;
                flown(flight_s).min(stuck_m + 60.0 * (flight_s - top_s + 4.0).max(0.0))
            });
            for t in log.time_s.iter_mut().filter(|t| **t > 106.0) {
                *t += jumps_s;
            }
            holds(
                &log,
                top_m,
                &format!("stuck at {stuck_m} m, the clock jumps {jumps_s} s"),
            );
        }
    }
    // Stuck close above the pad, wherever in a 10 s stretch the liftoff falls: half of one may stand in the climb.
    let (top_m, top_s, flown) = flight(20.0, 8.0, 15.0);
    for stuck_m in [7.0, 8.0, 10.0, 12.0, 13.0] {
        for liftoff_s in (0..34).map(|k| 60.0 + 0.3 * f64::from(k)) {
            for (every_s, step_m, catches_up_m_s) in [(0.1, 0.3048, 60.0), (0.05, 0.0, 100.0)] {
                let log = stepped_to(liftoff_s + 250.0, every_s, step_m, |t| {
                    let flight_s = t - liftoff_s;
                    let behind_m = stuck_m + catches_up_m_s * (flight_s - top_s + 4.0).max(0.0);
                    flown(flight_s).min(behind_m)
                });
                let what =
                    format!("lifts at {liftoff_s} s, stuck at {stuck_m} m, {catches_up_m_s} m/s");
                holds(&log, top_m, &what);
            }
        }
    }
    // Stuck in the burn, by 3.5 s after liftoff, until it lets go, long after the top.
    let (top_m, _, flown) = flight(60.0, 4.0, 10.0);
    for stuck_m in [10.0, 60.0, 367.5] {
        for lets_go_s in [150.0, 220.0, 300.0] {
            for catches_up_m_s in [100.0, 300.0] {
                let log = stepped_to(450.0, 0.05, 0.0, |t| {
                    let flight_s = t - 30.0;
                    let behind_m = stuck_m + catches_up_m_s * (flight_s - lets_go_s).max(0.0);
                    flown(flight_s).min(behind_m)
                });
                let what = format!("stuck at {stuck_m} m to {lets_go_s} s, {catches_up_m_s} m/s");
                holds(&log, top_m, &what);
            }
        }
    }
}

/// A sensor that sticks in the climb and lets go just before the top still has to catch up. Where it meets the rocket on
/// its way down, the track's top is that meeting: 1,105.5 m within 83.7 for a true 1,213.7. Caught up before the top, or
/// from close under it, the apogee holds the truth. On the logger's own zero, a word's and none.
#[test]
fn a_sensor_that_catches_up_past_the_top_never_reads_a_low_apogee() {
    let (accel, burn_s) = (98.07, 1.5);
    let burnt_m_s = accel * burn_s;
    let burnt_m = 0.5 * accel * burn_s * burn_s;
    let top_m = burnt_m + burnt_m_s * burnt_m_s / (2.0 * G);
    let top_s = 10.0 + burn_s + burnt_m_s / G;
    let flown = |t: f64| {
        if t < 10.0 {
            0.0
        } else if t < 10.0 + burn_s {
            0.5 * accel * (t - 10.0).powi(2)
        } else if t < top_s {
            top_m - 0.5 * G * (top_s - t).powi(2)
        } else {
            (top_m - fallen(t - top_s, 15.0)).max(0.0)
        }
    };
    let (mut given, mut asked) = (0, 0);
    let kinds = [
        (0.01, 0.0),
        (0.01, 0.3048),
        (0.02, 0.3048),
        (0.05, 0.0),
        (0.1, 0.0),
        (0.4, 0.0),
    ];
    for (every_s, step_m) in kinds {
        for stuck_m in [121.0, 206.0, 500.0, 900.0] {
            for lets_go_s in [6.0, 4.0, 3.0, 2.0, 1.0, 0.5] {
                for catches_up_m_s in [30.0, 45.0, 95.0, 200.0, 300.0] {
                    let released_s = top_s - lets_go_s;
                    let behind = |t: f64| stuck_m + catches_up_m_s * (t - released_s);
                    // Behind the rocket until it meets it, on the way up or down.
                    let met_s = (0..)
                        .map(|k| released_s + 0.001 * f64::from(k))
                        .find(|t| flown(*t) <= behind(*t))
                        .unwrap();
                    let log = stepped(every_s, step_m, |t| {
                        if t < released_s {
                            flown(t).min(stuck_m)
                        } else if t < met_s {
                            behind(t)
                        } else {
                            flown(t)
                        }
                    });
                    let mut tables = vec![log.clone()];
                    let table = FlightLog {
                        format: LogFormat::GenericTable,
                        ..log
                    };
                    let channel = Channel::new(
                        "altitude",
                        Quantity::AltitudeMsl,
                        table.time_s.clone(),
                        table.altitude_m.iter().map(|h| h + 250.0).collect(),
                    );
                    tables.push(FlightLog {
                        time_s: Vec::new(),
                        altitude_m: Vec::new(),
                        channels: vec![channel],
                        ..table.clone()
                    });
                    tables.push(table);
                    for (zero, log) in ["own", "none", "word"].iter().zip(&tables) {
                        let what = format!(
                            "{zero} zero, every {every_s} s to {step_m} m, stuck at {stuck_m} m to {lets_go_s} s before the \
                             top, then {catches_up_m_s} m/s"
                        );
                        let read = readings::read(log);
                        asked += 1;
                        if let Some(apogee) = read.apogee.value().filter(|a| !a.is_floor) {
                            assert!(
                                (apogee.height_m - top_m).abs() <= apogee.bound_m,
                                "{what}: {apogee:?}"
                            );
                            let high_m = apogee.height_interval_m.map_or(f64::NAN, |i| i.high);
                            assert!(top_m <= high_m, "{what}: {apogee:?}");
                            given += 1;
                        }
                    }
                }
            }
        }
    }
    println!("{given} of {asked} apogees given");
    assert!(8 * given > asked, "{given} of {asked}");
}

/// `flown` as a sensor reads it that holds the height it had at `sticks_s` for `held_s`, then climbs at a steady
/// `catches_up_m_s` until it meets the rocket, on its way up or down.
fn fell_behind(
    flown: impl Fn(f64) -> f64,
    (sticks_s, held_s): (f64, f64),
    catches_up_m_s: f64,
) -> impl Fn(f64) -> f64 {
    let (stuck_m, released_s) = (flown(sticks_s), sticks_s + held_s);
    let behind = move |t: f64| stuck_m + catches_up_m_s * (t - released_s).max(0.0);
    let met_s = (0..)
        .map(|k| released_s + 0.001 * f64::from(k))
        .find(|t| flown(*t) <= behind(*t))
        .unwrap_or(f64::INFINITY);
    move |t| {
        if (sticks_s..met_s).contains(&t) {
            behind(t)
        } else {
            flown(t)
        }
    }
}

/// A sensor that sticks for about a second in the climb, too short to be told by, then catches up slowly, or sticks for longer
/// and catches up at about a coast's own pace. On an invented flight to 769 m, stuck at 600 m for 1 s and catching up at 10 m/s,
/// the apogee read 694.6 m within 54.0 and nothing said so. At 5 samples a second and more, no apogee past its bound is given.
/// At 1 to 2.5 a few still are, as the page says, and that first flight's isn't.
#[test]
fn a_sensor_that_falls_behind_in_the_climb_never_reads_a_low_apogee() {
    let low = |every_s, step_m, flight: &dyn Fn(f64) -> f64, (top_m, what): (f64, &str)| {
        let read = readings::read(&stepped(every_s, step_m, flight));
        let given = read.apogee.value().filter(|apogee| !apogee.is_floor);
        let is_low = given.is_some_and(|apogee| apogee.height_m + apogee.bound_m < top_m);
        if given.is_none() {
            assert!(read.landing.value().is_none(), "{what}: {:?}", read.landing);
        }
        (given.is_some(), is_low)
    };
    let (flown, top_m, _) = thrown(1.448_9, 20.0);
    assert!((top_m - 769.0).abs() < 0.5, "{top_m}");
    let at_600_s = (0..)
        .map(|k| 10.0 + 0.001 * f64::from(k))
        .find(|t| flown(*t) >= 600.0)
        .unwrap_or(f64::NAN);
    for every_s in [0.01, 0.02, 0.05, 0.1, 0.2, 0.4, 0.5, 1.0] {
        let behind = fell_behind(&flown, (at_600_s, 1.0), 10.0);
        let read = low(every_s, 0.0, &behind, (top_m, "at 600 m"));
        assert_eq!(read, (false, false), "every {every_s} s");
    }
    let (mut given, mut asked, mut slow_low, mut slow) = (0, 0, 0, 0);
    for burn_s in [0.8, 1.448_9, 2.0] {
        let (flown, top_m, top_s) = thrown(burn_s, 20.0);
        for share in [0.15, 0.4, 0.7, 0.9] {
            let sticks_s = 10.0 + share * (top_s - 10.0);
            for held_s in [0.4, 0.8, 1.2, 3.0] {
                for catches_up_m_s in [10.0, 15.0, 22.0, 35.0, 50.0, 100.0] {
                    let behind = fell_behind(&flown, (sticks_s, held_s), catches_up_m_s);
                    for every_s in [0.01, 0.05, 0.1, 0.2, 0.4, 1.0] {
                        for step_m in [0.0, 0.304_8, 1.0] {
                            let what = format!(
                                "{burn_s} s of burn, stuck {held_s} s from {sticks_s:.2} s, then {catches_up_m_s} m/s, every \
                                 {every_s} s to {step_m} m"
                            );
                            let (whole, is_low) = low(every_s, step_m, &behind, (top_m, &what));
                            if every_s > 0.3 {
                                slow += 1;
                                slow_low += usize::from(is_low);
                            } else {
                                assert!(!is_low, "{what}");
                                asked += 1;
                                given += usize::from(whole);
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{given} of {asked} apogees given; {slow_low} of {slow} low in the slow logs");
    assert!(3 * given > asked, "{given} of {asked}");
    assert!(50 * slow_low < slow, "{slow_low} of {slow}");
}

/// A stop in the climb broken by one dip in the pressure, 3 m of height for 0.2 to 0.4 s, so that each part is too short to be told
/// (#2265). On an invented flight to 480.5 m, stuck at 300 m for 1.8 s in all and catching up at 15 m/s, the apogee read 444.4 m within
/// 36.0. No apogee is given now, with the dip or without it, and the flight's own is given where nothing stuck.
#[test]
fn a_stop_broken_by_a_dip_in_the_climb_reads_no_low_apogee() {
    let (flown, top_m, top_s) = boosted(60.0, 1.5, 7.0);
    assert!((top_m - 480.5).abs() < 0.1, "{top_m}");
    let read = |flight: &dyn Fn(f64) -> f64| {
        let log = stepped(0.05, 0.304_8, flight);
        readings::read(&log)
            .apogee
            .value()
            .map(|apogee| (apogee.height_m, apogee.bound_m))
    };
    let whole = read(&flown).unwrap_or((f64::NAN, 0.0));
    assert!((whole.0 - top_m).abs() <= whole.1, "{whole:?}");
    let sticks_s = top_s - (2.0 * (top_m - 300.0) / G).sqrt();
    let behind = fell_behind(&flown, (sticks_s, 1.8), 15.0);
    for lasts_s in [0.0, 0.2, 0.3, 0.4] {
        let dipped = |t: f64| {
            let dips = (0.9..0.9 + lasts_s).contains(&(t - sticks_s));
            behind(t) + if dips { 3.0 } else { 0.0 }
        };
        assert_eq!(read(&dipped), None, "a dip of {lasts_s} s");
    }
}

/// A sensor that sticks twice in the climb, 1 to 2 s apart. A told stay stood in for the climb's two marks though the sensor had
/// stuck twice. On an invented flight to 296.7 m, where only the second stay was told, the apogee read about 218 m within 24, with
/// both marks there and unused. On one to 1465.2 m, where both stays were told, it read 1022 m within 108. Other pairs of stays can
/// still read low, as the page says.
#[test]
fn a_sensor_that_sticks_twice_in_the_climb_reads_no_low_apogee() {
    let mut asked = 0;
    let mut none_low = |flown: &dyn Fn(f64) -> f64, top_m: f64, stuck: [(f64, f64, f64); 2]| {
        let [
            (first_s, first_held_s, first_m_s),
            (then_s, then_held_s, then_m_s),
        ] = stuck;
        let once = fell_behind(flown, (first_s, first_held_s), first_m_s);
        let twice = fell_behind(&once, (then_s, then_held_s), then_m_s);
        for every_s in [0.02, 0.05, 0.1] {
            for step_m in [0.0, 0.304_8] {
                let read = readings::read(&stepped(every_s, step_m, &twice));
                let low = read
                    .apogee
                    .value()
                    .filter(|apogee| !apogee.is_floor && apogee.height_m + apogee.bound_m < top_m);
                assert!(
                    low.is_none(),
                    "{stuck:?} (from, for and then at m/s), every {every_s} s to {step_m} m: {low:?} of {top_m:.1}"
                );
                asked += 1;
            }
        }
    };
    let (flown, top_m, _) = thrown(0.9, 20.0);
    assert!((top_m - 296.7).abs() < 0.1, "{top_m}");
    for held_s in [0.5, 0.8] {
        for climbs_m_s in [25.0, 30.0] {
            for slow_m_s in [6.0, 8.0, 10.0] {
                for between_s in [1.0, 1.5, 2.0] {
                    let then = (12.5 + held_s + between_s, 2.5, slow_m_s);
                    none_low(&flown, top_m, [(12.5, held_s, climbs_m_s), then]);
                }
            }
        }
    }
    let (flown, top_m, _) = thrown(2.0, 20.0);
    assert!((top_m - 1465.2).abs() < 0.1, "{top_m}");
    for held_s in [1.2, 1.6, 2.0, 2.5] {
        for then_held_s in [1.2, 2.5] {
            let then = (15.263 + held_s + 1.0, then_held_s, 10.0);
            none_low(&flown, top_m, [(15.263, held_s, 80.0), then]);
        }
    }
    assert_eq!(asked, 264);
}

/// A sensor that sticks for seconds in the climb, then nears the rocket ever more slowly, as a leak lets it. It comes into its top
/// more slowly than any coast does, so the stay counts as lasting to there, and what it may hide withholds the apogee. That is
/// so on these two flights. A leak that starts back closer to the top can still pass, as the page says.
#[test]
fn a_sensor_that_leaks_back_after_a_long_stay_reads_no_low_apogee() {
    let mut asked = 0;
    for burn_s in [1.6, 2.0] {
        let (flown, top_m, top_s) = thrown(burn_s, 20.0);
        for before_s in [6.0, 5.0] {
            for held_s in [3.0, 4.0, 5.0] {
                for nears_in_s in [2.5, 3.5, 4.5] {
                    let sticks_s = top_s - before_s;
                    let (mut reads_m, mut heights_m) = (flown(sticks_s), Vec::new());
                    for k in 0..60_000_u32 {
                        let t = sticks_s + held_s + 0.001 * f64::from(k);
                        heights_m.push(reads_m);
                        reads_m += (flown(t) - reads_m) * 0.001 / nears_in_s;
                    }
                    let leaks = |t: f64| {
                        if t < sticks_s {
                            return flown(t);
                        }
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "a step's place in a flight of a minute"
                        )]
                        let k = (1000.0 * (t - sticks_s - held_s).max(0.0)).round() as usize;
                        heights_m.get(k).copied().unwrap_or(0.0)
                    };
                    for logger in [(0.01, 0.0), (0.05, 0.304_8), (0.1, 0.83), (0.2, 0.1)] {
                        let read = readings::read(&stepped(logger.0, logger.1, leaks));
                        let low = read.apogee.value().filter(|apogee| {
                            !apogee.is_floor && apogee.height_m + apogee.bound_m < top_m
                        });
                        asked += 1;
                        assert!(
                            low.is_none(),
                            "{burn_s} s of burn, stuck {before_s} s before the top for {held_s} s, nears it in {nears_in_s} s, \
                             {logger:?}: {top_m:.1} of {low:?}"
                        );
                    }
                }
            }
        }
    }
    assert_eq!(asked, 144);
}

/// A stay long enough to be told, of a sensor that lets go 0.7 to 2 s before the top and climbs at a steady 10 to 30 m/s until it
/// meets the rocket coming down. The stay counts as lasting to that meeting, so what it may hide withholds the apogee. Counted
/// only to where the sensor let go, a true 527.5 m read 464.2 within 46.0. At 2.5 samples a second and more none reads low. At
/// one a second one flight still does, to either step.
#[test]
fn a_told_stay_that_catches_up_past_the_top_counts_to_there() {
    let (mut given, mut asked, mut slow_low) = (0, 0, 0);
    for burn_s in [1.2, 1.6, 2.0] {
        let (flown, top_m, top_s) = thrown(burn_s, 25.0);
        for sticks_s in [8.0, 6.4, 5.0, 4.0] {
            for lets_go_s in [2.0, 1.5, 1.1, 0.7] {
                for catches_up_m_s in [10.0, 15.0, 20.0, 30.0] {
                    let stuck = (top_s - sticks_s, sticks_s - lets_go_s);
                    let behind = fell_behind(&flown, stuck, catches_up_m_s);
                    for every_s in [0.05, 0.1, 0.2, 0.4, 1.0] {
                        for step_m in [0.0, 0.304_8] {
                            let read = readings::read(&stepped(every_s, step_m, &behind));
                            asked += 1;
                            let whole = read.apogee.value().filter(|apogee| !apogee.is_floor);
                            given += usize::from(whole.is_some());
                            let low = whole
                                .is_some_and(|apogee| apogee.height_m + apogee.bound_m < top_m);
                            slow_low += usize::from(low);
                            assert!(
                                !low || every_s > 0.5,
                                "{burn_s} s of burn, stuck {sticks_s} s before the top to {lets_go_s}, then {catches_up_m_s} m/s, \
                                 every {every_s} s to {step_m} m: {top_m:.1} of {:?}",
                                read.apogee
                            );
                        }
                    }
                }
            }
        }
    }
    println!("{given} of {asked} apogees given, {slow_low} low at one a second");
    assert!(8 * given > asked, "{given} of {asked}");
    assert!(slow_low <= 2, "{slow_low}");
}

/// A climb worked out in steps of 1 ms, off the pad at 10 s: its heights from there, and its top's.
struct Climb {
    heights_m: Vec<f64>,
    top_m: f64,
}

impl Climb {
    /// A motor of 90 m/s² for 1.2 s, and where `relit` a second as the climb slows to its first number, m/s, for its second, s,
    /// at its third, m/s². Nose first the rocket would fall at `falls_at_m_s`. A canopy of 20 m/s opens at the top, or in the
    /// climb once it slows to `opens_at_m_s`.
    fn new(relit: Option<(f64, f64, f64)>, falls_at_m_s: f64, opens_at_m_s: f64) -> Self {
        let (mut height, mut speed, mut topped) = (0.0_f64, 0.0_f64, false);
        let mut heights_m = vec![height];
        let (mut open, mut lit_s) = (false, None);
        for k in 0..200_000_u32 {
            let t = 0.001 * f64::from(k);
            let (mut thrust, mut burnt) = (if t < 1.2 { 90.0 } else { 0.0 }, t >= 1.2);
            if let Some((lit_at_m_s, lasts_s, pushes_m_s2)) = relit.filter(|_| burnt) {
                if lit_s.is_none() && speed <= lit_at_m_s {
                    lit_s = Some(t);
                }
                burnt = lit_s.is_some_and(|lit_s| t >= lit_s + lasts_s);
                thrust = if lit_s.is_some() && !burnt {
                    pushes_m_s2
                } else {
                    0.0
                };
            }
            open |= burnt && speed <= opens_at_m_s;
            let steady = if open { 20.0 } else { falls_at_m_s };
            speed += 0.001 * (thrust - G - G * speed * speed.abs() / (steady * steady));
            height += 0.001 * speed;
            if height <= 0.0 && topped {
                break;
            }
            topped |= burnt && speed <= 0.0;
            heights_m.push(height.max(0.0));
        }
        Self {
            top_m: heights_m.iter().copied().fold(0.0, f64::max),
            heights_m,
        }
    }

    fn at(&self, t: f64) -> f64 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a step's place in a flight of a few minutes"
        )]
        let k = ((t - 10.0).max(0.0) * 1000.0).round() as usize;
        self.heights_m.get(k).copied().unwrap_or(0.0)
    }
}

/// What a sound climb does that a sensor catching up does too. A weak second motor that burns almost to the top
/// takes the bend out of the climb, but it turns at its top as gravity turns it. A canopy that opens in the climb, at 5 to
/// 60 m/s, turns it sooner, but bends it more. Each keeps its apogee.
#[test]
fn a_sound_climb_that_comes_in_straight_or_turns_sharply_keeps_its_apogee() {
    let mut climbs = Vec::new();
    for lit_at_m_s in [15.0, 25.0, 40.0] {
        for pushes_m_s2 in [11.0, 13.0, 16.0, 25.0] {
            for lasts_s in [1.0, 2.5, 4.0] {
                for falls_at_m_s in [50.0, 150.0] {
                    let relit = Some((lit_at_m_s, lasts_s, pushes_m_s2));
                    let climb = Climb::new(relit, falls_at_m_s, 0.0);
                    let what = format!(
                        "{pushes_m_s2} m/s² for {lasts_s} s from {lit_at_m_s} m/s, {falls_at_m_s} m/s"
                    );
                    climbs.push((what, climb));
                }
            }
        }
    }
    for opens_at_m_s in [5.0, 15.0, 30.0, 45.0, 60.0] {
        for falls_at_m_s in [50.0, 150.0] {
            let climb = Climb::new(None, falls_at_m_s, opens_at_m_s);
            let what = format!("a canopy at {opens_at_m_s} m/s up, {falls_at_m_s} m/s");
            climbs.push((what, climb));
        }
    }
    for (what, climb) in &climbs {
        for every_s in [0.01, 0.05, 0.1, 0.2, 0.4, 0.5, 1.0] {
            for step_m in [0.0, 0.304_8, 1.0] {
                for phase in [0.0, 0.4, 0.8] {
                    let log = stepped(every_s, step_m, |t| climb.at(t + phase * every_s));
                    let read = readings::read(&log);
                    let apogee = read.apogee.value();
                    let holds = apogee.is_some_and(|apogee| {
                        !apogee.is_floor && (apogee.height_m - climb.top_m).abs() <= apogee.bound_m
                    });
                    let top_m = climb.top_m;
                    assert!(
                        holds,
                        "{what}, every {every_s} s to {step_m} m, {phase}: {top_m:.1} of {:?}",
                        read.apogee
                    );
                }
            }
        }
    }
}

/// A charge that fires at a sound flight's top and lifts the track by 5 to 15 m for a moment makes a straight end and a corner of it. The
/// track coasted right up to there, so no sensor fell behind, and the apogee is given and holds the truth.
#[test]
fn a_charge_at_the_top_of_a_coast_is_no_sensor_that_catches_up() {
    for falls_at_m_s in [60.0, 150.0] {
        let climb = Climb::new(None, falls_at_m_s, 0.0);
        let top_s = (0..)
            .map(|k| 10.0 + 0.01 * f64::from(k))
            .find(|t| climb.at(*t) >= climb.top_m - 1e-3)
            .unwrap_or(f64::NAN);
        for lifts_m in [5.0, 10.0, 15.0] {
            for fires_s in [-0.3, 0.1, 0.5, 0.9] {
                for lasts_s in [0.3, 0.6, 0.9] {
                    for (every_s, step_m) in [(0.02, 0.0), (0.05, 0.304_8), (0.1, 0.304_8)] {
                        let log = stepped(every_s, step_m, |t| {
                            let share = (t - top_s - fires_s) / lasts_s;
                            let lifted = (0.0..1.0).contains(&share);
                            climb.at(t)
                                + if lifted {
                                    lifts_m * (std::f64::consts::PI * share).sin()
                                } else {
                                    0.0
                                }
                        });
                        let read = readings::read(&log);
                        let holds = read.apogee.value().is_some_and(|apogee| {
                            (apogee.height_m - climb.top_m).abs() <= apogee.bound_m
                        });
                        let disturbed =
                            read.apogee.reason() == Some(readings::Reason::DisturbedTop);
                        assert!(
                            holds || disturbed,
                            "{falls_at_m_s} m/s, {lifts_m} m from {fires_s} s for {lasts_s} s, every {every_s} s to {step_m} m: \
                             {:.1} of {:?}",
                            climb.top_m,
                            read.apogee
                        );
                    }
                }
            }
        }
    }
}

/// A charge that fires near a sound flight's top and presses the track down by 6 to 25 m, then up by half of that. At one sample
/// a second a single low sample makes a straight end and a corner. The track coasted right up to there, so none of those is
/// called a sensor that fell behind: 13 of 360 were without the look at the coast. In faster logs a few still are.
#[test]
fn a_charge_that_presses_on_a_coasts_top_is_no_sensor_that_catches_up() {
    let (mut held, mut asked, mut behind) = (0, 0, 0);
    for falls_at_m_s in [60.0, 100.0, 150.0] {
        let climb = Climb::new(None, falls_at_m_s, 0.0);
        let top_s = (0..)
            .map(|k| 10.0 + 0.01 * f64::from(k))
            .find(|t| climb.at(*t) >= climb.top_m - 1e-3)
            .unwrap_or(f64::NAN);
        for presses_m in [6.0, 8.0, 12.0, 16.0, 25.0] {
            for fires_s in [-0.5, -0.35, -0.2, 0.0, 0.3, 0.8] {
                for lasts_s in [0.2, 0.3, 0.5, 0.8] {
                    for (every_s, step_m) in [
                        (0.05, 0.304_8),
                        (0.1, 0.304_8),
                        (0.2, 0.0),
                        (0.4, 0.0),
                        (1.0, 0.0),
                    ] {
                        let log = stepped(every_s, step_m, |t| {
                            let share = (t - top_s - fires_s) / lasts_s;
                            let swings_m = presses_m * (std::f64::consts::PI * share).sin();
                            climb.at(t)
                                - match share {
                                    0.0..1.0 => swings_m,
                                    1.0..2.0 => 0.5 * swings_m,
                                    _ => 0.0,
                                }
                        });
                        let what = format!(
                            "{falls_at_m_s} m/s, {presses_m} m from {fires_s} s for {lasts_s} s, every {every_s} s to {step_m} m"
                        );
                        let read = readings::read(&log);
                        asked += 1;
                        if let Some(apogee) = read.apogee.value() {
                            let off_m = (apogee.height_m - climb.top_m).abs();
                            assert!(off_m <= apogee.bound_m, "{what}: {apogee:?}");
                            held += 1;
                        } else if read.apogee.reason() != Some(readings::Reason::DisturbedTop) {
                            assert!(every_s < 0.5, "{what}: {:?}", read.apogee);
                            behind += 1;
                        }
                    }
                }
            }
        }
    }
    println!("{held} of {asked} apogees hold; {behind} withheld as a sensor's");
    assert!(4 * held > 3 * asked, "{held} of {asked}");
    assert!(300 * behind < asked, "{behind} of {asked}");
}

/// A sensor that stuck in the climb and reads right again, in a log that ends before the top. The rocket went at least that
/// high, so the apogee is a floor, though no coast climbs so fast into its top. It was withheld for the stay.
#[test]
fn a_stay_in_a_log_that_ends_on_the_climb_leaves_the_floor() {
    let (flown, top_m, top_s) = thrown(1.448_9, 20.0);
    for (sticks_s, held_s) in [(11.6, 2.0), (13.0, 3.0), (12.5, 1.6)] {
        for every_s in [0.02, 0.05, 0.2] {
            for before_s in [0.7, 1.0, 1.5, 2.0] {
                let mut log = stepped(every_s, 0.0, |t| {
                    let stuck = (sticks_s..sticks_s + held_s).contains(&t);
                    flown(if stuck { sticks_s } else { t })
                });
                let kept = log.time_s.partition_point(|t| *t <= top_s - before_s);
                log.time_s.truncate(kept);
                log.altitude_m.truncate(kept);
                let read = readings::read(&log);
                let what = format!(
                    "stuck {held_s} s from {sticks_s} s, every {every_s} s, to {before_s} s before the top"
                );
                let holds = read.apogee.value().is_some_and(|apogee| {
                    apogee.is_floor && apogee.height_m - apogee.bound_m <= top_m
                });
                assert!(holds, "{what}: {:?}", read.apogee);
            }
        }
    }
}

/// A sensor that stuck in the climb, below the top, and caught up says nothing of the canopies. A main at 4 m/s that opened
/// 2 s after the top reads as it does without the stay, and so does its opening.
#[test]
fn a_stay_in_the_climb_leaves_the_main_and_its_opening() {
    let (up, top_m, top_s) = thrown(0.8, 15.0);
    let opened_s = top_s + 2.0;
    let opened_m = up(opened_s);
    let flown = |t: f64| {
        if t < opened_s {
            up(t)
        } else {
            (opened_m - 4.0 * (t - opened_s)).max(0.0)
        }
    };
    let mut told = 0;
    for catches_up_m_s in [30.0, 45.0, 60.0] {
        for held_s in [1.5, 2.0] {
            let behind = fell_behind(flown, (top_s - 4.0, held_s), catches_up_m_s);
            let read = readings::read(&stepped(0.05, 0.0, &behind));
            let what = format!("{catches_up_m_s} m/s after {held_s} s");
            assert!((top_m - 234.4).abs() < 0.5, "{top_m}");
            // Where the apogee is withheld, so is all that is timed from it.
            let Some(main) = read.main_descent.value() else {
                assert!(
                    read.apogee.value().is_none(),
                    "{what}: {:?}",
                    read.main_descent
                );
                continue;
            };
            told += 1;
            assert!(
                (main.rate_m_s - 4.0).abs() <= main.bound_m_s,
                "{what}: {main:?}"
            );
            let opening = main.opening.unwrap_or_else(|| panic!("{what}: {main:?}"));
            assert!(
                (opening.time_s - opened_s).abs() <= opening.bound_s,
                "{what}: {opening:?}"
            );
        }
    }
    assert!(told >= 3, "{told}");
}

/// The reasons say what the track did. One that stuck, let go and was still catching up at its top didn't stay at one height
/// until then, and one too short to tell isn't said to have stayed at all.
#[test]
fn a_reason_for_a_sensor_that_fell_behind_says_what_the_track_did() {
    let (flown, _, _) = thrown(1.448_9, 20.0);
    let withheld = |stay: (f64, f64), catches_up_m_s| {
        let behind = fell_behind(&flown, stay, catches_up_m_s);
        let read = readings::read(&stepped(0.05, 0.0, behind));
        match read.apogee {
            Reading::Withheld(withheld) => withheld.detail,
            Reading::Read(apogee) => panic!("{apogee:?}"),
        }
    };
    let told = withheld((14.0, 5.0), 15.0);
    assert!(
        told.contains("as no coast does") && told.contains("from 13."),
        "{told}"
    );
    let untold = withheld((17.4, 1.0), 10.0);
    assert!(
        untold.contains("nearly straight and turns there at once") && !untold.contains("stays at"),
        "{untold}"
    );
}

/// A sensor that holds the top's own height hides none of the climb, but it hides when the descent began. Held
/// 30 s, the middle of the stay read the drogue at 25.3 m/s within 2.0, of a true 20. Each canopy's rate
/// holds the truth, or is withheld for the stay, and the reason says so.
#[test]
fn a_stay_at_the_top_reads_no_drogue_past_its_bound() {
    let (mut given, mut withheld) = (0, 0);
    for (every_s, step_m) in [(0.05, 0.0), (0.05, 0.3048), (0.2, 0.3048)] {
        for held_s in [1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 30.0, 45.0] {
            let what = format!("held {held_s} s, every {every_s} s, to {step_m} m");
            let log = stepped(every_s, step_m, |t| {
                let held = (apogee_s()..apogee_s() + held_s).contains(&t);
                if held { apogee_m() } else { flight(t) }
            });
            let read = readings::read(&log);
            apogee_in_bounds(&what, &read, apogee_m(), apogee_s());
            // The mean over the drogue's own leg, which starts from rest.
            let truth = (apogee_m() - MAIN_M) / main_after_s();
            let drogue = read.drogue_descent.value();
            let rate = drogue.map(|d| (d.rate_m_s, d.bound_m_s));
            if holds(&what, rate, for_a_gap(&read.drogue_descent), truth) {
                given += 1;
            } else {
                withheld += 1;
                let said = format!("{:?}", read.drogue_descent);
                assert!(said.contains("stays at about one height"), "{what}: {said}");
            }
            let main = read.main_descent.value();
            holds(
                &what,
                main.map(|d| (d.rate_m_s, d.bound_m_s)),
                for_a_gap(&read.main_descent),
                MAIN_M_S,
            );
        }
    }
    assert!(
        given >= 9 && withheld >= 9,
        "{given} given, {withheld} withheld"
    );
    // Held partway up the climb, for 10 s from 17 s, with and without 1 s of samples lost under the drogue: the
    // stay is what withholds the rate, not the short gap.
    let held = |t: f64| flight(if (17.0..27.0).contains(&t) { 17.0 } else { t });
    for hole in [None, Some((50.0, 51.0))] {
        let log = without(&stepped(0.05, 0.0, held), hole.as_slice());
        let said = format!("{:?}", readings::read(&log).drogue_descent);
        assert!(
            said.contains("stays at about one height"),
            "{hole:?}: {said}"
        );
        assert!(!said.contains("holds no height"), "{hole:?}: {said}");
    }
}

/// Where lost or slow samples move a canopy's rate, the reason names them, not a sensor that stopped: beside
/// the top, just past the drogue's leg, or in a stretch logged once a second. No height is held in any.
#[test]
fn a_gap_that_moves_a_rate_is_not_called_a_stay() {
    // Off the pad at 10 s, a burn and a coast without drag, then a drogue and a main.
    let flown = |t: f64, (accel, burn_s, main_after_s): (f64, f64, f64)| {
        let (climb, v, burnt) = (t - 10.0, accel * burn_s, 0.5 * accel * burn_s * burn_s);
        let (coast, top) = (climb - burn_s, burnt + v * v / (2.0 * G));
        let fall = coast - v / G;
        let h = if climb < 0.0 {
            0.0
        } else if coast < 0.0 {
            0.5 * accel * climb * climb
        } else if fall < 0.0 {
            burnt + v * coast - 0.5 * G * coast * coast
        } else {
            top - fallen(fall.min(main_after_s), DROGUE_M_S)
                - MAIN_M_S * (fall - main_after_s).max(0.0)
        };
        h.max(0.0)
    };
    let every = |k: u32| f64::from(k) * 0.05;
    // Each flight, and the samples its log keeps.
    type Keep = fn(f64) -> bool;
    let cases: [((f64, f64, f64), Keep); 5] = [
        ((80.0, 0.8, 9.2), |t| !(18.23..18.83).contains(&t)),
        ((80.0, 0.875, 10.0), |t| !(16.3..17.05).contains(&t)),
        ((15.0, 2.0, 2.5), |t| !(18.06..19.06).contains(&t)),
        ((30.0, 2.0, 5.0), |t| {
            !(20.4..21.21).contains(&t) && !(22.68..23.56).contains(&t)
        }),
        ((80.0, 2.0, 24.0), |t| {
            !(28.27..43.0).contains(&t) || (t - 28.3 + 0.01).rem_euclid(1.0) < 0.05
        }),
    ];
    for (case, (shape, keep)) in cases.into_iter().enumerate() {
        let times = (0..5000).map(every).filter(|t| keep(*t));
        let read = readings::read(&log(times.map(|t| (t, flown(t, shape)))));
        let said = format!("{:?}", read.drogue_descent);
        println!("{case}: {said}");
        assert!(!said.contains("stays at"), "{case}: {said}");
        // The gap it names holds no sample.
        let named = said.split_once("holds no height for ").unwrap().1;
        let named = named.split_once(" s. ").unwrap().0;
        let mut ends = named.split(" from ").nth(1).unwrap().split(" s to ");
        let mut end = || ends.next().unwrap().parse::<f64>().unwrap();
        let (from_s, to_s) = (end() + 0.01, end() - 0.01);
        let inside = |t: &f64| keep(*t) && (from_s..to_s).contains(t);
        let sample = (0..5000).map(every).find(inside);
        assert_eq!(sample, None, "{case}: a sample in the gap, {said}");
    }
}

/// The same sensor with samples lost while it is stuck, or noise on its one height. 0.8 s lost 1 s in cut the
/// stay in two, neither long enough alone, and it read 1,280 m within 96 again. So did noise of 0.5 m rms
/// on 6 logs of 24.
#[test]
fn a_stuck_sensor_is_told_across_lost_samples_and_noise() {
    let stop_m = apogee_m() - 185.0;
    let sticks_s = apogee_s() - (2.0 * 185.0 / G).sqrt();
    let stuck = |t: f64| flight(t).min(stop_m);
    // Lost for 8 s and 6 s, 10 samples a second: the time lost was taken for the rate the log samples at, and let a
    // flight be there as long. They read 1,175.6 m within 164.8, and 1,246.5 m within 136.8, of 1,465.2 m.
    for (stops_m, hole) in [(1_172.2, (20.81, 28.79)), (1_245.5, (21.91, 27.89))] {
        let what = format!("stuck at {stops_m} m, lost over {hole:?} s");
        let log = lost_at(0.1, |t| flight(t).min(stops_m), hole, false);
        assert!(!never_low(&what, &log, apogee_m()), "{what}");
    }
    for every_s in [0.05, 0.1, 0.2] {
        for (into_s, lost_s) in [(0.5, 3.0), (1.0, 0.8), (1.0, 1.4), (3.0, 0.8), (6.0, 1.0)] {
            for blank in [false, true] {
                let what =
                    format!("{lost_s} s lost {into_s} s in, every {every_s} s, blank {blank}");
                let hole = (sticks_s + into_s, sticks_s + into_s + lost_s);
                assert!(
                    !never_low(&what, &lost_at(every_s, stuck, hole, blank), apogee_m()),
                    "{what}"
                );
            }
        }
        for most_m in [0.5, 0.9, 1.4, 1.7] {
            for draw in 0..24_u32 {
                let what = format!("{most_m} m of noise, draw {draw}, every {every_s} s");
                let noisy = log((0..)
                    .map(|k: u32| (f64::from(k) * every_s, noise(k + 9_973 * draw, most_m)))
                    .take_while(|(t, _)| *t < 130.0)
                    .map(|(t, noise)| (t, stuck(t) + noise)));
                assert!(!never_low(&what, &noisy, apogee_m()), "{what}");
            }
        }
    }
    // Noise of 1.7 m rms, four draws added, leaves few samples near the highest. The time within twice the noise and a
    // step of it tells those: two of these eight read 1,283 m within 96.
    for draw in 0..8_u32 {
        let what = format!("four draws of 2.5 m of noise, draw {draw}");
        let rough = |k: u32| -> f64 {
            (0..4)
                .map(|n| noise(n * 7_919 + k + 9_973 * draw, 2.5))
                .sum()
        };
        let mut noisy = log((0..650).map(|k: u32| {
            let t = f64::from(k) * 0.2;
            (t, stuck(t) + rough(k))
        }));
        noisy.format = LogFormat::GenericTable;
        assert!(!never_low(&what, &noisy, apogee_m()), "{what}");
    }
}

/// A sensor stuck as the logger slows down. The first dozen slow samples follow fast ones, and time between them had
/// been taken for samples lost, so a stay of 12 s went uncounted: one case here read 199.9 m within 39.1 for a
/// flight to 307.5. A slow rate that lasts is time at the height.
#[test]
fn a_sensor_stuck_as_the_logger_slows_never_reads_a_low_apogee() {
    let mut given = 0;
    for (accel, burn_s, descent, stop_m) in [
        (60.0, 1.2, 15.0, 200.0),
        (60.0, 2.0, 25.0, 650.0),
        (100.0, 0.5, 15.0, 56.0),
    ] {
        let (flight, top_m, top_s) = boosted(accel, burn_s, descent);
        let sticks_s = (0..)
            .map(|k| 10.0 + 0.01 * f64::from(k))
            .find(|t| flight(*t) >= stop_m)
            .unwrap();
        for step_m in [0.0, 0.3048] {
            for slow_s in [0.6, 1.0, 1.5] {
                for tenth in -2..=12 {
                    let slows_s = sticks_s + 0.1 * f64::from(tenth) * (top_s - sticks_s);
                    let what = format!(
                        "stuck at {stop_m} m of {top_m:.1}, every {slow_s} s from {slows_s:.2} s, to {step_m} m"
                    );
                    let next = |t: &f64| Some(t + if *t < slows_s { 0.05 } else { slow_s });
                    let slowing = log(std::iter::successors(Some(0.0), next)
                        .take_while(|t| *t < 130.0)
                        .map(|t| {
                            let h = flight(t).min(stop_m);
                            (
                                t,
                                if step_m > 0.0 {
                                    (h / step_m).round() * step_m
                                } else {
                                    h
                                },
                            )
                        }));
                    given += u32::from(never_low(&what, &slowing, top_m));
                }
            }
        }
    }
    // Each stop is more than the reading's bound below the top.
    assert_eq!(given, 0);
}

/// A sensor that never comes back: the log ends at the height it stuck at. With its value flickering by a tenth of
/// a meter that read as a whole apogee, 1,280.3 m within 96 with an interval up to 1,340, for a top at 1,465 m.
/// It is a floor: the rocket went at least that high.
#[test]
fn a_sensor_stuck_to_the_logs_end_gives_a_floor() {
    let stop_m = apogee_m() - 185.0;
    for every_s in [0.05, 0.2] {
        for flicker_m in [0.0, 0.1, 0.5] {
            for end_s in [30.0, 60.0, 130.0] {
                let what = format!("{flicker_m} m of flicker, every {every_s} s to {end_s} s");
                let dead = log((0..)
                    .map(|k: u32| (k, f64::from(k) * every_s))
                    .take_while(|(_, t)| *t < end_s)
                    .map(|(k, t)| {
                        let sticks = t > apogee_s() - (2.0 * 185.0 / G).sqrt();
                        let flicker = if sticks { noise(k, flicker_m) } else { 0.0 };
                        (t, if sticks { stop_m } else { flight(t) } + flicker)
                    }));
                assert!(!never_low(&what, &dead, apogee_m()), "{what}");
                let read = readings::read(&dead);
                let floor = read.apogee.value().is_some_and(|apogee| apogee.is_floor);
                assert!(
                    floor || withheld_as(&read.apogee, "SlowerThanFreeCoast"),
                    "{what}: {:?}",
                    read.apogee
                );
                assert!(floor || flicker_m > 0.0, "{what}: {:?}", read.apogee);
            }
        }
    }
}

/// A logger that repeats one height from before the top to after it, and then reads right again, higher: the stay lies
/// before the track's top. Held from 8 s before a 297 m top to 5 s after, it read 231 m within 20. Where it holds the
/// pad's height, the track is at its top one sample after the pad, which no climb is.
#[test]
fn a_height_repeated_across_the_top_never_reads_low() {
    let mut told = 0;
    for (burn_s, descent) in [(0.6, 6.0), (0.73, 6.0), (0.9, 15.0), (2.0, 20.0)] {
        let (flown, top_m, top_s) = thrown(burn_s, descent);
        for (before_s, after_s) in [
            (3.0, 1.0),
            (5.0, 3.0),
            (6.0, 4.0),
            (8.0, 5.0),
            (3.0, 6.0),
            (12.0, 2.0),
        ] {
            for (every_s, step_m) in [(0.05, 0.0), (0.05, 0.3048), (0.2, 0.3048), (0.1, 1.0)] {
                let what = format!(
                    "{top_m:.0} m, held {before_s} s before to {after_s} s after, every {every_s} s to {step_m} m"
                );
                let held_m = flown(top_s - before_s);
                let log = stepped(every_s, step_m, |t| {
                    if t > top_s - before_s && t < top_s + after_s {
                        held_m
                    } else {
                        flown(t)
                    }
                });
                told += usize::from(!never_low(&what, &log, top_m));
                climb_holds(&what, &readings::read(&log), 80.0 * burn_s, 10.0);
            }
        }
    }
    println!("{told} of 96 withheld or a floor");
    assert!(told > 80, "{told}");
}

/// The same where the height held is the pad's, or one from the motor's burn, on logs of every rate. The entry
/// into such a stay is slow, so it seemed to hide nothing. Held at 10 m from half a second after liftoff, a 132 m flight
/// read 83.0 m within 14.1. Held at the pad until 8 s after its top, a 297 m one read 162 m within 27 at a sample a
/// second, and 132 m within 59 at one every 2 s: the log's first height in flight is its highest.
#[test]
fn a_height_repeated_from_the_pad_or_the_burn_never_reads_low() {
    let (mut told, mut all) = (0, 0);
    for (burn_s, descent) in [(0.6, 6.0), (0.73, 6.0), (0.9, 15.0), (2.0, 20.0)] {
        let (flown, top_m, top_s) = thrown(burn_s, descent);
        for every_s in [0.05_f64, 0.2, 0.5, 1.0, 2.0] {
            for step_m in [0.0, 0.3048, 1.0] {
                for sticks_s in [9.0, 10.1, 10.3, 10.5, 10.7, 10.9] {
                    for after_s in [1.0, 3.0, 5.0, 8.0] {
                        let what = format!(
                            "{top_m:.0} m, held from {sticks_s} s to {after_s} s after its top, every {every_s} s to {step_m} m"
                        );
                        let ends_s = top_s + after_s;
                        // It holds the last height it logged before it stuck.
                        let held_m = flown((sticks_s / every_s + 1e-9).floor() * every_s);
                        let log = stepped(every_s, step_m, |t| {
                            if t > sticks_s && t < ends_s {
                                held_m
                            } else {
                                flown(t)
                            }
                        });
                        told += u32::from(!never_low(&what, &log, top_m));
                        climb_holds(&what, &readings::read(&log), 80.0 * burn_s, 10.0);
                        all += 1;
                    }
                }
            }
        }
    }
    println!("{told} of {all} withheld or a floor");
    assert!(told > 1_300, "{told} of {all}");
    // One sample every 2 s holds 9 m of the burn, and then the sensor's 20 m, for a flight to 326 m. The speed from
    // the pad's sample to the one at 9 m says nothing of how fast the rocket went on. It read 20 m within 50.
    let (flown, top_m, _) = thrown(0.944, 15.0);
    let log = stepped(2.0, 0.3048, |t| flown(t - 1.52).min(20.0));
    assert!(!never_low("stopped at 20 m, every 2 s", &log, top_m));
}

/// The same with samples lost as the sensor lets go, and with noise on the height it holds. At the pad's height from
/// before liftoff to 8 s after the top, 0.6 s lost then, a 297 m flight read 181 m within 19 at 20 samples a second.
/// Held 7 m up from half a second into its burn, in steps of 1 m, it read 222 m within 24 at two samples a second. The
/// track jumps to its top sooner than a coast climbs there.
#[test]
fn a_repeated_height_is_told_across_lost_samples_and_noise() {
    let mut told = 0;
    let mut tell = |what: &str, log: &FlightLog, top_m: f64, speed: f64| {
        assert!(!never_low(what, log, top_m), "{what}");
        assert!(
            !climb_holds(what, &readings::read(log), speed, 10.0),
            "{what}"
        );
        told += 1;
    };
    for (burn_s, descent) in [(0.6, 6.0), (0.73, 6.0), (0.9, 15.0), (2.0, 20.0)] {
        let (flown, top_m, top_s) = thrown(burn_s, descent);
        // `flown` with the last height logged by `from_s` held to `to_s`, and noise of up to `most_m`.
        let repeated = |every_s: f64, (from_s, to_s): (f64, f64), most_m: f64, draw: u32| {
            let held_m = flown((from_s / every_s + 1e-9).floor() * every_s);
            let flown = &flown;
            move |t: f64| {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a small count of samples, not negative, converts exactly"
                )]
                let k = (t / every_s).round() as u32;
                let height = if t > from_s && t < to_s {
                    held_m
                } else {
                    flown(t)
                };
                height + noise(k + 9_973 * draw, most_m)
            }
        };
        for every_s in [0.05, 0.1, 0.2] {
            for lost_s in [0.6, 1.0, 1.5, 1.9] {
                for after_s in [1.0, 3.0, 5.0, 8.0] {
                    for most_m in [0.0, 0.9] {
                        let what = format!(
                            "{top_m:.0} m, the pad's height to {after_s} s after its top, {lost_s} s lost then, every {every_s} s, {most_m} m of noise"
                        );
                        let ends_s = top_s + after_s;
                        let flown = repeated(every_s, (9.0, ends_s), most_m, 3);
                        let mut log = stepped(every_s, 0.3048, flown);
                        let kept = |t: f64| (t - ends_s).abs() >= 0.5 * lost_s;
                        log.altitude_m = std::iter::zip(&log.time_s, &log.altitude_m)
                            .filter_map(|(t, h)| kept(*t).then_some(*h))
                            .collect();
                        log.time_s.retain(|t| kept(*t));
                        tell(&what, &log, top_m, 80.0 * burn_s);
                    }
                }
            }
        }
        for every_s in [0.05, 0.2, 0.5, 1.0] {
            for most_m in [0.9, 2.0, 3.0] {
                for draw in 0..8 {
                    let what = format!(
                        "{top_m:.0} m, the pad's height to 8 s after its top, every {every_s} s, {most_m} m of noise, draw {draw}"
                    );
                    let flown = repeated(every_s, (9.0, top_s + 8.0), most_m, draw);
                    let log = stepped(every_s, 0.3048, flown);
                    tell(&what, &log, top_m, 80.0 * burn_s);
                }
            }
            for from_s in [10.4, 10.46, 10.5, 10.6] {
                for most_m in [0.0, 0.5, 0.9] {
                    for draw in 0..3 {
                        let what = format!(
                            "{top_m:.0} m, held from {from_s} s to 5 s after its top, every {every_s} s to 1 m, {most_m} m of noise, draw {draw}"
                        );
                        let flown = repeated(every_s, (from_s, top_s + 5.0), most_m, draw);
                        let log = stepped(every_s, 1.0, flown);
                        tell(&what, &log, top_m, 80.0 * burn_s);
                    }
                }
            }
        }
    }
    assert_eq!(told, 1_344);
}

/// A logger that holds the pad's height until it is well up, and then reads right again: the top is seen and still reads.
/// Held until 1.5 s after liftoff, a 58.4 m/s flight read liftoff 1.45 s late within 0.79, and 197.9 m/s within 64.5.
/// A rocket that leaves the pad at 40 g, and starts between two samples, keeps both.
#[test]
fn a_pad_height_held_into_the_climb_gives_no_liftoff() {
    for (burn_s, descent) in [(0.73, 6.0), (0.9, 15.0), (2.0, 20.0)] {
        let (flown, top_m, top_s) = thrown(burn_s, descent);
        for held_s in [1.4, 1.5, 2.0, 3.0, 4.0] {
            for every_s in [0.05, 0.1, 0.2] {
                for step_m in [0.0, 0.3048, 1.0] {
                    let what = format!(
                        "{top_m:.0} m, the pad's height for {held_s} s, every {every_s} s to {step_m} m"
                    );
                    let log = stepped(every_s, step_m, |t| {
                        if t < 10.0 + held_s { 0.0 } else { flown(t) }
                    });
                    let read = readings::read(&log);
                    assert!(for_a_gap(&read.liftoff), "{what}: {:?}", read.liftoff);
                    assert!(for_a_gap(&read.max_speed), "{what}: {:?}", read.max_speed);
                    assert!(read.flight_time.value().is_none(), "{what}");
                    assert!(read.pad_s.is_none(), "{what}");
                    assert!(never_low(&what, &log, top_m), "{what}");
                    let apogee = read.apogee.value().unwrap();
                    assert!(apogee.time_after_liftoff_s.is_none(), "{what}");
                    assert!(
                        (apogee.time_s - top_s).abs() <= apogee.time_bound_s,
                        "{what}"
                    );
                }
            }
        }
    }
    // The same where a later jump into the top withholds the apogee: the first one still withholds liftoff.
    let (flown, _, top_s) = thrown(1.0, 15.0);
    let read = readings::read(&stepped(0.05, 1.0, |t| {
        if t < top_s && flown(t) < 60.0 {
            0.0
        } else if (top_s - 2.0..top_s - 0.025).contains(&t) {
            flown(top_s - 2.0)
        } else {
            flown(t)
        }
    }));
    assert!(for_a_gap(&read.apogee), "{:?}", read.apogee);
    assert!(for_a_gap(&read.liftoff), "{:?}", read.liftoff);
    assert!(read.pad_s.is_none());
    // 40 g for 0.3 s, then a coast.
    let (accel, burn_s) = (40.0 * G, 0.3);
    let speed = accel * burn_s;
    let top_m = 0.5 * speed * burn_s + speed * speed / (2.0 * G);
    let top_s = burn_s + speed / G;
    for every_s in [0.05, 0.1, 0.2, 0.5] {
        for step_m in [0.0, 0.3048, 1.0, 3.0] {
            for late in 0..5 {
                let lifts_s = 10.0 + 0.2 * f64::from(late) * every_s;
                let what = format!("off at {lifts_s} s, every {every_s} s to {step_m} m");
                let log = stepped(every_s, step_m, |t| {
                    let t = t - lifts_s;
                    if t < 0.0 {
                        0.0
                    } else if t < burn_s {
                        0.5 * accel * t * t
                    } else if t < top_s {
                        top_m - 0.5 * G * (top_s - t).powi(2)
                    } else {
                        (top_m - fallen(t - top_s, 6.0)).max(0.0)
                    }
                });
                let read = readings::read(&log);
                assert!(!for_a_gap(&read.liftoff), "{what}: {:?}", read.liftoff);
                assert!(!for_a_gap(&read.max_speed), "{what}: {:?}", read.max_speed);
                climb_holds(&what, &read, speed, lifts_s);
            }
        }
    }
}

/// The same from a gentler boost: the jump off the pad is no faster than a rocket at 100 g could climb, and liftoff's bound
/// takes in the longest climb there, a boost at 2 g and a coast. A boost at 30 m/s², its first 1.2 s held at 0, had read
/// liftoff 1.1 s late within 0.89 s.
#[test]
fn liftoffs_bound_takes_in_a_pad_height_held_a_while() {
    let (mut given, mut late) = (0, 0);
    for accel in [20.0, 30.0, 50.0, 80.0] {
        let (flown, _, _) = boosted(accel, 100.0 / accel, 15.0);
        for every_s in [0.05, 0.1, 0.2] {
            for step_m in [0.3048, 1.0] {
                for held in 1..=20 {
                    let held_s = 0.2 * f64::from(held) - 0.01;
                    let what = format!(
                        "{accel} m/s², 0 for {held_s:.2} s, every {every_s} s to {step_m} m"
                    );
                    let read = readings::read(&stepped(every_s, step_m, |t| {
                        if t < 10.0 + held_s { 0.0 } else { flown(t) }
                    }));
                    let Some(liftoff) = read.liftoff.value() else {
                        assert!(for_a_gap(&read.liftoff), "{what}: {:?}", read.liftoff);
                        continue;
                    };
                    let past_s = liftoff.time_s - 10.0;
                    assert!(past_s.abs() <= liftoff.bound_s, "{what}: {liftoff:?}");
                    let interval = liftoff.interval_s.unwrap();
                    // A bound no wider than a resting pad's keeps the share of it that such logs were found to need.
                    let widened = liftoff.bound_s - liftoff.unfitted_s > 1.3;
                    assert!(!widened || interval.low <= 10.0, "{what}: {liftoff:?}");
                    given += 1;
                    late += u32::from(past_s > 1.1);
                }
            }
        }
    }
    // A short burn: most of the climb under the pad's height is a coast, which takes longer than a boost there. It read
    // 3 s late, and a boost alone would have made the bound 2.4 s.
    let (flown, _, _) = boosted(25.0, 1.5, 15.0);
    let held = |t: f64| if t < 13.1 { 0.0 } else { flown(t) };
    let liftoff = readings::read(&stepped(0.5, 1.0, held)).liftoff;
    let liftoff = liftoff.value().unwrap();
    assert!((liftoff.time_s - 13.0).abs() < 1e-9, "{liftoff:?}");
    assert!((3.0..5.0).contains(&liftoff.bound_s), "{liftoff:?}");
    println!("{given} of 480 liftoffs given, {late} read over 1.1 s late");
    assert!(given > 100 && late > 10, "{given}, {late}");
}

/// A logger that takes a sample every 0.5 to 2 s and holds one height on the way up, then reads right again near the
/// top. The median's window is two samples wide there, and the limit on a stay had grown with it: the first case read
/// 27.4 m within 16.8 for a flight to 60.9 m. A stay that ends in a jump of less than twice the noise and a step
/// may keep the longer limit. The truth is then within the bound, but can be above the 90% interval: 2.5 s at 50 m
/// gives 57.2 m at most for 60.9. So the sweep holds each reading to its bound, and the interval to the one flight in
/// ten it may miss.
#[test]
fn a_height_held_in_a_slow_log_is_told_by_the_jump_that_ends_it() {
    let held = |(every_s, step_m): (f64, f64),
                (accel, burn_s, descent): (f64, f64, f64),
                (from_s, to_s): (f64, f64),
                late_s: f64| {
        let (flown, top_m, top_s) = boosted(accel, burn_s, descent);
        let (from_s, to_s) = (top_s + from_s, top_s + to_s);
        let stuck_m = flown(from_s);
        let what = format!(
            "{top_m:.0} m, {stuck_m:.0} m held from {from_s:.2} to {to_s:.2} s, every {every_s} s to {step_m} m"
        );
        let log = stepped(every_s, step_m, |t| {
            let t = t + late_s;
            if (from_s..to_s).contains(&t) {
                stuck_m
            } else {
                flown(t)
            }
        });
        (what, log, top_m)
    };
    for (rate, flight, stay, late_s) in [
        ((1.0, 0.3048), (30.0, 1.0, 20.0), (-3.0, 1.0), 0.75),
        ((0.5, 1.0), (30.0, 1.0, 15.0), (-2.0, 1.0), 0.75),
        ((1.5, 1.0), (80.0, 0.6, 30.0), (-4.5, 2.0), 0.25),
        ((2.0, 0.3048), (40.0, 1.5, 30.0), (-5.0, 2.5), 0.25),
    ] {
        let (what, log, top_m) = held(rate, flight, stay, late_s);
        never_low(&what, &log, top_m);
    }
    let (mut read, mut over, mut all) = (0, 0, 0);
    for step_m in [0.3048, 1.0] {
        for (accel, burn_s) in [(30.0, 1.0), (80.0, 0.6), (40.0, 1.5), (80.0, 0.9)] {
            for descent in [6.0, 15.0, 30.0] {
                for (before, after) in (1..=16).flat_map(|b| (0..=8).map(move |a| (b, a))) {
                    let from_s = -0.5 * f64::from(before);
                    if from_s <= -accel * burn_s / G {
                        continue;
                    }
                    let stay = (from_s, 0.5 * f64::from(after));
                    let flight = (accel, burn_s, descent);
                    let (what, log, top_m) = held((0.5, step_m), flight, stay, 0.25);
                    if let Some(high_m) = within_bound(&what, &log, top_m) {
                        read += 1;
                        over += u32::from(top_m > high_m);
                    }
                    all += 1;
                }
            }
        }
    }
    println!("{read} of {all} read whole, {over} with the truth above the interval");
    assert!(read >= 100 && 10 * over <= read, "{over} of {read}");
}

/// A slow log from a table, as [`stepped`], with its step read off its heights whatever it is.
fn table(every_s: f64, step_m: f64, flight: impl Fn(f64) -> f64) -> FlightLog {
    let mut log = stepped(every_s, step_m, flight);
    log.format = LogFormat::GenericTable;
    log
}

/// A barometer whose range ends on the way up, in a log of a sample every 0.7 to 2 s with no step of its own stated. So few
/// heights are far apart: the first flight's are 0, 20, 111, 143, 121, 92, 64, 36 and 8 m. Their smallest gap, 8 m,
/// was taken for the logger's step of 1 m, and on a step of 8 m a flight may stay for 10 s. The eight samples at 143 m read
/// as the top of a flight to 255 m, within 54 m. Each of these read low past its bound.
#[test]
fn a_range_that_ends_in_a_slow_log_is_told_by_the_step_its_heights_share() {
    for ((accel, burn_s, descent), (every_s, step_m, late_s), stops_m) in [
        ((182.8133, 0.3768, 18.8558), (1.5, 1.0, 1.4822), 142.7821),
        ((180.3, 0.359, 25.0), (1.5, 1.0, 0.01), 166.5),
        ((164.0, 0.441, 20.0), (2.0, 0.0, 0.47), 187.3),
        ((49.3, 0.98, 25.0), (1.0, 0.3048, 0.28), 112.3),
        ((155.0, 0.267, 18.0), (0.7, 1.0, 0.6), 57.3),
        ((137.3, 0.416, 18.0), (2.0, 0.3048, 1.54), 91.0),
        ((84.6, 0.537, 20.0), (0.7, 0.0, 0.04), 72.3),
    ] {
        let (flown, top_m, _) = boosted(accel, burn_s, descent);
        let what = format!("{top_m:.0} m, stops at {stops_m} m, every {every_s} s to {step_m} m");
        let log = table(every_s, step_m, |t| flown(t + late_s).min(stops_m));
        assert!(!never_low(&what, &log, top_m), "{what}");
    }
}

/// The step a slow log's heights share can also let a stay pass that their smallest gap tells. One sample a second holds 3 m
/// for nine seconds of a flight to 103 m, and then 30, 11 and 0 m. Its median tops out at 11 m, a jump of 8 m. On
/// the shared step, 1 m, that is no more than twice the noise and a step, so it read as a flight to 11 m within 21. On
/// the smallest gap, 3 m, the log stays at its top to the end. So both are asked, and the apogee is a floor.
#[test]
fn a_stay_is_told_by_the_smallest_gap_where_the_shared_step_lets_it_pass() {
    let heights_m = [vec![0.0; 10], vec![3.0; 9], vec![30.0, 11.0], vec![0.0; 20]].concat();
    let mut log = log((0..).map(f64::from).zip(heights_m));
    log.format = LogFormat::GenericTable;
    assert!(!never_low("3 m held for 9 s", &log, 103.1));
}

/// Heights worked out from the pressure of a 10-bit converter lie 9 to 12 m apart, on no even step. The sensor stops at
/// 1,010.8 m on a flight to 2,295 m, between two of its counts, so half a meter of noise takes the track across one and back.
/// On a step finer than the logger's own, each crossing read as a climb or a fall, and the stay as many short ones: the
/// log read 1,015.6 m within 94.5. So did one in even steps of 8 m that writes its pad as 0 and not as 3.84 m, which the
/// other heights share no such step with: it stops at 807.84 m, and read 808 m within 69.
#[test]
fn a_range_that_ends_between_two_counts_of_a_coarse_converter_is_told() {
    const COUNT_PA: f64 = 108.6;
    let pressure = |h: f64| 101_325.0 * (1.0 - 2.255_77e-5 * h).powf(5.255_88);
    let height = |p: f64| (1.0 - (p / 101_325.0).powf(1.0 / 5.255_88)) / 2.255_77e-5;
    let counted = |h: f64| height((pressure(h) / COUNT_PA).round() * COUNT_PA);
    let (flown, top_m, _) = boosted(120.0, 1.7, 18.0);
    let stops = |stops_m: f64, written: &dyn Fn(f64) -> f64| {
        let mut seed = 1_u64;
        let mut log = log((0..1670_u32).map(|k| {
            seed = (seed * 1_103_515_245 + 12_345) % (1 << 31);
            let share = f64::from(u32::try_from(seed).unwrap()) / f64::from(1_u32 << 30) - 1.0;
            let t = f64::from(k) * 0.1;
            (t, written(flown(t).min(stops_m) + 0.5 * share))
        }));
        log.format = LogFormat::GenericTable;
        log
    };
    let ten_bits = stops(1010.8, &|h| counted(h) - counted(0.0));
    assert!(!never_low("a 10-bit converter", &ten_bits, top_m));
    let off_zero = stops(807.84, &|h| {
        (((h - 3.84) / 8.0).round() * 8.0 + 3.84).max(0.0)
    });
    assert!(!never_low("8 m, off its zero", &off_zero, top_m));
}

/// A height held in the burn, by a logger that writes 9 m steps, in 2 m of noise. The two steps tell it by different stays.
/// One leaves the fits beside the jump that ends it, 227.7 m/s and more, and the other leaves only slower ones: it read
/// 54.0 m/s within 15.1 on a flight that reached 80. A reading that either step withholds is withheld.
#[test]
fn a_speed_either_step_withholds_is_withheld() {
    let (step_m, off_m, from_s, to_s) = (9.0, 5.4, 11.9, 14.5);
    let (flown, _, _) = boosted(40.0, 2.0, 15.0);
    // Between two counts, so the noise takes it across one and back.
    let held_m = (((flown(from_s) - off_m) / step_m).floor() + 0.35) * step_m + off_m;
    let mut log = log((0..1400_u32).map(|k| {
        let t = f64::from(k) * 0.05;
        let height = if (from_s..to_s).contains(&t) {
            held_m
        } else {
            flown(t)
        };
        let noisy = height + noise(k + 9_973 * 7, 2.0);
        let count = ((noisy - off_m) / step_m + 0.5).floor();
        (t, (count * step_m + off_m).max(0.0))
    }));
    log.format = LogFormat::GenericTable;
    let read = readings::read(&log);
    climb_holds("held in the burn", &read, 80.0, LIFTOFF_S);
    assert!(read.max_speed.value().is_none(), "{:?}", read.max_speed);
}

/// A height held in the coast by a coarse sensor until the track jumps 78 m. The smallest gap between the heights is
/// 3.5 m, and by it the stay could be a flight's: the jump read as 226.9 m/s on a flight that reached 112, with the burnout
/// no sooner than 17.5 s for a true 10.8. The step they share tells the stay and reads 112.3. Where the two steps read two speeds, neither is given.
#[test]
fn two_steps_that_read_two_speeds_give_none() {
    let (step_m, off_m) = (6.5, 3.5);
    let (flown, _, _) = boosted(140.0, 0.8, 15.0);
    let mut log = log((0..1400_u32).map(|k| {
        let t = f64::from(k) * 0.05;
        let height = flown(if (16.99..18.79).contains(&t) { 17.0 } else { t });
        let count = ((height - off_m) / step_m + 0.5).floor();
        (t, (count * step_m + off_m).max(0.0))
    }));
    log.format = LogFormat::GenericTable;
    let read = readings::read(&log);
    assert!(
        withheld_as(&read.max_speed, "TrackGap"),
        "{:?}",
        read.max_speed
    );
    let burnout = read.burnout.value();
    assert!(burnout.is_none(), "{burnout:?}");
    let apogee = read.apogee.value().unwrap();
    assert!(
        (apogee.height_m - 684.4).abs() <= apogee.bound_m,
        "{apogee:?}"
    );
}

/// A slow table whose logger held the pad's height until the rocket was nearly down again holds none of the climb. Its few
/// heights, 0, 6, 16 and 27 m, share a step of 1 m, but the smallest gap between them is 6 m, and twice the noise
/// and that is more than the 16 m its median reads as the top. So nothing told that the climb was missing: a flight to 140 m read
/// as 16 m within 22, one to 101 m as 20 m within 44, and one to 110 m as 15 m within 16.
#[test]
fn a_slow_log_that_holds_none_of_its_climb_reads_no_low_apogee() {
    for (heights_m, every_s, top_m) in [
        (vec![27.0, 16.0, 6.0], 0.7, 139.7),
        (vec![24.0, 15.0, 5.0], 0.4, 110.0),
        (vec![33.0, 20.0, 7.0], 1.5, 100.7),
    ] {
        let falls_from = 24_u32;
        let mut log = log((0..60_u32).map(|k| {
            let fallen = k.checked_sub(falls_from).map(|j| j as usize);
            let height_m = fallen
                .and_then(|j| heights_m.get(j))
                .copied()
                .unwrap_or(0.0);
            (f64::from(k) * every_s, height_m)
        }));
        log.format = LogFormat::GenericTable;
        let what = format!("{heights_m:?} m every {every_s} s, of a flight to {top_m} m");
        assert!(!never_low(&what, &log, top_m), "{what}");
    }
}

/// The same slow table with nothing wrong keeps its apogee, in steps of 10 m, whole meters or feet, or on no step.
#[test]
fn a_sound_slow_log_keeps_its_apogee() {
    for (accel, burn_s, descent) in [(80.0, 1.2, 15.0), (40.0, 2.0, 20.0), (120.0, 1.0, 25.0)] {
        let (flown, top_m, _) = boosted(accel, burn_s, descent);
        for every_s in [0.5, 1.0, 1.5, 2.0] {
            for step_m in [0.0, 0.3048, 1.0, 10.0] {
                for late_s in [0.0, 0.3 * every_s, 0.6 * every_s] {
                    let what =
                        format!("{top_m:.0} m, every {every_s} s to {step_m} m, {late_s:.2} s in");
                    let log = table(every_s, step_m, |t| flown(t + late_s));
                    let read = readings::read(&log);
                    assert!(
                        withheld_as(&read.apogee, "StepTooCoarse") || never_low(&what, &log, top_m),
                        "{what}: {:?}",
                        read.apogee
                    );
                }
            }
        }
    }
}

/// A barometer whose range ends in the motor's burn holds one height from there to where the rocket falls back to it.
/// The fits beside it read the sensor as it stops, not the rocket. Burns at 40 and at 20 m/s² that reach 160 m/s,
/// stopped at 150 and at 300 m, read 98.9 m/s within 37.1 and 103.9 within 33.4. Stopped well up the coast, the speed
/// was seen and still reads.
#[test]
fn a_sensor_that_stops_in_the_burn_never_reads_a_low_top_speed() {
    let coasts_m = TOP_SPEED_M_S * TOP_SPEED_M_S / (2.0 * G);
    let (mut given, mut all) = (0, 0);
    for accel_m_s2 in [80.0, 40.0, 20.0] {
        let burn_s = TOP_SPEED_M_S / accel_m_s2;
        let burnt_m = 0.5 * TOP_SPEED_M_S * burn_s;
        let top_m = burnt_m + coasts_m;
        let top_s = LIFTOFF_S + burn_s + TOP_SPEED_M_S / G;
        let flown = |t: f64| {
            if t < LIFTOFF_S {
                0.0
            } else if t < LIFTOFF_S + burn_s {
                0.5 * accel_m_s2 * (t - LIFTOFF_S).powi(2)
            } else if t < top_s {
                top_m - 0.5 * G * (top_s - t).powi(2)
            } else {
                (top_m - fallen(t - top_s, DROGUE_M_S)).max(0.0)
            }
        };
        let in_the_burn = [20.0, 0.25 * burnt_m, 150.0, 0.9375 * burnt_m, burnt_m];
        let past_it = [10.0, 40.0, 90.0, 140.0, 240.0, 440.0, 740.0, 1_040.0];
        let stops = in_the_burn
            .into_iter()
            .chain(past_it.map(|past_m| burnt_m + past_m));
        for stops_m in stops {
            for every_s in [0.05, 0.1, 0.125] {
                for step_m in [0.0, 0.3048, 1.0] {
                    let what = format!(
                        "{accel_m_s2} m/s², stops at {stops_m} m, every {every_s} s to {step_m} m"
                    );
                    let log = stepped(every_s, step_m, |t| flown(t).min(stops_m));
                    assert!(!never_low(&what, &log, top_m), "{what}");
                    let read = readings::read(&log);
                    let reads = climb_holds(&what, &read, TOP_SPEED_M_S, LIFTOFF_S);
                    let said = format!("{what}: {:?}, {:?}", read.max_speed, read.burnout);
                    assert!(reads || for_a_gap(&read.max_speed), "{said}");
                    assert!(!reads || stops_m > burnt_m, "{said}");
                    assert!(reads || stops_m < burnt_m + 440.0, "{said}");
                    assert!(reads || read.burnout.value().is_none(), "{said}");
                    given += u32::from(reads);
                    all += 1;
                }
            }
        }
    }
    println!("{given} top speeds given of {all}");
}

/// A sensor that stops within the noise of the fall it has yet to show. Stopped at 7.6 m in a burn to 24 m/s, with up to
/// 1 m of noise, the one fit clear of the stay read 14.7 m/s within 6.1.
#[test]
fn a_sensor_that_stops_just_off_the_pad_reads_no_low_top_speed() {
    for (accel, burn_s, stops_m, every_s, step_m, draw) in [
        (40.0, 0.6, 7.6, 0.05, 1.0, 7),
        (50.0, 0.5, 6.2, 0.1, 0.3048, 2),
        (40.0, 0.5, 8.5, 0.1, 1.0, 4),
    ] {
        let (flown, _, _) = boosted(accel, burn_s, 5.0);
        let samples = (0..).map(|k: u32| (f64::from(k) * every_s, noise(k + 9_973 * draw, 1.0)));
        let mut log = log(samples.take_while(|(t, _)| *t < 260.0).map(|(t, noise)| {
            let height = flown(t).min(stops_m) + noise;
            (t, (height / step_m).round() * step_m)
        }));
        log.format = LogFormat::GenericTable;
        let speed = readings::read(&log).max_speed;
        assert!(
            for_a_gap(&speed),
            "{accel} m/s² to {stops_m} m: {speed:?} of {} m/s",
            accel * burn_s
        );
    }
}

/// Two motors, the second lit and burnt out while the sensor holds one height, with no sample lost. The heights climb
/// further across the stay than a coast could, so the rocket may have gone faster there than they show.
#[test]
fn a_motor_that_burns_while_the_sensor_holds_withholds_the_top_speed() {
    let (accel, first_s, coasts_s, second_s) = (60.0, 1.5, 4.0, 0.6);
    let lit_s = LIFTOFF_S + first_s + coasts_s;
    let out_s = lit_s + second_s;
    let (burnt_m, burnt_m_s) = (0.5 * accel * first_s * first_s, accel * first_s);
    let (lit_m, lit_m_s) = (
        burnt_m + burnt_m_s * coasts_s - 0.5 * G * coasts_s * coasts_s,
        burnt_m_s - G * coasts_s,
    );
    let (out_m, out_m_s) = (
        lit_m + lit_m_s * second_s + 0.5 * accel * second_s * second_s,
        lit_m_s + accel * second_s,
    );
    let (top_m, top_s) = (out_m + out_m_s * out_m_s / (2.0 * G), out_s + out_m_s / G);
    let flown = |t: f64| {
        if t < LIFTOFF_S {
            0.0
        } else if t < LIFTOFF_S + first_s {
            0.5 * accel * (t - LIFTOFF_S).powi(2)
        } else if t < lit_s {
            lit_m + lit_m_s * (t - lit_s) - 0.5 * G * (t - lit_s).powi(2)
        } else if t < out_s {
            lit_m + lit_m_s * (t - lit_s) + 0.5 * accel * (t - lit_s).powi(2)
        } else if t < top_s {
            top_m - 0.5 * G * (top_s - t).powi(2)
        } else {
            (top_m - fallen(t - top_s, DROGUE_M_S)).max(0.0)
        }
    };
    for step_m in [0.3048, 1.0] {
        let whole = readings::read(&stepped(0.05, step_m, flown));
        assert!(climb_holds("whole", &whole, burnt_m_s, LIFTOFF_S));
        for past_s in [0.3, 1.0] {
            let holds_s = lit_s - 1.0..out_s + past_s;
            let log = stepped(0.05, step_m, |t| {
                flown(if holds_s.contains(&t) {
                    holds_s.start
                } else {
                    t
                })
            });
            let speed = readings::read(&log).max_speed;
            assert!(for_a_gap(&speed), "{step_m} m, {holds_s:?}: {speed:?}");
        }
    }
}

/// The bound of a log with nothing wrong at its top, by the page's own sum of terms, but for the pad's error, which is
/// the log's own and up to 2 m. No number, which no bound equals or passes, where the apogee isn't read.
fn page_bound_m(read: &Readings, every_s: f64) -> f64 {
    let (Some(apogee), Some(window_s), Some(step_m)) =
        (read.apogee.value(), read.median_window_s, read.step_m)
    else {
        return f64::NAN;
    };
    let half = (0.5 * window_s / every_s).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small count of samples, not negative, converts exactly"
    )]
    let peak_m = readings::peak_bound_m(half as usize, every_s);
    (readings::TEMPERATURE_SHARE + readings::barometer_gain_share(apogee.height_m))
        * apogee.height_m
        + readings::NOISE_M
        + readings::DRIFT_M_PER_S * apogee.time_s
        + 2.0 * step_m
        + peak_m
}

/// A file of a million samples that rises 10 m in all, and one that rises at 1 m/s: each new highest height
/// asks how long the track stayed near it, and a walk back at each would take days. It is read about as fast as a
/// steady climb of as many samples.
#[test]
fn a_long_slow_rise_is_read_in_one_pass() {
    let read = |rises: &dyn Fn(f64) -> f64| {
        let log = log((0..1_000_000_u32)
            .map(|k| f64::from(k) * 0.002)
            .map(|t| (t, rises(t))));
        #[expect(
            clippy::disallowed_types,
            reason = "how long the reading takes is what is tested, and no reading depends on it"
        )]
        let began = std::time::Instant::now();
        let _ = readings::read(&log);
        began.elapsed().as_secs_f64()
    };
    let steady_s = read(&|t| 40.0 * t);
    let creeps: [Height; 4] = [
        &|t| 0.005 * t,
        &|t| t,
        // In stairs of 2 m, each a stay of 2 s and a jump.
        &|t| 2.0 * (0.5 * t).floor(),
        // The same, dipping a little under each stair.
        &|t| 2.0 * (0.5 * t).floor() + 0.4 * (40.0 * t).sin(),
    ];
    for (k, creep) in creeps.into_iter().enumerate() {
        let took_s = read(creep);
        assert!(
            took_s < 10.0 * steady_s + 30.0,
            "rise {k}: {took_s:.1} s, a steady climb {steady_s:.1} s"
        );
    }
}

/// How long a stay is told from: the page's 1.4, 2.1 and 9.4 s in steps of 1 ft, 1 m and 10 m. Each is
/// `√(2d/g) + d/3 + 0.3`, `d` two steps and 1 m. A track that stops 50 m under its top, stays and falls on
/// at 20 m/s spends 0.1 to 1.2 s more within a step and 1 m of the height it stops at.
#[test]
fn a_stay_is_told_by_how_long_a_flight_could_make_it() {
    for (step_m, short_s, long_s) in [(0.3048, 1.0, 1.5), (1.0, 1.8, 2.3), (10.0, 7.5, 9.5)] {
        let stop_m = apogee_m() - 50.0;
        let stops_s = apogee_s() - (2.0 * 50.0 / G).sqrt();
        let read = |stay_s: f64| {
            readings::read(&stepped(0.05, step_m, |t| {
                if t < stops_s {
                    flight(t)
                } else {
                    (stop_m - 20.0 * (t - stops_s - stay_s).max(0.0)).max(0.0)
                }
            }))
        };
        let short = read(short_s);
        let bound_m = short.apogee.value().unwrap().bound_m;
        let page_m = page_bound_m(&short, 0.05);
        assert!(
            (page_m - 1e-6..page_m + 2.0 + 1e-6).contains(&bound_m),
            "{step_m} m, {short_s} s: {bound_m} of {page_m}"
        );
        let long = read(long_s);
        assert!(
            for_a_gap(&long.apogee)
                || long.apogee.value().unwrap().bound_m > page_bound_m(&long, 0.05) + 5.0,
            "{step_m} m, {long_s} s: {:?}",
            long.apogee
        );
    }
}

/// A top's own flat run isn't a stuck sensor: heights in steps of up to 10 m, half a sample a second, noise,
/// a canopy that lets the rocket down at 3 m/s from the top, a low flight. Each keeps the bound a log with
/// nothing wrong has, by the page's own sum of terms.
#[test]
fn a_whole_top_keeps_its_bound() {
    let slow_canopy = |t: f64| {
        let fall = t - apogee_s();
        if fall < 0.0 {
            flight(t)
        } else {
            apogee_m() - fallen(fall, 3.0)
        }
    };
    // A short delay: the canopy opens at 15 m/s on the way up and stops the climb within a second.
    let early = |t: f64| {
        let opens_s = apogee_s() - 15.0 / G;
        let on = t - opens_s;
        if on < 0.0 {
            flight(t)
        } else {
            // From 15 m/s up to 5 m/s down, with a time constant of 0.3 s.
            flight(opens_s) - 5.0 * on + 20.0 * 0.3 * (1.0 - (-on / 0.3).exp())
        }
    };
    let low = low_flight(4.0);
    let flights: [(&str, Height, f64); 4] = [
        ("high", &flight, apogee_m()),
        ("slow canopy", &slow_canopy, apogee_m()),
        ("early canopy", &early, f64::NAN),
        ("low", &low, 10.0 * G),
    ];
    for (name, flown, top_m) in flights {
        for every_s in [0.01, 0.05, 0.2, 0.5, 1.0, 2.0] {
            for step_m in [0.0, 0.3048, 1.0, 3.0, 10.0] {
                for noise_m in [0.0, 1.0, 3.0] {
                    let what =
                        format!("{name}, every {every_s} s, to {step_m} m, {noise_m} m of noise");
                    let log = stepped(every_s, step_m, |t| {
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "a small count of samples, not negative, converts exactly"
                        )]
                        let k = (t / every_s).round() as u32;
                        flown(t) + noise(k, noise_m)
                    });
                    let read = readings::read(&log);
                    // One is at its top a sample after the pad, as a log that holds none of the climb is, and nothing
                    // tells the two apart. Others are withheld for their pad, their step or their noise, as they were.
                    let one_sample = name == "low" && every_s > 1.5 && step_m > 5.0;
                    assert!(
                        one_sample || !for_a_gap(&read.apogee),
                        "{what}: {:?}",
                        read.apogee
                    );
                    let Some(apogee) = read.apogee.value() else {
                        continue;
                    };
                    let least = page_bound_m(&read, every_s);
                    // The pad's error is the log's own.
                    let pad_m = read.pad_bound_m.unwrap();
                    assert!(
                        (least - 1e-6..least + pad_m + 1e-6).contains(&apogee.bound_m),
                        "{what}: {} of {least}, with {pad_m} of the pad's",
                        apogee.bound_m
                    );
                    if top_m.is_finite() {
                        assert!(
                            (apogee.height_m - top_m).abs() <= apogee.bound_m,
                            "{what}: {apogee:?}"
                        );
                    }
                }
            }
        }
    }
}

/// A log that slows down before its top: 100 samples a second to 6 s before it, and 2 after. The median took
/// 15 samples either side there too, 7.5 s, and read the 1,465 m top 60 m low, a 98 m one 37 m low within 10.
/// The top is the flight's own closed form.
#[test]
fn a_log_that_slows_before_the_top_holds_the_apogee() {
    let low = low_flight(6.0);
    let mut slowed = 0;
    let flights: [(Height, f64, f64); 2] =
        [(&flight, apogee_m(), apogee_s()), (&low, 10.0 * G, 10.0)];
    for (flown, top_m, top_s) in flights {
        for (up_s, down_s) in [
            (0.01, 0.1),
            (0.01, 0.2),
            (0.01, 0.5),
            (0.01, 1.0),
            (0.02, 0.5),
            (0.02, 1.0),
            (0.05, 0.5),
            (0.05, 1.0),
            (0.2, 1.0),
            (0.2, 2.0),
            (0.5, 2.0),
        ] {
            for before_s in [0.3, 0.7, 1.3, 2.0, 3.0, 4.0, 6.0] {
                for noise_m in [0.0, 0.5] {
                    let what = format!(
                        "{top_m:.0} m, {up_s} s to {down_s} s, {before_s} s before, {noise_m}"
                    );
                    let slows_s = top_s - before_s;
                    let fast = (0..)
                        .map(|k| f64::from(k) * up_s)
                        .take_while(|t| *t < slows_s);
                    let slow = (0..)
                        .map(|k| slows_s + f64::from(k) * down_s)
                        .take_while(|t| *t < 130.0);
                    let rows = fast
                        .chain(slow)
                        .zip(0_u32..)
                        .map(|(t, k)| (t, flown(t) + noise(k, noise_m)));
                    let read = readings::read(&log(rows));
                    let given = apogee_in_bounds(&what, &read, top_m, top_s);
                    assert!(given, "{what}: {:?}", read.apogee);
                    let apogee = read.apogee.value().unwrap();
                    let height_m = apogee.height_interval_m.unwrap();
                    assert!(
                        height_m.low <= top_m && top_m <= height_m.high,
                        "{what}: {height_m:?}"
                    );
                    // Where most of the log is at the slower rate, it is that log's own, and the time has the
                    // interval of any log so slow: a 90% one, at a phase that puts the top on a sample.
                    if (read.sample_interval_s.unwrap() - up_s).abs() < 1e-6 {
                        let time_s = apogee.time_interval_s.unwrap();
                        assert!(
                            time_s.low <= top_s && top_s <= time_s.high,
                            "{what}: {time_s:?}, true {top_s:.2}"
                        );
                        slowed += 1;
                    }
                    // Low by no more than the median's own term, but for the noise: so too where the windows stay
                    // by count, as from 0.01 to 0.1 s, 0.3 s before the top. The 16 samples nearest it reach
                    // 0.39 s from it, and g 0.39²/2 is 0.75 m.
                    let low_m = top_m - apogee.height_m;
                    let most_m = read.peak_bound_m.unwrap() + noise_m;
                    assert!(
                        low_m <= most_m + 1e-6,
                        "{what}: {low_m:.2} m low of {most_m:.2}"
                    );
                }
            }
        }
    }
    assert!(slowed > 200, "{slowed} of 308 slow by their own interval");
}

/// The page's flight: from 100 samples a second to 10, 0.3 s before its top at 28.32 s, with noise. The median's highest
/// sample is 0.36 s early, and the time's interval, its shares fitted on logs that don't slow, ended at 28.24 s.
#[test]
fn a_slowing_logs_time_interval_reaches_as_far_as_its_samples() {
    let slows_s = apogee_s() - 0.3;
    let fast = (0..)
        .map(|k| f64::from(k) * 0.01)
        .take_while(|t| *t < slows_s);
    let slow = (0..)
        .map(|k| slows_s + f64::from(k) * 0.1)
        .take_while(|t| *t < 130.0);
    let rows = fast
        .chain(slow)
        .zip(0_u32..)
        .map(|(t, k)| (t, flight(t) + noise(k, 0.5)));
    let read = readings::read(&log(rows));
    let apogee = read.apogee.value().unwrap();
    let interval = apogee.time_interval_s.unwrap();
    assert!((apogee_s() - 28.315).abs() < 0.001);
    assert!((apogee.time_s - 27.96).abs() < 0.006, "{apogee:?}");
    assert!((interval.high - 28.63).abs() < 0.006, "{interval:?}");
    // The highest sample may as well stand that long after the top.
    let (before, after) = (apogee.time_s - interval.low, interval.high - apogee.time_s);
    assert!((before - after).abs() < 1e-9, "{interval:?}");
}

/// A flight to 24.4 m, logged 20 times a second until 1.5 s before its top and every 2 s after. The median may lose 19.6 m
/// there, `g 2²/2`, and the gap beside the top hides 8.0 m more. The height's interval reaches over the reading by both,
/// and its bound holds both on top of the other terms.
#[test]
fn a_slowing_logs_height_interval_reaches_as_high_as_its_median_may_lose() {
    let (flown, _, top_s) = boosted(50.0, 0.4, 6.0);
    let slows_s = top_s - 1.5;
    let fast = (0..)
        .map(|k| f64::from(k) * 0.05)
        .take_while(|t| *t < slows_s);
    let slow = (0..)
        .map(|k| slows_s + f64::from(k) * 2.0)
        .take_while(|t| *t < 60.0);
    let mut log = log(fast.chain(slow).map(|t| (t, flown(t))));
    log.format = LogFormat::GenericTable;
    let read = readings::read(&log);
    let (apogee, lost_m) = (read.apogee.value().unwrap(), read.peak_bound_m.unwrap());
    let over_m = apogee.height_interval_m.unwrap().high - apogee.height_m;
    assert!((lost_m - 2.0 * G).abs() < 1e-6, "{lost_m}");
    assert!(
        (over_m - lost_m - 8.04).abs() < 0.01,
        "{over_m} over, {apogee:?}"
    );
    let share = readings::TEMPERATURE_SHARE + readings::barometer_gain_share(apogee.height_m);
    let own_m = share * apogee.height_m
        + readings::NOISE_M
        + readings::DRIFT_M_PER_S * apogee.time_s
        + 2.0 * read.step_m.unwrap()
        + lost_m;
    // The pad's own error is up to 2 m more.
    let more_m = apogee.bound_m - own_m;
    assert!((8.0..10.1).contains(&more_m), "{more_m} over {own_m}");
}

/// A log slows from 100 samples a second to 2, a fifth of a second before its top. The median's highest sample may stand
/// 4 s off it. The time's interval reached that far, and its bound no further than 1.4 s. A bound is never under its interval.
#[test]
fn a_slowing_logs_time_bound_reaches_as_far_as_its_interval() {
    let mut widest_s = 0.0_f64;
    for slow_s in [0.1, 0.5, 1.0] {
        for before_s in [0.0, 0.2, 0.5, 1.0, 2.0] {
            for step_m in [0.0, 1.0] {
                let what = format!("every {slow_s} s from {before_s} s before, to {step_m} m");
                let slows_s = apogee_s() - before_s;
                let fast = (0..)
                    .map(|k| f64::from(k) * 0.01)
                    .take_while(|t| *t < slows_s);
                let slow = (0..)
                    .map(|k| slows_s + f64::from(k) * slow_s)
                    .take_while(|t| *t < 130.0);
                let round = |h: f64| {
                    if step_m > 0.0 {
                        (h / step_m).round() * step_m
                    } else {
                        h
                    }
                };
                let mut log = log(fast.chain(slow).map(|t| (t, round(flight(t)))));
                log.format = LogFormat::GenericTable;
                let read = readings::read(&log);
                let Some(apogee) = read.apogee.value() else {
                    assert!(for_a_gap(&read.apogee), "{what}: {:?}", read.apogee);
                    continue;
                };
                let interval = apogee.time_interval_s.unwrap();
                let reach_s = (apogee.time_s - interval.low).max(interval.high - apogee.time_s);
                assert!(apogee.time_bound_s >= reach_s - 1e-9, "{what}: {apogee:?}");
                assert!(
                    (apogee.time_s - apogee_s()).abs() <= apogee.time_bound_s,
                    "{what}: {apogee:?}"
                );
                widest_s = widest_s.max(reach_s);
            }
        }
    }
    println!("the widest reaches {widest_s:.2} s");
    assert!(widest_s > 2.0, "{widest_s}");
}

/// A log that slows just off the pad, so that its few slow samples hold the whole flight: 200 a second to 0.3 s
/// after liftoff, then one a second. The median by count rose only after the true top. A 366 m flight read 124 m
/// within 13, a floor, and with its windows set by the rate there from that rise on, 224 m within 24, whole.
#[test]
fn a_log_that_slows_off_the_pad_never_reads_low() {
    let (mut whole, mut all) = (0, 0);
    for (burn_s, descent) in [
        (0.45, 8.0),
        (0.6, 8.0),
        (0.73, 20.0),
        (1.0, 20.0),
        (1.5, 25.0),
    ] {
        let (flown, top_m, top_s) = thrown(burn_s, descent);
        let lands_s = top_s + top_m / descent;
        for up_s in [0.005, 0.01, 0.02] {
            for down_s in [0.3, 0.5, 1.0, 2.0] {
                for after_s in [-0.5, 0.1, 0.3, 0.5, 0.7, 1.0, 1.4, 2.0, 3.0] {
                    for tail_s in [0.0, 5.0, 15.0, 30.0] {
                        let what = format!(
                            "{top_m:.0} m, {up_s} s to {down_s} s, {after_s} s after liftoff, {tail_s} s on the ground"
                        );
                        let slows_s = 10.0 + after_s;
                        let fast = (0..)
                            .map(|k| f64::from(k) * up_s)
                            .take_while(|t| *t < slows_s);
                        let slow = (0..)
                            .map(|k| slows_s + f64::from(k) * down_s)
                            .take_while(|t| *t < lands_s + tail_s);
                        let log = log(fast.chain(slow).map(|t| (t, flown(t))));
                        whole += u32::from(never_low(&what, &log, top_m));
                        all += 1;
                    }
                }
            }
        }
    }
    println!("{whole} of {all} read whole");
    assert!(whole > 1_000, "{whole} of {all}");
}

/// A logger that slows from 100 samples a second to 10 at apogee, as AltOS does, with a charge 1 s later that
/// lifts its heights 15 m for 0.3 s: the median still sets the jolt aside, and the apogee is what it was. The
/// 15 samples nearest one just past the top reach 0.22 s from it, and half an interval is 0.05 s. So the median can
/// read a coast `g 0.27²/2`, 0.36 m, low, and no jolt adds to it.
#[test]
fn a_charge_after_a_log_slows_at_its_top_is_no_top() {
    for after_s in [0.5, 1.0, 1.5] {
        let jolted = |t: f64| {
            let on = t - apogee_s() - after_s;
            flight(t) + if (0.0..0.3).contains(&on) { 15.0 } else { 0.0 }
        };
        let fast = (0..)
            .map(|k| f64::from(k) * 0.01)
            .take_while(|t| *t < apogee_s());
        let slow = (0..)
            .map(|k| apogee_s() + f64::from(k) * 0.1)
            .take_while(|t| *t < 130.0);
        let read = readings::read(&log(fast.chain(slow).map(|t| (t, jolted(t)))));
        let apogee = read.apogee.value().unwrap();
        assert!(
            (apogee.height_m - apogee_m()).abs() < 0.5,
            "{after_s}: {apogee:?}"
        );
        let peak_m = read.peak_bound_m.unwrap();
        assert!(
            apogee_m() - apogee.height_m <= peak_m && peak_m < 0.36,
            "{after_s}: {peak_m}"
        );
    }
}

/// A light rocket under a canopy in rising air hangs at one height near its top, or on the way down, as a stuck
/// sensor would. A whole top may then have a wider bound or none given, but never a wrong one. And the leg's
/// mean, slowed by the hang, is no landing speed: at 3 m/s after 30 s of lift it reads 1.6.
#[test]
fn a_light_rocket_hanging_in_lift_never_reads_low() {
    let climb = low_flight(4.0);
    let (mut tops, mut rates, mut all) = (0, 0, 0);
    for lands_m_s in [2.0, 3.0, 5.0] {
        for from_m in [0.0, 20.0, 60.0] {
            for hangs_s in [2.0, 5.0, 10.0, 30.0] {
                for up_m_s in [-0.3, 0.0, 0.3] {
                    for (every_s, step_m) in
                        [(0.05, 0.0), (0.05, 0.3048), (0.2, 0.3048), (0.1, 1.0)]
                    {
                        let what = format!(
                            "{lands_m_s} m/s, {hangs_s} s at {up_m_s} m/s from {from_m} m down, every {every_s} s to {step_m} m"
                        );
                        let hangs_at_s = 10.0 + from_m / lands_m_s;
                        let hung_m = 10.0 * G - from_m;
                        let flown = |t: f64| {
                            let hang = t - hangs_at_s;
                            if t < 10.0 {
                                climb(t)
                            } else if hang < 0.0 {
                                10.0 * G - lands_m_s * (t - 10.0)
                            } else if hang < hangs_s {
                                hung_m + up_m_s * hang
                            } else {
                                (hung_m + up_m_s * hangs_s - lands_m_s * (hang - hangs_s)).max(0.0)
                            }
                        };
                        let top_m = (10.0 * G).max(hung_m + up_m_s * hangs_s);
                        let log = stepped(every_s, step_m, flown);
                        let read = readings::read(&log);
                        all += 1;
                        if let Some(apogee) = read.apogee.value() {
                            tops += 1;
                            let high_m = apogee.height_interval_m.unwrap().high;
                            assert!(
                                (apogee.height_m - top_m).abs() <= apogee.bound_m
                                    && top_m <= high_m,
                                "{what}: {top_m} of {apogee:?}"
                            );
                            let smoothed = smoother::smooth(&log).unwrap();
                            let smoothed_m = smoothed.at(smoothed.apogee_time_s).unwrap().height_m;
                            assert!(
                                (smoothed_m - top_m).abs() <= apogee.bound_m,
                                "{what}: {smoothed_m}"
                            );
                        }
                        if let Some(main) = read.main_descent.value() {
                            rates += 1;
                            let last_s = (hung_m + up_m_s * hangs_s) / lands_m_s;
                            let hidden_m_s =
                                (2.0 * readings::NOISE_M + 2.0 * step_m + 2.0) / last_s;
                            assert!(
                                main.rate_m_s + main.bound_m_s + hidden_m_s >= lands_m_s,
                                "{what}: {main:?}"
                            );
                        }
                    }
                }
            }
        }
    }
    println!("{tops} apogees and {rates} rates given of {all}");
    // It fails if the reader comes to withhold most of the tops, or all of the rates.
    assert!(tops > 150 && rates > 0, "{tops}, {rates} of {all}");
}

/// A log whose first samples are in the climb, at one or two a second: a median seconds wide levels them,
/// and they aren't the pad.
#[test]
fn a_slow_log_that_starts_in_the_climb_holds_no_pad() {
    let rocket = Rocket {
        burns: &[(0.0, 0.6, 133.6)],
        terminal_m_s: 159.0,
        drogue_m_s: 23.0,
        main_m_s: 7.0,
        main_m: 120.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    let mut given = 0;
    for every_s in [0.5, 1.0] {
        for late in 1..14 {
            let from_s = LIFTOFF_S + 0.5 * f64::from(late);
            let log = flown.log(every_s, 60.0, (-1.0, from_s), 1.0, |k, _| 0.5 * noise_m(k));
            let read = readings::read(&log);
            let what = format!("{every_s} s apart from {from_s} s: {:?}", read.apogee);
            let apogee = read.apogee.value().map(|a| (a.height_m, a.bound_m));
            given += usize::from(holds(&what, apogee, apogee.is_none(), flown.apogee_m));
            let liftoff = read.liftoff.value().map(|l| (l.time_s, l.bound_s));
            holds(&what, liftoff, liftoff.is_none(), LIFTOFF_S);
        }
    }
    println!("{given} of 26 apogees given");
    assert!(given > 10, "{given}");
}

/// A log that starts after burnout never saw the top speed. With noise the speed it starts at isn't its
/// highest fit, which comes later.
#[test]
fn a_log_that_starts_after_the_top_speed_gives_none() {
    let rocket = Rocket {
        burns: &[(0.0, 1.4, 116.9)],
        terminal_m_s: 76.0,
        drogue_m_s: 15.0,
        main_m_s: 7.5,
        main_m: 100.0,
        ground_m: 0.0,
    };
    let flown = rocket.flown();
    for (every_s, seed) in [
        (0.05, 0),
        (0.1, 0),
        (0.1, 5_000),
        (0.1, 10_000),
        (0.1, 15_000),
    ] {
        for late in 0..40 {
            let from_s = LIFTOFF_S + 1.5 + 0.1 * f64::from(late);
            let log = flown.log(every_s, 60.0, (-1.0, from_s), 1.0, |k, _| {
                3.0 * noise_m(k + seed)
            });
            let read = readings::read(&log);
            let what = format!("{every_s} s apart from {from_s} s: {:?}", read.max_speed);
            let speed = read.max_speed.value().map(|v| (v.speed_m_s, v.bound_m_s));
            holds(&what, speed, speed.is_none(), flown.top_speed_m_s);
        }
    }
}

/// The whole flight's log with its sensor stopped from `from_s` for `held_s`: it holds the height it had, or wanders
/// off it by up to `wander_m`.
fn stopped(
    (every_s, step_m): (f64, f64),
    (from_s, held_s): (f64, f64),
    wander_m: f64,
    flight: impl Fn(f64) -> f64,
) -> FlightLog {
    stepped(every_s, step_m, |t| {
        if (from_s..from_s + held_s).contains(&t) {
            flight(from_s) - wander_m * (0.7 * (t - from_s)).sin().abs()
        } else {
            flight(t)
        }
    })
}

/// `log` without its rows between two times, its format kept.
fn less(log: &FlightLog, (from_s, to_s): (f64, f64)) -> FlightLog {
    let mut less = log.clone();
    let rows = log.time_s.iter().zip(&log.altitude_m);
    (less.time_s, less.altitude_m) = rows.filter(|(t, _)| !(from_s < **t && **t < to_s)).unzip();
    less
}

/// Holds both canopies' rates and the main's opening to the truth, or withheld, but never read as one canopy.
/// Returns how many of the two rates were given.
fn canopies_hold(what: &str, read: &Readings, rates_m_s: (f64, f64), opened: (f64, f64)) -> usize {
    let mut given = 0;
    for (leg, truth) in [
        (&read.drogue_descent, rates_m_s.0),
        (&read.main_descent, rates_m_s.1),
    ] {
        let rate = leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
        let hidden = rate.is_none() && leg.reason() != Some(readings::Reason::OneCanopy);
        let what = format!("{what}: {leg:?}");
        given += usize::from(holds(&what, rate, hidden, truth));
    }
    let (opened_s, opened_m) = opened;
    if let Some(opening) = read.main_descent.value().and_then(|leg| leg.opening) {
        let what = format!("{what}: {opening:?}");
        let time = Some((opening.time_s, opening.bound_s));
        holds(&what, time, false, opened_s);
        let past_m = opening.height_m - opened_m;
        assert!(
            past_m < 25.0 && (opening.height_is_floor || past_m > -25.0),
            "{what}"
        );
    }
    given
}

/// A sensor that stops under a canopy and reads right again further down (#2217). Its stay read as the main's descent:
/// the main at 16.0 m/s within 1.3 of a true 6, and its opening hundreds of meters too high, with nothing said. Over
/// stops of 2 s and more, begun every 2.3 s from apogee to just before landing, each canopy's rate and the opening
/// hold the truth or are withheld. So they are where the log loses its samples for a while as the stop ends.
#[test]
fn a_sensor_that_stops_on_the_way_down_reads_no_canopy_past_its_bound() {
    let opened = (apogee_s() + main_after_s(), MAIN_M);
    let rates = ((apogee_m() - MAIN_M) / main_after_s(), MAIN_M_S);
    for lost_s in [0.0, 3.0, 12.0] {
        let (mut given, mut asked) = (0, 0);
        for logger in [(0.05, 0.0), (0.05, 0.3048), (0.2, 0.3048), (0.1, 1.0)] {
            for held_s in [2.0, 3.0, 5.0, 10.0, 20.0, 45.0] {
                for wander_m in [0.0, 0.8] {
                    let mut from_s = apogee_s();
                    while from_s + held_s + lost_s < landing_s() - 3.0 {
                        let what = format!(
                            "{logger:?}, {held_s} s from {from_s:.1} s, {wander_m}, then {lost_s} s lost"
                        );
                        let log = stopped(logger, (from_s, held_s), wander_m, flight);
                        // The last sample before the reading comes right is stuck.
                        let ends_s = from_s + held_s - 0.5 * logger.0;
                        let read = readings::read(&less(&log, (ends_s, ends_s + lost_s)));
                        // A sensor that wanders from the top on makes a top no coast leads to, so nothing is read.
                        if !withheld_as(&read.apogee, "SlowerThanFreeCoast") {
                            apogee_in_bounds(&what, &read, apogee_m(), apogee_s());
                        }
                        given += canopies_hold(&what, &read, rates, opened);
                        asked += 2;
                        from_s += 2.3;
                    }
                }
            }
        }
        println!(
            "{given} of {asked} legs with a sensor stopped in the descent, then {lost_s} s lost, given"
        );
        assert!(
            2 * given > asked && (lost_s > 0.0 || 10 * given > 9 * asked),
            "{given} of {asked}"
        );
    }
}

/// A flight of two canopies: off the pad at 10 s at `accel_m_s2` for `burn_s`, then a coast, with a steady fall nose first at
/// `coasts_m_s` where there is one, a drogue, and a main from `main_m`.
struct TwoCanopies {
    accel_m_s2: f64,
    burn_s: f64,
    coasts_m_s: Option<f64>,
    drogue_m_s: f64,
    main_m_s: f64,
    main_m: f64,
}

impl TwoCanopies {
    /// The height and speed at burnout.
    fn burnt(&self) -> (f64, f64) {
        let speed = self.accel_m_s2 * self.burn_s;
        (0.5 * speed * self.burn_s, speed)
    }

    /// How high the coast is `t` after burnout. With a steady fall `v`, its speed is `v tan(φ - g t/v)`.
    fn coast(&self, t: f64) -> f64 {
        let (burnt_m, speed) = self.burnt();
        self.coasts_m_s
            .map_or(burnt_m + speed * t - 0.5 * G * t * t, |v| {
                let at = (speed / v).atan();
                burnt_m + v * v / G * ((at - G * t / v).cos() / at.cos()).ln()
            })
    }

    /// The top's height and time.
    fn top(&self) -> (f64, f64) {
        let (_, speed) = self.burnt();
        let coasts_s = self
            .coasts_m_s
            .map_or(speed / G, |v| (speed / v).atan() * v / G);
        (self.coast(coasts_s), 10.0 + self.burn_s + coasts_s)
    }

    fn opens_s(&self) -> f64 {
        let (top_m, top_s) = self.top();
        top_s + (top_m - self.main_m) / self.drogue_m_s + 0.5 * self.drogue_m_s / G
    }

    fn lands_s(&self) -> f64 {
        self.opens_s() + self.main_m / self.main_m_s
    }

    /// Each leg's rate, its height over its time.
    fn rates_m_s(&self) -> (f64, f64) {
        let (top_m, top_s) = self.top();
        (
            (top_m - self.main_m) / (self.opens_s() - top_s),
            self.main_m_s,
        )
    }

    fn at(&self, t: f64) -> f64 {
        let (top_m, top_s) = self.top();
        if t < 10.0 {
            0.0
        } else if t < 10.0 + self.burn_s {
            0.5 * self.accel_m_s2 * (t - 10.0).powi(2)
        } else if t < top_s {
            self.coast(t - 10.0 - self.burn_s)
        } else if t < self.opens_s() {
            top_m - fallen(t - top_s, self.drogue_m_s)
        } else {
            (self.main_m - self.main_m_s * (t - self.opens_s())).max(0.0)
        }
    }
}

/// A sensor that stops for a second or two under a canopy (#2234). One between the two canopies' speeds read the main as
/// opened at 161 m, of a true 100, at 8.8 m/s within 1.1 of a true 6. Another, just before landing, read the opening 23 s
/// late. Neither said so. On those two flights and one more, over stops
/// of 1 to 2 s begun every 1.1 s from the top to the ground, both canopies' rates and the opening hold the truth or are
/// withheld.
#[test]
fn a_short_stop_on_the_way_down_reads_no_canopy_past_its_bound() {
    let high = TwoCanopies {
        accel_m_s2: 120.0,
        burn_s: 1.2,
        coasts_m_s: None,
        drogue_m_s: 30.0,
        main_m_s: 6.0,
        main_m: 100.0,
    };
    let late = TwoCanopies {
        accel_m_s2: 80.0,
        burn_s: 2.0,
        coasts_m_s: Some(120.0),
        drogue_m_s: 20.0,
        main_m_s: 6.0,
        main_m: 150.0,
    };
    let near = TwoCanopies {
        accel_m_s2: 60.0,
        burn_s: 1.5,
        coasts_m_s: Some(80.0),
        drogue_m_s: 14.0,
        main_m_s: 5.0,
        main_m: 60.0,
    };
    let holds = |what: &str, flown: &TwoCanopies, logger, stop: (f64, f64)| {
        let log = stopped(logger, stop, 0.0, |t| flown.at(t));
        let opened = (flown.opens_s(), flown.main_m);
        let what = format!("{what}, {logger:?}, {:.2} s from {:.2} s", stop.1, stop.0);
        canopies_hold(&what, &readings::read(&log), flown.rates_m_s(), opened)
    };
    // Those two.
    holds("too high", &high, (0.2, 0.83), (60.18, 2.0));
    holds("too late", &late, (0.2, 0.304_8), (85.65, 1.5));
    let (mut given, mut asked) = (0, 0);
    for (what, flown) in [("high", &high), ("late", &late), ("near", &near)] {
        for logger in [
            (0.05, 0.0),
            (0.05, 0.304_8),
            (0.1, 1.0),
            (0.2, 0.304_8),
            (0.2, 0.83),
        ] {
            for held_s in [1.0, 1.2, 1.5, 2.0] {
                let mut from_s = flown.top().1;
                while from_s < flown.lands_s() {
                    given += holds(what, flown, logger, (from_s, held_s));
                    asked += 2;
                    from_s += 1.1;
                }
            }
        }
    }
    println!("{given} of {asked} legs with a sensor stopped for a second or two given");
    assert!(10 * given > 9 * asked, "{given} of {asked}");
}

/// A short stop begun up to 3 s before the main opens, under a drogue about 1.6 times as fast as the main. The rate's running
/// median put the opening before the stop, and nothing there said that the stop may hide it: on an invented flight whose main
/// opened at 150 m it read as opened at 195.7 m, past its time's bound, with no floor said. So it did where the samples were lost.
/// A floor stands no more than 7 m too high.
#[test]
fn a_short_stop_just_before_the_opening_reads_none_too_high() {
    let (mut given, mut asked, mut ones, mut floors) = (0, 0, 0, 0);
    for (drogue_m_s, main_m_s) in [(13.0, 8.0), (14.0, 8.5), (14.5, 9.0), (15.5, 9.5)] {
        let flown = TwoCanopies {
            accel_m_s2: 80.0,
            burn_s: 1.5,
            coasts_m_s: None,
            drogue_m_s,
            main_m_s,
            main_m: 150.0,
        };
        for logger in [(0.05, 0.304_8), (0.05, 1.0), (0.1, 0.304_8), (0.2, 0.304_8)] {
            for held_s in [1.0, 1.5, 2.0] {
                for before in 0..=12 {
                    let from_s = flown.opens_s() - 0.25 * f64::from(before);
                    for lost in [false, true] {
                        let log = if lost {
                            less(
                                &stepped(logger.0, logger.1, |t| flown.at(t)),
                                (from_s, from_s + held_s),
                            )
                        } else {
                            stopped(logger, (from_s, held_s), 0.0, |t| flown.at(t))
                        };
                        let what = format!(
                            "lost {lost}, {drogue_m_s} and {main_m_s} m/s, {logger:?}, {held_s} s from {} s before the opening",
                            0.25 * f64::from(before)
                        );
                        let opened = (flown.opens_s(), flown.main_m);
                        let read = readings::read(&log);
                        // 13 m/s is just past the mark that tells a drogue from a main at 8, so about a quarter of the logs read as one
                        // canopy. Each does without the stop too.
                        let one = Some(readings::Reason::OneCanopy);
                        if read.drogue_descent.reason() == one {
                            let sound =
                                readings::read(&stepped(logger.0, logger.1, |t| flown.at(t)));
                            assert_eq!(sound.drogue_descent.reason(), one, "{what}");
                            ones += 1;
                            continue;
                        }
                        given += canopies_hold(&what, &read, flown.rates_m_s(), opened);
                        asked += 2;
                        let opening = read.main_descent.value().and_then(|main| main.opening);
                        if let Some(floor) = opening.filter(|opening| opening.height_is_floor) {
                            assert!(floor.height_m < flown.main_m + 7.0, "{what}: {floor:?}");
                            floors += 1;
                        }
                    }
                }
            }
        }
    }
    println!(
        "{ones} logs read as one canopy; {floors} floors; {given} of {asked} legs with a stop just before the opening given"
    );
    assert!(10 * given > 9 * asked, "{given} of {asked}");
    assert!(floors > 0);
}

/// A short stop is told through noise. 1.7 s at 66 m under a drogue, in steps of 0.83 m, hid the main's opening and read it at
/// about 11 m/s within 2.1 of a true 7.7.
#[test]
fn a_short_stop_is_told_through_noise() {
    let flown = TwoCanopies {
        accel_m_s2: 120.0,
        burn_s: 1.5,
        coasts_m_s: Some(70.0),
        drogue_m_s: 24.0,
        main_m_s: 7.7,
        main_m: 40.0,
    };
    for (first, held_s) in [(0.3, 1.5), (0.7, 2.0), (1.1, 1.7)] {
        for seed in 0..20 {
            let from_s = flown.opens_s() - first;
            let log = stepped(0.05, 0.83, |t| {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a sample's place in a log of a few thousand"
                )]
                let k = (t / 0.05).round() as u32;
                let stands = (from_s..from_s + held_s).contains(&t);
                let true_s = if stands { from_s } else { t };
                flown.at(true_s) + noise(k + 977 * seed, 1.2)
            });
            let what = format!("{held_s} s from {first} s before the opening, {seed}");
            let opened = (flown.opens_s(), flown.main_m);
            canopies_hold(&what, &readings::read(&log), flown.rates_m_s(), opened);
        }
    }
}

/// A sensor that stops about the main's opening in loud noise, a standard deviation of 1 m. The running median's last height
/// before the drop is then the stop's lowest, and the stop went untold. Over rates, steps and stops of 1.6 to 3.5 s, each opening holds or is a floor, and so do the rates.
#[test]
fn a_stop_in_loud_noise_reads_no_opening_too_high() {
    let slow = TwoCanopies {
        accel_m_s2: 110.0,
        burn_s: 1.9,
        coasts_m_s: Some(62.0),
        drogue_m_s: 16.0,
        main_m_s: 6.0,
        main_m: 240.0,
    };
    let fast = TwoCanopies {
        drogue_m_s: 28.0,
        main_m_s: 8.0,
        ..slow
    };
    let mut given = 0;
    for (name, flown) in [("slow", &slow), ("fast", &fast)] {
        for (every_s, step_m) in [
            (0.01, 0.0),
            (0.02, 0.304_8),
            (0.05, 0.83),
            (0.1, 0.0),
            (0.2, 0.1),
        ] {
            for (first_s, held_s) in [(1.8, 3.2), (3.2, 3.5), (1.5, 1.6), (2.4, 2.8)] {
                for seed in 0..6 {
                    let from_s = flown.opens_s() - first_s;
                    let log = stepped(every_s, step_m, |t| {
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "a sample's place in a log of a few thousand"
                        )]
                        let k = (t / every_s).round() as u32;
                        let stands = (from_s..from_s + held_s).contains(&t);
                        let true_s = if stands { from_s } else { t };
                        flown.at(true_s) + noise(k + 7_919 * seed, 1.75)
                    });
                    let what = format!(
                        "{name}, every {every_s} s in {step_m} m, {held_s} s from {first_s} s before the opening, {seed}"
                    );
                    let opened = (flown.opens_s(), flown.main_m);
                    given += canopies_hold(&what, &readings::read(&log), flown.rates_m_s(), opened);
                }
            }
        }
    }
    println!("{given} of 480 legs with a sensor stopped in loud noise given");
    assert!(given > 400, "{given} of 480");
}

/// A sensor that stops 7.5 to 16 m up in loud noise, for 1.6 s, and starts again on the ground or just above it. Untold, such a stop read
/// as the main: a drogue read 14.5 m/s within 1.2, of a true 25.3, down to 15 m.
#[test]
fn a_stop_into_the_ground_in_loud_noise_hides_no_opening() {
    let mut given = 0;
    for (main_m, main_m_s) in [(420.0, 8.7), (190.0, 6.2), (95.0, 7.5)] {
        let flown = TwoCanopies {
            accel_m_s2: 90.0,
            burn_s: 1.8,
            coasts_m_s: Some(90.0),
            drogue_m_s: 27.0,
            main_m_s,
            main_m,
        };
        for (every_s, step_m) in [(0.01, 0.0), (0.02, 0.304_8), (0.05, 1.0), (0.1, 0.83)] {
            for above_m in [7.5, 9.0, 12.0, 14.0, 16.0] {
                for seed in 0..5 {
                    let from_s = flown.lands_s() - above_m / main_m_s;
                    let log = stepped(every_s, step_m, |t| {
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "a sample's place in a log of a few thousand"
                        )]
                        let k = (t / every_s).round() as u32;
                        let stands = (from_s..from_s + 1.6).contains(&t);
                        let true_s = if stands { from_s } else { t };
                        flown.at(true_s) + noise(k + 7_919 * seed, 1.5)
                    });
                    let what = format!(
                        "{main_m} m at {main_m_s} m/s, every {every_s} s in {step_m} m, from {above_m} m up, {seed}"
                    );
                    let opened = (flown.opens_s(), flown.main_m);
                    given += canopies_hold(&what, &readings::read(&log), flown.rates_m_s(), opened);
                }
            }
        }
    }
    println!("{given} of 600 legs with a sensor stopped by the ground in loud noise given");
    assert!(given > 450, "{given} of 600");
}

/// A sensor that stops less than a second before landing starts again on the ground, by less of a drop than noise may make. A
/// main that opened at 232 m went unseen that way: the drogue's leg read 11.9 m/s within 1.0, of a true 26.0, down to 5 m. The
/// ground cuts that drop short, so there the time stood tells it.
#[test]
fn a_sensor_that_stops_as_the_rocket_lands_hides_no_opening() {
    let mut given = 0;
    for (main_m, main_m_s) in [(232.0, 5.29), (368.0, 5.63), (95.0, 5.41), (150.0, 7.5)] {
        let flown = TwoCanopies {
            accel_m_s2: 100.0,
            burn_s: 1.6,
            coasts_m_s: Some(97.0),
            drogue_m_s: 28.0,
            main_m_s,
            main_m,
        };
        for logger in [
            (0.02, 0.1),
            (0.1, 0.304_8),
            (0.1, 0.83),
            (0.2, 0.1),
            (0.2, 0.83),
        ] {
            for before_s in [0.6, 0.7, 0.8, 0.9, 1.0, 1.2] {
                let from_s = flown.lands_s() - before_s;
                let log = stopped(logger, (from_s, 1.3), 0.0, |t| flown.at(t));
                let what = format!(
                    "{main_m} m at {main_m_s} m/s, {logger:?}, {before_s} s before landing"
                );
                let opened = (flown.opens_s(), flown.main_m);
                given += canopies_hold(&what, &readings::read(&log), flown.rates_m_s(), opened);
            }
        }
    }
    println!("{given} of 240 legs with a sensor stopped as the rocket lands given");
    assert!(given > 140, "{given} of 240");
}

/// A stop soon after the top of a low flight can hide most of the drogue's leg. In fine steps and coarse, the descent
/// then never reads as one canopy's at a rate between the two.
#[test]
fn a_sensor_that_stops_soon_after_the_top_hides_no_drogue() {
    let down = Descent {
        top_m: 234.5,
        drogue_m_s: 25.0,
        main_m_s: 5.0,
        main_m: 150.0,
    };
    let mut given = 0;
    for step_m in [0.0, 0.3048, 1.0, 2.0, 3.0] {
        for held_s in [3.0, 3.5, 4.0, 6.0] {
            for after in 0..60_u32 {
                let stop = (20.0 + 0.05 * f64::from(after), held_s);
                let what = format!("{step_m} m steps, {stop:?}");
                let read = readings::read(&stopped((0.05, step_m), stop, 0.0, |t| down.at(t)));
                given += canopies_hold(
                    &what,
                    &read,
                    down.rates_m_s(),
                    (down.opens_s(), down.main_m),
                );
            }
        }
    }
    println!("{given} of 2400 legs with a sensor stopped soon after the top given");
    assert!(given > 100, "{given}");
}

/// Samples lost for seconds as the stop ends may hide the main's opening. The height the sensor stuck at is then no end
/// for the drogue's leg: it was true many seconds sooner.
#[test]
fn samples_lost_as_a_stopped_sensor_comes_right_end_no_drogues_leg() {
    let (mut given, mut asked) = (0, 0);
    for (top_m, drogue_m_s, main_m_s) in
        [(800.0, 20.0, 6.0), (800.0, 30.0, 5.0), (400.0, 25.0, 5.0)]
    {
        let down = Descent {
            top_m,
            drogue_m_s,
            main_m_s,
            main_m: 150.0,
        };
        let opened = (down.opens_s(), down.main_m);
        for held_s in [2.0, 6.0, 12.0] {
            for lost_s in [3.0, 10.0, 15.0] {
                let mut from_s = 21.0;
                while from_s + held_s + lost_s < down.lands_s() - 3.0 {
                    let log = stopped((0.05, FOOT_M), (from_s, held_s), 0.0, |t| down.at(t));
                    let ends_s = from_s + held_s - 0.025;
                    let read = readings::read(&less(&log, (ends_s, ends_s + lost_s)));
                    let what = format!(
                        "{top_m} m, {drogue_m_s} and {main_m_s} m/s, {held_s} s from {from_s} s, then {lost_s} s lost"
                    );
                    given += canopies_hold(&what, &read, down.rates_m_s(), opened);
                    asked += 2;
                    from_s += 1.0;
                }
            }
        }
    }
    println!("{given} of {asked} legs with a sensor stopped, then samples lost, given");
    assert!(2 * given > asked, "{given} of {asked}");
}

/// Where samples were lost while the sensor stood still, the clock may have jumped there too, so the stay's time
/// can't be taken as the rocket's. A jump of up to 20 s in it moves neither rate past its bound.
#[test]
fn a_clock_that_jumps_while_the_sensor_is_stopped_holds_both_rates() {
    let opened_s = apogee_s() + main_after_s();
    let drogue = (apogee_m() - MAIN_M) / main_after_s();
    let (mut withheld, mut asked) = (0, 0);
    for step_m in [0.0, 0.3048] {
        for held_s in [12.0, 30.0] {
            for jump_s in [2.0, 5.0, 20.0] {
                let mut from_s = apogee_s() + 1.0;
                while from_s + held_s < landing_s() - 3.0 {
                    let log = stopped((0.05, step_m), (from_s, held_s), 0.0, flight);
                    let lost = (from_s + 4.0, from_s + 8.0);
                    let mut log = less(&log, lost);
                    for t in &mut log.time_s {
                        *t += if *t >= lost.1 { jump_s } else { 0.0 };
                    }
                    let read = readings::read(&log);
                    // An opening after the jump is on the clock as it ran on.
                    let opened_s = opened_s + if opened_s >= lost.1 { jump_s } else { 0.0 };
                    let what = format!("{step_m} m, {held_s} s from {from_s:.1} s, {jump_s} s on");
                    let given = canopies_hold(&what, &read, (drogue, MAIN_M_S), (opened_s, MAIN_M));
                    withheld += 2 - given;
                    asked += 2;
                    from_s += 3.1;
                }
            }
        }
    }
    println!("{withheld} of {asked} legs with a jump in a stay withheld");
    assert!(2 * withheld < asked, "{withheld} of {asked}");
}

/// The same through noise of up to 3 m (9.8 ft) in the heights the sensor reads, for three rockets with drag, their
/// canopies slowed as canopies are. A stopped sensor repeats its last height, or one a little off it each time. What
/// is read with its samples lost is read with it stopped, but for at most one leg in 200, unless the stop hides the
/// apogee or the landing. On each log with nothing stopped, no stay is told.
#[test]
fn a_sensor_that_stops_on_the_way_down_is_told_through_noise() {
    let (mut given, mut missed, mut asked) = (0, 0, 0);
    for (drogue_m_s, main_m_s, main_m) in
        [(22.0, 6.5, 200.0), (30.0, 5.0, 120.0), (15.0, 4.0, 150.0)]
    {
        let rocket = Rocket {
            burns: &[(0.0, 1.6, 78.5)],
            terminal_m_s: 100.0,
            drogue_m_s,
            main_m_s,
            main_m,
            ground_m: 0.0,
        };
        let flown = rocket.flown();
        let (opened_s, drogue) = (flown.opened_s.unwrap(), flown.drogue_m_s.unwrap());
        let main = main_m / (flown.landing_s - opened_s);
        for (every_s, noise_m) in [
            (0.05, 0.3),
            (0.05, 1.0),
            (0.05, 3.0),
            (0.2, 0.3),
            (0.2, 1.0),
        ] {
            let whole = flown.log(every_s, flown.landing_s + 20.0, (0.0, 0.0), 1.0, |k, _| {
                noise(k, noise_m)
            });
            let sound = readings::read(&whole);
            let said = format!("{:?} {:?}", sound.drogue_descent, sound.main_descent);
            assert!(!said.contains("stays at about one height"), "{said}");
            for held_s in [2.0, 5.0, 15.0] {
                let mut from_s = flown.apogee_s + 1.0;
                while from_s + held_s < flown.landing_s - 3.0 {
                    let stop = from_s..from_s + held_s;
                    let left = whole.time_s.iter().zip(&whole.altitude_m);
                    let left = left.filter(|(t, _)| !stop.contains(t));
                    let mut lost = whole.clone();
                    (lost.time_s, lost.altitude_m) = left.map(|(t, h)| (*t, *h)).unzip();
                    let lost = readings::read(&lost);
                    let lost = [&lost.drogue_descent, &lost.main_descent];
                    for wander_m in [0.0, 0.4] {
                        let mut log = whole.clone();
                        let mut stop_m = None;
                        for (k, (t, h)) in (0..).zip(log.time_s.iter().zip(&mut log.altitude_m)) {
                            if stop.contains(t) {
                                *h = *stop_m.get_or_insert(*h) + noise(k, wander_m);
                            }
                        }
                        let what = format!(
                            "{drogue_m_s} and {main_m_s} m/s, every {every_s} s, {noise_m} m of noise, stopped \
                             {held_s} s from {from_s:.1} s, {wander_m}"
                        );
                        let read = readings::read(&log);
                        let legs = [&read.drogue_descent, &read.main_descent];
                        for ((leg, lost), truth) in legs.into_iter().zip(lost).zip([drogue, main]) {
                            let rate = leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
                            let hidden =
                                rate.is_none() && leg.reason() != Some(readings::Reason::OneCanopy);
                            let what = format!("{what}: {leg:?}");
                            given += usize::from(holds(&what, rate, hidden, truth));
                            // A stay beside the top hides the apogee, and one just above the ground the landing.
                            let ends = read.apogee.value().is_none()
                                || leg.reason() == Some(readings::Reason::DownAboveThePad);
                            missed +=
                                usize::from(rate.is_none() && lost.value().is_some() && !ends);
                            asked += 1;
                        }
                        if let Some(opening) = read.main_descent.value().and_then(|leg| leg.opening)
                        {
                            let what = format!("{what}: {opening:?}");
                            let time = Some((opening.time_s, opening.bound_s));
                            holds(&what, time, false, opened_s);
                        }
                    }
                    from_s += 4.1;
                }
            }
        }
    }
    println!(
        "{given} of {asked} legs with a sensor stopped in noise given, {missed} more with its samples lost"
    );
    assert!(
        2 * given > asked && 200 * missed <= asked,
        "{given} of {asked}, {missed} more with its samples lost"
    );
}

/// A stay that takes the reading with it is named as one, not as lost samples.
#[test]
fn a_rate_withheld_for_a_stay_on_the_way_down_says_so() {
    let mut withheld = 0;
    for tenths in 0..1_000 {
        let from_s = apogee_s() + 1.0 + 0.1 * f64::from(tenths);
        for held_s in [8.0, 20.0] {
            if from_s + held_s >= landing_s() - 0.5 {
                continue;
            }
            let read = readings::read(&stopped((0.05, 0.0), (from_s, held_s), 0.0, flight));
            for leg in [&read.drogue_descent, &read.main_descent] {
                if for_a_gap(leg) {
                    let said = format!("{leg:?}");
                    assert!(said.contains("stays at about one height"), "{said}");
                    assert!(!said.contains("holds no height"), "{said}");
                    withheld += 1;
                }
            }
        }
    }
    println!("{withheld} legs withheld for a stay");
    assert!(withheld > 100, "{withheld}");
}

/// The clock ran on while the sensor stood still. So these five stops, each between a leg's ends, move none of the
/// canopies' readings from the whole flight's, bounds and intervals among them.
#[test]
fn a_stop_between_a_legs_ends_moves_neither_canopy() {
    let whole = readings::read(&stepped(0.05, 0.0, flight));
    assert!(whole.drogue_descent.value().is_some() && whole.main_descent.value().is_some());
    for (after_apogee_s, held_s) in [
        (2.0, 45.0),
        (5.0, 3.0),
        (20.0, 20.0),
        (70.0, 5.0),
        (70.0, 15.0),
    ] {
        let stop = (apogee_s() + after_apogee_s, held_s);
        let read = readings::read(&stopped((0.05, 0.0), stop, 0.0, flight));
        assert_eq!(read.drogue_descent, whole.drogue_descent, "{stop:?}");
        assert_eq!(read.main_descent, whole.main_descent, "{stop:?}");
    }
}

/// A rocket that comes to rest in a tree for a while, then drops out of it, did stay at that height. Its log is no
/// stuck sensor's, so no reading is withheld for one. That holds for a drogue and a main, and for one canopy, whose rate
/// a stay told by mistake would move.
#[test]
fn a_rocket_that_hangs_in_a_tree_is_not_a_stopped_sensor() {
    let low = low_flight(MAIN_M_S);
    let two = apogee_s() + main_after_s() + MAIN_M / MAIN_M_S;
    let one = 10.0 + 10.0 * G / MAIN_M_S + 0.5 * MAIN_M_S / G;
    let flights: [(Height, f64); 2] = [(&flight, two), (&low, one)];
    for (whole, lands_s) in flights {
        for (every_s, step_m) in [(0.05, 0.0), (0.05, 0.3048), (0.2, 0.3048), (1.0, 0.1)] {
            for tree_m in [6.0, 12.0, 20.0] {
                for hangs_s in [3.0, 10.0, 60.0] {
                    let caught_s = lands_s - tree_m / MAIN_M_S;
                    let log = stepped(every_s, step_m, |t| {
                        if t < caught_s {
                            whole(t)
                        } else {
                            (tree_m - fallen((t - caught_s - hangs_s).max(0.0), MAIN_M_S)).max(0.0)
                        }
                    });
                    let read = readings::read(&log);
                    let said = format!("{:?} {:?}", read.drogue_descent, read.main_descent);
                    assert!(
                        !said.contains("stays at about one height"),
                        "{every_s} {step_m} {tree_m} {hangs_s}: {said}"
                    );
                }
            }
        }
    }
}

/// A main that opens can throw the rocket up a little, to fall back and jerk on its lines: the track is level for
/// more than a second, then lower by meters at the next sample. No sensor stopped: the opening reads as it does
/// without the jerk, and is no floor.
#[test]
fn a_main_that_throws_the_rocket_up_as_it_opens_is_not_a_stopped_sensor() {
    for (step_m, level_s) in [(0.01, 1.1), (0.304_8, 1.35), (0.83, 1.4)] {
        for jerk_m in [0.0, 3.0] {
            // 20 m/s to 200 m up at 60 s, level, then 5 m/s to the ground.
            let thrown = |t: f64| {
                let since = t - 60.0;
                if since < 0.0 {
                    None
                } else if since < level_s {
                    Some(200.0)
                } else {
                    Some((200.0 - jerk_m - 5.0 * (since - level_s)).max(0.0))
                }
            };
            let steady = Descent {
                top_m: 980.0,
                drogue_m_s: 20.0,
                main_m_s: 5.0,
                main_m: 200.0,
            };
            assert!(
                (steady.opens_s() - 60.0).abs() < 0.1,
                "{}",
                steady.opens_s()
            );
            let read = readings::read(&log(rows(130.0, |t| {
                let height = thrown(t).unwrap_or_else(|| steady.at(t));
                (height / step_m).round() * step_m
            })));
            let main = read.main_descent.value().copied();
            let opening = main.and_then(|main| main.opening);
            assert!(
                opening.is_some_and(|opening| {
                    !opening.height_is_floor && (opening.time_s - 60.0).abs() < opening.bound_s
                }),
                "steps of {step_m} m, level {level_s} s, {jerk_m} m: {:?}",
                read.main_descent
            );
        }
    }
}

/// A logger that writes each height for up to a second before the next holds one that long all the way down. That is its
/// own rate, not a sensor's stay, and both canopies read as they did.
#[test]
fn a_logger_that_repeats_each_height_still_reads_both_canopies() {
    let drogue = (apogee_m() - MAIN_M) / main_after_s();
    for repeats_s in [0.1, 0.25, 0.5, 1.0] {
        let log = stepped(0.05, 0.0, |t| flight((t / repeats_s).floor() * repeats_s));
        let read = readings::read(&log);
        for (leg, truth) in [
            (&read.drogue_descent, drogue),
            (&read.main_descent, MAIN_M_S),
        ] {
            let what = format!("each height for {repeats_s} s: {leg:?}");
            let rate = leg.value().map(|leg| (leg.rate_m_s, leg.bound_m_s));
            assert!(holds(&what, rate, false, truth), "{what}");
        }
    }
}
