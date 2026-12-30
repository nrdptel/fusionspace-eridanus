//! A log that slows down before its top, or about it: the running median spans a count of samples, so there it
//! spans longer than its 0.3 s, and can read the top low.
//!
//! Every flight here is invented: a steady climb, a coast without drag and a fall at one rate, with no
//! noise, so each reading has an exact truth.

use hpr_flightdata::log::{FlightLog, LogFormat, Stated};
use hpr_flightdata::readings::{self, Readings, Reason};

const G: f64 = 9.806_65;

/// A flight's log: a climb at `boost` m/s² for `burn_s`, a coast, 1.5 s of free fall and 15 m/s down. It is on the pad for
/// `pad_s`, and samples every `fast_s` until `switch` of the way to apogee, then every `slow_s`.
struct Flight {
    boost: f64,
    burn_s: f64,
    pad_s: f64,
    fast_s: f64,
    slow_s: f64,
    switch: f64,
}

impl Flight {
    fn apogee_s(&self) -> f64 {
        self.burn_s * (1.0 + self.boost / G)
    }

    fn top_m(&self) -> f64 {
        let burnt_m_s = self.boost * self.burn_s;
        0.5 * burnt_m_s * self.burn_s + burnt_m_s * burnt_m_s / (2.0 * G)
    }

    fn height_m(&self, t: f64) -> f64 {
        let from_top_s = t - self.apogee_s();
        if t <= 0.0 {
            0.0
        } else if t <= self.burn_s {
            0.5 * self.boost * t * t
        } else if from_top_s <= 1.5 {
            self.top_m() - 0.5 * G * from_top_s * from_top_s
        } else {
            (self.top_m() - 0.5 * G * 2.25 - 15.0 * (from_top_s - 1.5)).max(0.0)
        }
    }

    fn read(&self) -> Readings {
        self.read_with(|_, _| 0.0)
    }

    /// The times of its rows.
    fn rows_s(&self) -> Vec<f64> {
        let (switch_s, end_s) = (
            self.switch * self.apogee_s(),
            self.apogee_s() + self.top_m() / 15.0 + 12.0,
        );
        let step_s = |t: f64| {
            if t < switch_s {
                self.fast_s
            } else {
                self.slow_s
            }
        };
        std::iter::successors(Some(-self.pad_s), |t| Some(t + step_s(*t)))
            .take_while(|t| *t <= end_s)
            .collect()
    }

    /// Its readings with `extra_m(row, t)` added to the height of each row, counted from its top's, `t` seconds after it.
    #[expect(
        clippy::unwrap_used,
        reason = "a test's helper: no flight here has 2^31 rows"
    )]
    fn read_with(&self, extra_m: impl Fn(i32, f64) -> f64) -> Readings {
        let time_s = self.rows_s();
        let top = time_s.partition_point(|t| *t <= self.apogee_s());
        let from_top = |k: usize| i32::try_from(k).unwrap() - i32::try_from(top).unwrap();
        let rows = time_s.iter().enumerate().map(|(k, t)| {
            (
                *t,
                self.height_m(*t) + extra_m(from_top(k), *t - self.apogee_s()),
            )
        });
        read_rows(rows)
    }

    /// Whether an apogee read lies within its bounds of the flight's own.
    fn holds(&self, apogee: &readings::Apogee) -> bool {
        (apogee.height_m - self.top_m()).abs() <= apogee.bound_m
            && (apogee.time_s - self.apogee_s()).abs() <= apogee.time_bound_s
    }

    /// The speeds read off a track whose top may be a disturbance's, each past its bound: the top speed, the mean rate down,
    /// and each canopy's over its own leg. So is a main's opening: every flight here has one canopy.
    fn speeds_off(&self, read: &Readings) -> Vec<String> {
        let past = |what: &str, read_m_s: f64, bound_m_s: f64, true_m_s: f64| {
            ((read_m_s - true_m_s).abs() > bound_m_s).then(|| {
                format!("{what} {read_m_s:.2} within {bound_m_s:.2}, truly {true_m_s:.2} m/s")
            })
        };
        let mut off = Vec::new();
        if let Some(speed) = read.max_speed.value() {
            let true_m_s = self.boost * self.burn_s;
            off.extend(past(
                "top speed",
                speed.speed_m_s,
                speed.bound_m_s,
                true_m_s,
            ));
        }
        if let Some(landing) = read.landing.value() {
            let down_s = 1.5 + (self.top_m() - 0.5 * G * 2.25) / 15.0;
            off.extend(past(
                "mean rate",
                landing.mean_descent_rate_m_s,
                landing.mean_descent_rate_bound_m_s,
                self.top_m() / down_s,
            ));
        }
        for (what, leg) in [
            ("drogue", &read.drogue_descent),
            ("main", &read.main_descent),
        ] {
            if let Some(leg) = leg.value() {
                let fell_m = self.height_m(leg.from_s) - self.height_m(leg.to_s);
                let true_m_s = fell_m / (leg.to_s - leg.from_s);
                off.extend(past(what, leg.rate_m_s, leg.bound_m_s, true_m_s));
                off.extend(
                    leg.opening
                        .map(|opening| format!("{what} opened at {:.2} s", opening.time_s)),
                );
            }
        }
        off
    }
}

