//! A log that slows down before its top, or about it: the running median spans a count of samples, so there it
//! spans longer than its 0.3 s, and can read the top low.
//!
//! Every flight here is invented: a steady climb, a coast without drag and a fall at one rate, with no
//! noise, so each reading has an exact truth.

use hpr_flightdata::log::{FlightLog, LogFormat, Stated};
use hpr_flightdata::readings::{self, Readings};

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
        let time_s: Vec<f64> = std::iter::successors(Some(-self.pad_s), |t| Some(t + step_s(*t)))
            .take_while(|t| *t <= end_s)
            .collect();
        readings::read(&FlightLog {
            format: LogFormat::PerfectFlitePf2,
            logger: "invented".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
            altitude_m: time_s.iter().map(|t| self.height_m(*t)).collect(),
            time_s,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels: Vec::new(),
            events: Vec::new(),
            notes: Vec::new(),
        })
    }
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