/// The readings of a log of these rows, each a time and a height.
fn read_rows(rows: impl Iterator<Item = (f64, f64)>) -> Readings {
    let (time_s, altitude_m) = rows.unzip();
    readings::read(&FlightLog {
        format: LogFormat::PerfectFlitePf2,
        logger: "invented".to_owned(),
        serial_number: None,
        firmware: None,
        flight_number: None,
        stated: Stated::default(),
        altitude_m,
        time_s,
        vertical_speed_m_s: None,
        temperature_k: None,
        battery_v: None,
        channels: Vec::new(),
        events: Vec::new(),
        notes: Vec::new(),
    })
}

/// The apogee and its time hold their bounds, the height its 90% interval, and liftoff and the top speed theirs, or are
/// withheld with a reason, whatever the two rates and wherever the log changes from one to the other.
#[test]
fn a_log_that_slows_down_by_its_top_holds_the_apogee() {
    let (mut given, mut withheld, mut missed) = (0, 0, Vec::new());
    for (boost, burn_s) in [
        (2.0 * G, 1.63),
        (2.0 * G, 0.8),
        (5.0 * G, 1.0),
        (3.0 * G, 1.0),
        (10.0 * G, 1.63),
        (10.0 * G, 2.5),
    ] {
        for (fast_s, slow_s) in [0.01, 0.02, 0.05]
            .into_iter()
            .flat_map(|fast| [0.05, 0.1, 0.2, 0.5, 1.0, 1.9].map(|slow| (fast, slow)))
        {
            for (switch, pad_s) in [0.0, 0.15, 0.3, 0.5, 0.7, 0.9, 1.0, 1.1]
                .into_iter()
                .flat_map(|switch| [5.0, 5.33, 40.0].map(|pad_s| (switch, pad_s)))
            {
                let flight = Flight {
                    boost,
                    burn_s,
                    pad_s,
                    fast_s,
                    slow_s,
                    switch,
                };
                let read = flight.read();
                let what = format!(
                    "{boost:.0} m/s² for {burn_s} s, every {fast_s} s to {switch} of the climb, then {slow_s} s, \
                     from {pad_s} s before"
                );
                if let Some(liftoff) = read.liftoff.value()
                    && liftoff.time_s.abs() > liftoff.bound_s
                {
                    missed.push(format!(
                        "{what}: liftoff {:.2} s off of {:.2}",
                        liftoff.time_s, liftoff.bound_s
                    ));
                }
                if let Some(speed) = read.max_speed.value() {
                    let slow_m_s = boost * burn_s - speed.speed_m_s;
                    if slow_m_s.abs() > speed.bound_m_s {
                        missed.push(format!(
                            "{what}: {slow_m_s:.1} m/s slow of {:.1}",
                            speed.bound_m_s
                        ));
                    }
                }
                let Some(apogee) = read.apogee.value() else {
                    withheld += 1;
                    continue;
                };
                given += 1;
                let low_m = flight.top_m() - apogee.height_m;
                if low_m.abs() > apogee.bound_m {
                    missed.push(format!("{what}: {low_m:.1} m low of {:.1}", apogee.bound_m));
                }
                if let Some(stated) = apogee.height_interval_m
                    && flight.top_m() > stated.high
                {
                    missed.push(format!("{what}: {low_m:.1} m low, past {stated:?}"));
                }
                let off_s = (apogee.time_s - flight.apogee_s()).abs();
                if off_s > apogee.time_bound_s {
                    missed.push(format!(
                        "{what}: {off_s:.2} s off of {:.2}",
                        apogee.time_bound_s
                    ));
                }
            }
        }
    }
    assert!(
        missed.is_empty(),
        "{} missed, such as {:#?}",
        missed.len(),
        &missed[..missed.len().min(8)]
    );
    // Few of these flights are lost to the rules that keep the rest inside their bounds.
    assert!(given > 2_500, "{given} given, {withheld} withheld");
}

/// The flight issue #2204 reports: 80 m/s² for 0.6 s, 50 samples a second to halfway up and then two. It read
/// 117.1 m within 12.2 m of a true 131.9 m.
#[test]
fn the_reported_flight_holds_its_top() {
    let flight = Flight {
        boost: 80.0,
        burn_s: 0.6,
        pad_s: 40.0,
        fast_s: 0.02,
        slow_s: 0.5,
        switch: 0.5,
    };
    assert!((flight.top_m() - 131.9).abs() < 0.05);
    let read = flight.read();
    let apogee = read.apogee.value().unwrap();
    let low_m = flight.top_m() - apogee.height_m;
    assert!(low_m.abs() < 3.0 && low_m < apogee.bound_m, "{apogee:?}");
    assert!(apogee.height_interval_m.unwrap().high > flight.top_m());
}

/// A log that slows down at its top or after, as a logger that saves its fast rate for the climb does, keeps its bound
/// but for what the few slow samples about the top may lose.
#[test]
fn a_log_that_slows_down_at_its_top_keeps_its_bound() {
    for (fast_s, slow_s) in [(0.01, 0.1), (0.05, 0.5), (0.01, 0.5), (0.02, 0.2)] {
        for switch in [1.0, 1.02, 1.1] {
            let flight = Flight {
                boost: 5.0 * G,
                burn_s: 2.0,
                pad_s: 10.0,
                fast_s,
                slow_s,
                switch,
            };
            let read = flight.read();
            let apogee = read.apogee.value().unwrap();
            assert!((flight.top_m() - apogee.height_m).abs() < 0.2, "{apogee:?}");
            assert!(read.peak_bound_m.unwrap() < 1.5, "{:?}", read.peak_bound_m);
        }
    }
}

/// A log at one rate throughout keeps the bound it had.
#[test]
fn a_log_at_one_rate_keeps_its_peak_bound() {
    for every_s in [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0] {
        let flight = Flight {
            boost: 5.0 * G,
            burn_s: 2.0,
            pad_s: 10.0,
            fast_s: every_s,
            slow_s: every_s,
            switch: 0.5,
        };
        let read = flight.read();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a few samples"
        )]
        let half = (0.15 / every_s + 1e-6).round().max(1.0) as usize;
        let usual_m = readings::peak_bound_m(half, read.sample_interval_s.unwrap());
        assert!(
            (read.peak_bound_m.unwrap() - usual_m).abs() < 1e-9,
            "{every_s}"
        );
    }
}

/// A disturbance after the charge, on a logger that keeps its fast rate for the climb: the running median spans
/// seconds there, so a swing up and back can come through it as the track's top. The apogee holds its
/// bounds or is withheld by name, for swings of 5 m to 821 m in 0.4 s to 2 s, at every phase of the slow samples. So do the
/// speeds read from it: a top a little past its coast's end widens them, and none is read off the swing.
#[test]
fn a_swing_among_slow_samples_is_no_apogee() {
    let (mut given, mut withheld, mut missed) = (0, 0, Vec::new());
    for (fast_s, slow_s) in [
        (0.01, 0.1),
        (0.01, 0.5),
        (0.05, 0.2),
        (0.05, 0.5),
        (0.05, 1.0),
    ] {
        for phase in 0..10 {
            for (from_s, up_s) in [0.2, 0.8, 1.6, 3.0]
                .into_iter()
                .flat_map(|from| [0.4, 1.1, 2.0].map(|up| (from, up)))
            {
                for swing_m in [5.0, 20.0, 50.0, 100.0, 200.0, 400.0, 821.0] {
                    let flight = Flight {
                        boost: 5.0 * G,
                        burn_s: 2.0,
                        pad_s: 10.0,
                        fast_s,
                        slow_s,
                        switch: 1.0 + 0.1 * f64::from(phase) * slow_s / 12.0,
                    };
                    let read = flight.read_with(|_, t| {
                        swing_m * (1.0 - (t - from_s - up_s).abs() / up_s).max(0.0)
                    });
                    let what = format!(
                        "{swing_m} m up in {up_s} s from {from_s} s after the top, every {fast_s} s then {slow_s} s, \
                         phase {phase}"
                    );
                    let Some(apogee) = read.apogee.value() else {
                        withheld += u32::from(read.apogee.reason() == Some(Reason::DisturbedTop));
                        continue;
                    };
                    given += 1;
                    let (off_m, off_s) = (
                        (apogee.height_m - flight.top_m()).abs(),
                        (apogee.time_s - flight.apogee_s()).abs(),
                    );
                    if off_m > apogee.bound_m || off_s > apogee.time_bound_s {
                        missed.push(format!(
                            "{what}: {off_m:.1} m of {:.1}, {off_s:.2} s of {:.2}",
                            apogee.bound_m, apogee.time_bound_s
                        ));
                    }
                    for speed in flight.speeds_off(&read) {
                        missed.push(format!("{what}: {speed}"));
                    }
                }
            }
        }
    }
    assert!(
        missed.is_empty(),
        "{} missed of {given} given, {withheld} withheld, such as {:#?}",
        missed.len(),
        &missed[..missed.len().min(12)]
    );
    // Of the tops that are a swing's, those within the apogee's bound of the coast's end are given with it wider, so
    // fewer are withheld than are given.
    assert!(
        given > 2_000 && withheld > 500,
        "{given} given, {withheld} withheld"
    );
}

/// A swing that starts in the coast can top it before the coast's end, too high for it. The rocket's own top may then be as
/// late as that end, and the time's bound and interval reach it. Read without that, each of these is 3.2 s early on a bound of 0.9 s.
#[test]
fn a_swing_before_the_coasts_end_leaves_its_time_in_the_bound() {
    for (fast_s, slow_s) in [(0.05, 0.5), (0.01, 0.1), (0.05, 1.0)] {
        let flight = Flight {
            boost: 5.0 * G,
            burn_s: 2.0,
            pad_s: 10.0,
            fast_s,
            slow_s,
            switch: 0.75,
        };
        let read = flight.read_with(|_, t| 100.0 * (1.0 - (t + 4.0 - 0.8).abs() / 0.8).max(0.0));
        let apogee = read
            .apogee
            .value()
            .unwrap_or_else(|| panic!("{:?}", read.apogee));
        let early_s = flight.apogee_s() - apogee.time_s;
        assert!(early_s > 3.0, "{apogee:?}");
        assert!(early_s <= apogee.time_bound_s, "{apogee:?}");
        let interval = apogee.time_interval_s.unwrap();
        // To the rounding of a time.
        assert!(interval.high >= flight.apogee_s() - 1e-9, "{apogee:?}");
        assert!(
            (apogee.height_m - flight.top_m()).abs() <= apogee.bound_m,
            "{apogee:?}"
        );
    }
}

/// Heights every 1 ms of a vertical flight with drag, and its top's height and time: a steady push at `boost` m/s² less drag
/// for `burn_s`, a coast that gravity and drag slow, a second of fall and a canopy at 18 m/s. Drag is gravity's size at
/// `terminal_m_s`. Two parabolas a step wide match its fall to rest to well under the readings' own bounds.
fn flight_with_drag(boost: f64, burn_s: f64, terminal_m_s: f64) -> (Vec<f64>, f64, f64) {
    const STEP_S: f64 = 1e-3;
    let (mut heights, mut height_m, mut speed_m_s, mut t) = (vec![0.0], 0.0_f64, 0.0_f64, 0.0);
    let (mut top_m, mut top_s) = (0.0, 0.0);
    while height_m >= 0.0 && t < 600.0 {
        let resists = if speed_m_s < 0.0 && t > top_s + 1.0 {
            18.0
        } else {
            terminal_m_s
        };
        let drag = G * speed_m_s * speed_m_s.abs() / (resists * resists);
        let thrust = if t < burn_s { boost + G } else { 0.0 };
        let next = (speed_m_s + (thrust - G - drag) * STEP_S).max(-resists);
        height_m += 0.5 * (speed_m_s + next) * STEP_S;
        speed_m_s = next;
        t += STEP_S;
        heights.push(height_m.max(0.0));
        if height_m > top_m {
            (top_m, top_s) = (height_m, t);
        }
    }
    (heights, top_m, top_s)
}

/// Drag ends a coast sooner and lower than the `v/g` and `v^2/(2g)` its end is held under. So a swing's top can lie further past
/// the true top than the check can see, by more the sooner before the top the log slows. Where it slows within a second of
/// the top, every apogee given holds its bounds, or it is withheld by name. Sooner than that some don't, and the page says so
/// (#2276). Measured, not asserted: the test prints them.
#[test]
fn a_swing_after_a_coast_with_drag_is_no_apogee_where_the_log_slows_by_its_top() {
    let (mut held, mut withheld, mut flown) = (0, 0, 0);
    for early_s in [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5] {
        let (mut given, mut missed, mut worst) = (0, Vec::new(), 0.0_f64);
        for (boost, burn_s) in [(60.0, 1.0), (50.0, 2.0), (100.0, 2.0), (60.0, 3.0)] {
            for terminal_m_s in [40.0, 60.0, 100.0, 200.0] {
                let (heights, top_m, top_s) = flight_with_drag(boost, burn_s, terminal_m_s);
                // Flights under 100 m, whose climb may be too short for the check's fits, aren't tried.
                if top_m < 100.0 || top_s - early_s < burn_s {
                    continue;
                }
                for (fast_s, slow_s) in [(0.05, 0.5), (0.01, 0.1), (0.05, 0.2)] {
                    for (from_s, up_s, swing_m) in [
                        (0.5, 1.5, 25.0),
                        (1.0, 3.0, 40.0),
                        (1.0, 3.0, 80.0),
                        (0.0, 4.0, 80.0),
                        (1.6, 1.1, 60.0),
                        (2.0, 6.0, 150.0),
                    ] {
                        #[expect(
                            clippy::cast_precision_loss,
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "a time of a few minutes at 1 ms"
                        )]
                        let (end_s, height_m) = (heights.len() as f64 * 1e-3 + 10.0, |t: f64| {
                            match (t.max(0.0) * 1e3).round() as usize {
                                k if k < heights.len() => heights[k],
                                _ => 0.0,
                            }
                        });
                        let slows_s = top_s - early_s;
                        let step = |t: &f64| t + if *t < slows_s { fast_s } else { slow_s };
                        let rows = std::iter::successors(Some(-10.0), |t| Some(step(t)))
                            .take_while(|t| *t < end_s)
                            .map(|t| {
                                let up = 1.0 - (t - top_s - from_s - up_s).abs() / up_s;
                                let feet = (height_m(t) + swing_m * up.max(0.0)) / 0.3048;
                                (t, feet.round() * 0.3048)
                            });
                        flown += 1;
                        let read = read_rows(rows);
                        let Some(apogee) = read.apogee.value() else {
                            let why = read.apogee.reason();
                            assert!(
                                matches!(why, Some(Reason::DisturbedTop | Reason::TrackGap)),
                                "{why:?}"
                            );
                            withheld += 1;
                            continue;
                        };
                        given += 1;
                        let past = ((apogee.height_m - top_m).abs() / apogee.bound_m)
                            .max((apogee.time_s - top_s).abs() / apogee.time_bound_s);
                        worst = worst.max(past);
                        if past > 1.0 {
                            missed.push(format!(
                                "{boost} m/s² for {burn_s} s, {terminal_m_s} m/s, {fast_s} then {slow_s} s, \
                                 {swing_m} m from {from_s} s: {past:.2} of its bound"
                            ));
                        }
                    }
                }
            }
        }
        println!(
            "slows {early_s} s before the top: {given} given, {} past a bound, by {worst:.2} of it at most",
            missed.len()
        );
        if early_s <= 1.0 {
            assert!(missed.is_empty(), "{early_s} s early: {missed:#?}");
            held += given;
        }
    }
    println!("{flown} flown, {withheld} withheld");
    assert!(
        held > 400 && withheld > 100,
        "{held} held, {withheld} withheld"
    );
}

/// One bad sample by the top, however high or low, is set aside by the median at any rate, and the apogee is read.
#[test]
fn one_bad_sample_among_slow_ones_costs_no_apogee() {
    for (fast_s, slow_s) in [(0.01, 0.1), (0.05, 0.2), (0.05, 0.5)] {
        for bad in -12..9 {
            for by_m in [-800.0, -50.0, 50.0, 800.0] {
                let flight = Flight {
                    boost: 5.0 * G,
                    burn_s: 2.0,
                    pad_s: 10.0,
                    fast_s,
                    slow_s,
                    switch: 1.0,
                };
                let read = flight.read_with(|row, _| if row == bad { by_m } else { 0.0 });
                let apogee = read.apogee.value().unwrap_or_else(|| {
                    panic!("row {bad} off by {by_m} m, {slow_s} s: {:?}", read.apogee)
                });
                let off_m = (apogee.height_m - flight.top_m()).abs();
                assert!(off_m <= apogee.bound_m, "{off_m} m: {apogee:?}");
                let off_s = (apogee.time_s - flight.apogee_s()).abs();
                assert!(off_s <= apogee.time_bound_s, "{off_s} s: {apogee:?}");
            }
        }
    }
}

/// A few rows close together among the slow ones, as a logger that writes an event a row of its own can leave, let no
/// swing through: it is the slow stretch that counts, not each step of it.
#[test]
fn a_few_close_rows_among_slow_ones_let_no_swing_through() {
    let (mut withheld, mut missed) = (0, Vec::new());
    for (boost, burn_s) in [(6.0 * G, 2.0), (8.0 * G, 1.5), (5.0 * G, 1.2)] {
        let flight = Flight {
            boost,
            burn_s,
            pad_s: 1.0,
            fast_s: 0.05,
            slow_s: 0.5,
            switch: 1.0,
        };
        for (after, close) in (0..12).flat_map(|after| [1, 2, 3].map(|close| (after, close))) {
            let mut rows = flight.rows_s();
            let from = rows.partition_point(|t| *t <= flight.apogee_s() + 0.5 * f64::from(after));
            // Those that come before the next row of the log's own.
            let (row_s, next_s) = (rows[from - 1], rows[from]);
            rows.splice(
                from..from,
                (1..=close)
                    .map(|row| row_s + 0.04 * f64::from(row))
                    .filter(|t| *t < next_s),
            );
            let read = read_rows(rows.into_iter().map(|t| {
                let swing_m = 400.0 * (1.0 - (t - flight.apogee_s() - 3.7).abs() / 1.1).max(0.0);
                (t, flight.height_m(t) + swing_m)
            }));
            match read.apogee.value() {
                Some(apogee) if !flight.holds(apogee) => {
                    missed.push(format!("{after} {close}: apogee at {:.2} s", apogee.time_s));
                }
                Some(_) => missed.extend(flight.speeds_off(&read)),
                None => {
                    assert_eq!(read.apogee.reason(), Some(Reason::DisturbedTop));
                    withheld += 1;
                }
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
    assert!(withheld > 30, "{withheld}");
}

/// Rows lost in the climb before a second stage lights say nothing of where its coast ends, so they cost no apogee; nor
/// does a log that slows down there for good, with more than 4 s of coast still to run. The last log here is written at
/// 50 Hz until then, so most of its climb's steps are the fast ones: after 20 Hz most would be the slow ones, and nothing
/// would be asked of it.
#[test]
fn a_stage_lit_after_the_log_slows_costs_no_apogee() {
    // Two burns of 2 s, 6 s apart, and no drag.
    let height_m = |t: f64| {
        let (mut height_m, mut speed_m_s, mut left_s) = (0.0, 0.0, t.max(0.0));
        for (lasts_s, a_m_s2) in [(2.0, 60.0), (6.0, -G), (2.0, 50.0), (f64::INFINITY, -G)] {
            let dt = left_s.min(lasts_s);
            height_m += speed_m_s * dt + 0.5 * a_m_s2 * dt * dt;
            speed_m_s += a_m_s2 * dt;
            left_s -= dt;
        }
        height_m
    };
    let top_s = 10.0 + (120.0 - 6.0 * G + 100.0) / G;
    let top_m = height_m(top_s);
    let row_s = |k: i32, every_s: f64| f64::from(k) * every_s;
    for (what, rows) in [
        (
            "every other row lost for 0.6 s at 20 Hz",
            (-40..800)
                .filter(|k| !((140..152).contains(k) && k % 2 != 0))
                .map(|k| row_s(k, 0.05))
                .collect::<Vec<f64>>(),
        ),
        (
            "four rows lost at 10 Hz",
            (-20..400)
                .filter(|k| ![71, 73, 75, 77].contains(k))
                .map(|k| row_s(k, 0.1))
                .collect(),
        ),
        (
            "50 Hz, then 10 Hz from 7 s on",
            (-100..350)
                .map(|k| row_s(k, 0.02))
                .chain((70..400).map(|k| row_s(k, 0.1)))
                .collect(),
        ),
    ] {
        // 15 m/s down from a second after the top.
        let fallen_m = |t: f64| 0.5 * G + 15.0 * (t - top_s - 1.0);
        let read = read_rows(rows.into_iter().map(|t| {
            let height = if t > top_s + 1.0 {
                top_m - fallen_m(t)
            } else {
                height_m(t)
            };
            (t, height)
        }));
        let apogee = read
            .apogee
            .value()
            .unwrap_or_else(|| panic!("{what}: {:?}", read.apogee));
        assert!(
            (apogee.height_m - top_m).abs() <= apogee.bound_m,
            "{what}: {apogee:?}"
        );
        assert!(
            (apogee.time_s - top_s).abs() <= apogee.time_bound_s,
            "{what}: {apogee:?}"
        );
    }
}

/// The 60 flights of the two tests of noise, each on the pad for a second and slowing from 20 samples a second to 2 by its
/// top, and its readings with white noise of `noise_m` in every sample.
#[expect(
    clippy::unwrap_used,
    reason = "a test's helper: the top half of 64 bits fits 32"
)]
fn noisy_flights(noise_m: f64) -> Vec<(Flight, Readings)> {
    // A small generator of uniform draws, so the test needs no other crate.
    let mut state = 0x5eed_u64;
    let mut draw = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(state >> 32).unwrap()) / f64::from(u32::MAX) - 0.5
    };
    (0..60)
        .map(|flown| {
            let flight = Flight {
                boost: (3.0 + f64::from(flown % 10)) * G,
                burn_s: 1.0 + 0.3 * f64::from(flown % 7),
                pad_s: 1.0,
                fast_s: 0.05,
                slow_s: 0.5,
                switch: 1.0 + 0.004 * f64::from(flown % 12),
            };
            // A uniform draw this wide has a standard deviation of `noise_m`.
            let rows = flight.rows_s().into_iter();
            let read = read_rows(
                rows.map(|t| (t, flight.height_m(t) + noise_m * 12.0_f64.sqrt() * draw())),
            );
            (flight, read)
        })
        .collect()
}

/// Noise costs a log that slows down at its top no apogee: 1.2 m of it in every sample, where the most a public
/// log shows at rest is 1.14 m (`docs/research/altimeter-sensor-noise.md`, section 3).
#[test]
fn noise_costs_no_apogee_where_a_log_slows_down() {
    for (flown, (flight, read)) in noisy_flights(1.2).iter().enumerate() {
        let apogee = read
            .apogee
            .value()
            .unwrap_or_else(|| panic!("flight {flown}: {:?}", read.apogee));
        assert!(flight.holds(apogee), "flight {flown}: {apogee:?}");
    }
}

/// Nor does noise pass for a top past its coast's end, which widens the bounds by 10 to 30 m: on no flight here at that 1.2 m
/// of it, and on two in sixty at most at 2 m. The coast's speed is fitted over a second for this: fitted over half that, it
/// would on one flight in six at 1.2 m and on two in three at 2 m. A longer fit costs no reading here, so this pins the short
/// side alone. The running median's own loss at a slow top and the pad's error widen a noisy log's bounds too, and are
/// taken out, as both are published. A term for a top so flat that its sensor may have stuck isn't, and is within the 4 m here.
/// It widens the apogee's time as well, so the time isn't compared.
#[test]
fn noise_takes_no_top_past_its_coast() {
    let by_the_coast_m = |read: &Readings| {
        let apogee = read
            .apogee
            .value()
            .unwrap_or_else(|| panic!("{:?}", read.apogee));
        let (peak_m, pad_m) = (read.peak_bound_m.unwrap(), read.pad_bound_m.unwrap());
        apogee.bound_m - peak_m - pad_m
    };
    for (noise_m, at_most) in [(1.2, 0), (2.0, 2)] {
        let mut wider = Vec::new();
        for (flown, (flight, read)) in noisy_flights(noise_m).iter().enumerate() {
            let apogee = read.apogee.value().unwrap();
            assert!(flight.holds(apogee), "flight {flown}: {apogee:?}");
            let wider_m = by_the_coast_m(read) - by_the_coast_m(&flight.read());
            if wider_m >= 4.0 {
                wider.push(format!("flight {flown} by {wider_m:.1} m"));
            }
        }
        println!("{noise_m} m of noise: {wider:?}");
        assert!(wider.len() <= at_most, "{noise_m} m of noise: {wider:?}");
    }
}
