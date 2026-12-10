//! The altimeter's own temperature from the pad to apogee, and whether it moved further or
//! faster than the lines at which a research note asks for a note beside the apogee (#871).
//!
//! **What it is for.** A pressure sensor carries a temperature coefficient, and the readings'
//! apogee leaves that term out. What backs that is a measurement: on 86 public logs from
//! commercial altimeters the sensor's temperature at apogee lay within 0.6 K of its pad value on
//! 76, and at 8 Pa/K, the largest coefficient that note works with, the term stayed under 0.15%
//! of the apogee on all of them (`docs/research/altimeter-bay-temperature.md` §2 and *What this
//! suggests*). High, fast flights warm the sensor: one of those logs rose 10.5 K in 8 s and
//! read 6.7 K over its pad value at apogee, past both of the lines here. The research note's
//! own rule is that a log whose sensor moves more than [`SENSOR_MOVE_K`] from its pad value
//! before apogee, or faster than [`SENSOR_RATE_K_PER_S`], is worth a note beside its apogee.
//! Such a log gets one ([`SensorTemperature::note`]); the apogee itself is as read.
//!
//! **How far to trust it.** The note says only that the sensor moved past a line: it sizes no
//! error and gives no sign. No maker states one, and at the stated coefficients the term is of
//! either sign (the same research note, §5 to §7). A log with no temperature gets no note, so no
//! note doesn't show that the sensor held its temperature. The lines are the research note's,
//! from one sample of public logs, not a bound on any sensor.

use serde::{Deserialize, Serialize};

use super::MAX_MEDIAN_HALF_WINDOW;
use super::day_air::{LOGGED_AIR_RANGE_K, over_span, temperature_channel};
use crate::filter::{median, running_median};
use crate::log::FlightLog;

/// How far the altimeter's own temperature may move from its pad value before apogee, K, before
/// the log gets a note (`docs/research/altimeter-bay-temperature.md`, *What this suggests*,
/// item 4). The sample's largest change at apogee is +6.7 K, on one log, itself past the line.
pub const SENSOR_MOVE_K: f64 = 3.0;
/// How fast it may change, K/s, by the same rule, over [`SENSOR_RATE_SPAN_S`].
pub const SENSOR_RATE_K_PER_S: f64 = 1.0;
/// The least time between the two samples a rate is taken over, s: HPR Sim's choice. A column
/// written to a whole degree steps by 1 K between two samples however slowly it changes, so a
/// rate over less than a second would read one step as a fast change. Over a second or more one
/// step reads 1 K/s at most, which is inside the line.
pub const SENSOR_RATE_SPAN_S: f64 = 1.0;
/// The most of the pad the pad's temperature is taken over, s, back from the pad's last sample:
/// the 5 s before liftoff the research note takes it over (its §2). A board may warm for minutes
/// on the pad (its §4), which isn't the climb's change.
pub const SENSOR_PAD_S: f64 = 5.0;
/// The running median's span over the temperature, s: the second about apogee the research note
/// takes its reading over. It sets aside a spike shorter than half of it; a column sampled once
/// a second or slower isn't filtered.
pub const SENSOR_MEDIAN_S: f64 = 1.0;

/// The page a note of the sensor's temperature points to: the research note with the sample.
const NOTE_URL: &str = "https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-bay-temperature.md";

/// The altimeter's own temperature from the pad to apogee.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensorTemperature {
    /// The temperature's column, as the file writes it.
    pub column: String,
    /// Its value at the pad, K: the median over the pad's last [`SENSOR_PAD_S`], or the sample
    /// nearest the log's start where the log holds no pad.
    pub pad_k: f64,
    /// The filtered temperature furthest from the pad's, from the pad's last [`SENSOR_PAD_S`] to
    /// apogee, less the pad's, K: positive where the sensor warmed.
    pub largest_move_k: f64,
    /// When it read that, s on the temperature's clock.
    pub largest_move_time_s: f64,
    /// The fastest it changed over the same span, K/s, positive where it warmed: between each
    /// sample and the first at least [`SENSOR_RATE_SPAN_S`] after it. `None` where no two samples
    /// lie that far apart.
    pub fastest_rate_k_per_s: Option<f64>,
    /// Whether the move passes [`SENSOR_MOVE_K`] or the rate [`SENSOR_RATE_K_PER_S`], each edge
    /// exclusive: the lines at which the research note asks for a note beside the apogee.
    pub past_the_lines: bool,
}

impl SensorTemperature {
    /// The note beside the apogee where the sensor moved past a line, naming the change and
    /// where the research note is; `None` inside both. The column is the log's temperature,
    /// which the readings take as the altimeter's own.
    #[must_use]
    pub fn note(&self) -> Option<String> {
        if !self.past_the_lines {
            return None;
        }
        let rate = self
            .fastest_rate_k_per_s
            .map(|rate| format!(", and changed by up to {rate:+.2} K/s"))
            .unwrap_or_default();
        Some(format!(
            "the log's temperature (`{}`), taken as the altimeter's own, moved {:+.2} K from \
             its pad value before apogee{rate}. That is past the {SENSOR_MOVE_K} K or \
             {SENSOR_RATE_K_PER_S} K/s at which the research note behind leaving the sensor's \
             temperature out of the apogee asks for a note. The apogee is as read; nothing \
             sizes that term or its sign on a log like this one ({NOTE_URL})",
            self.column, self.largest_move_k
        ))
    }
}

/// The altimeter's own temperature from the pad's last sample at `pad_span_s.1` to the apogee at
/// `apogee_s`, both on the track's clock, which the temperature's is taken to share. `None` where
/// the log has no temperature, one that is a unit's zero throughout ([`super::UNIT_ZEROS_K`]), a pad
/// value outside [`LOGGED_AIR_RANGE_K`], or no sample from the pad to apogee. A sample outside
/// that range isn't a sensor's reading and is left out.
pub(super) fn read(
    log: &FlightLog,
    pad_span_s: (f64, f64),
    apogee_s: f64,
) -> Option<SensorTemperature> {
    let (column, time_s, values) = temperature_channel(log)?;
    let in_range = |value: f64| (LOGGED_AIR_RANGE_K.0..=LOGGED_AIR_RANGE_K.1).contains(&value);
    let pad_from = pad_span_s.0.max(pad_span_s.1 - SENSOR_PAD_S);
    let pad_k = over_span(time_s, values, (pad_from, pad_span_s.1)).filter(|pad| in_range(*pad))?;
    let mut samples: Vec<(f64, f64)> = time_s
        .iter()
        .zip(values)
        .filter(|(t, v)| t.is_finite() && in_range(**v) && (pad_from..=apogee_s).contains(*t))
        .map(|(t, v)| (*t, *v))
        .collect();
    samples.sort_by(|a, b| a.0.total_cmp(&b.0));
    let times: Vec<f64> = samples.iter().map(|(t, _)| *t).collect();
    let raw: Vec<f64> = samples.iter().map(|(_, v)| *v).collect();
    let mut gaps: Vec<f64> = times.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let half = median(&mut gaps)
        .filter(|interval| *interval > 0.0)
        .map_or(0, |interval| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a positive, finite count of samples, rounded down, capped below"
            )]
            let half = (0.5 * SENSOR_MEDIAN_S / interval * (1.0 + 1e-9)).floor() as usize;
            half.min(MAX_MEDIAN_HALF_WINDOW)
        });
    let filtered = running_median(&raw, half);
    let (largest_move_time_s, largest_move_k) = times
        .iter()
        .zip(&filtered)
        .map(|(t, value)| (*t, value - pad_k))
        .fold(None, |best: Option<(f64, f64)>, item| match best {
            Some(held) if item.1.abs() > held.1.abs() => Some(item),
            None => Some(item),
            held => held,
        })?;
    let mut later = 0;
    let mut fastest: Option<f64> = None;
    for (index, from_s) in times.iter().enumerate() {
        while later < times.len() && times[later] - from_s < SENSOR_RATE_SPAN_S {
            later += 1;
        }
        let Some(to_s) = times.get(later) else { break };
        let rate = (filtered[later] - filtered[index]) / (to_s - from_s);
        if fastest.is_none_or(|held| rate.abs() > held.abs()) {
            fastest = Some(rate);
        }
    }
    let within = |value: f64, line: f64| value.abs() <= line;
    Some(SensorTemperature {
        column,
        pad_k,
        largest_move_k,
        largest_move_time_s,
        fastest_rate_k_per_s: fastest,
        past_the_lines: !within(largest_move_k, SENSOR_MOVE_K)
            || fastest.is_some_and(|rate| !within(rate, SENSOR_RATE_K_PER_S)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::{Channel, LogFormat, Quantity, Stated};
    use crate::readings::read as read_log;
    use hpr_core::gravity::STANDARD_GRAVITY_MPS2 as G;

    /// Liftoff's time in [`log`]'s flight, s.
    const LIFTOFF_S: f64 = 8.0;
    /// Its apogee's, s: 2 s at 4 g, then an 8 s coast.
    const APOGEE_S: f64 = 18.0;

    /// An 8 s pad, a climb at 4 g for 2 s, a vacuum coast to 392 m at 18 s, then down at 10 m/s.
    fn height(t: f64) -> f64 {
        let t = t - LIFTOFF_S;
        if t <= 0.0 {
            0.0
        } else if t < 2.0 {
            2.0 * G * t * t
        } else if t < 10.0 {
            let c = t - 2.0;
            8.0 * G + 8.0 * G * c - 0.5 * G * c * c
        } else {
            (40.0 * G - 10.0 * (t - 10.0)).max(0.0)
        }
    }

    /// The flight every 0.05 s to 70 s, with `temperature` K on a clock every `every_s`, if any.
    fn log(temperature: Option<(f64, &dyn Fn(f64) -> f64)>) -> FlightLog {
        let clock = |dt: f64| -> Vec<f64> {
            (0..)
                .map(|i| f64::from(i) * dt)
                .take_while(|t| *t <= 70.0 + 1e-9)
                .collect()
        };
        let time_s = clock(0.05);
        FlightLog {
            format: LogFormat::PerfectFlitePf2,
            logger: "PerfectFlite Pnut".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
            altitude_m: time_s.iter().map(|t| height(*t)).collect(),
            time_s,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels: temperature
                .map(|(every_s, value)| {
                    let times = clock(every_s);
                    let values = times.iter().map(|t| value(*t)).collect();
                    Channel::new("Temp (K)", Quantity::Temperature, times, values)
                })
                .into_iter()
                .collect(),
            events: Vec::new(),
            notes: Vec::new(),
        }
    }

    fn sensor(every_s: f64, value: impl Fn(f64) -> f64) -> SensorTemperature {
        let read = read_log(&log(Some((every_s, &value))));
        let apogee = read.apogee.value().unwrap();
        assert!((apogee.time_s - APOGEE_S).abs() < 0.1, "{}", apogee.time_s);
        read.sensor_temperature.unwrap()
    }

    /// A ramp of `rate` K/s from liftoff that stops `most` K from the pad's 300 K.
    fn ramp(rate: f64, most: f64) -> impl Fn(f64) -> f64 {
        move |t| 300.0 + (rate * (t - LIFTOFF_S).max(0.0)).clamp(-most.abs(), most.abs())
    }

    /// A log with no temperature gets none, and no note; one whose sensor holds its pad value is
    /// read and is inside both lines.
    #[test]
    fn a_sensor_that_holds_its_pad_value_gets_no_note() {
        let without = read_log(&log(None));
        assert!(without.apogee.value().is_some());
        assert_eq!(without.sensor_temperature, None);

        let held = sensor(0.05, |_| 300.0);
        assert_eq!(held.column, "Temp (K)");
        assert_eq!(held.pad_k, 300.0);
        assert_eq!(held.largest_move_k, 0.0);
        assert_eq!(held.fastest_rate_k_per_s, Some(0.0));
        assert!(!held.past_the_lines);
        assert_eq!(held.note(), None);
    }

    /// The move's line is 3 K from the pad's value, its edge inside, warming or cooling.
    #[test]
    fn a_move_past_three_kelvin_gets_a_note() {
        for sign in [1.0, -1.0] {
            let at = sensor(0.05, ramp(sign * 0.5, 3.0));
            assert_eq!(at.largest_move_k, sign * 3.0);
            assert!(!at.past_the_lines, "{at:?}");
            let past = sensor(0.05, ramp(sign * 0.5, 3.01));
            assert!((past.largest_move_k - sign * 3.01).abs() < 1e-9);
            assert!(past.past_the_lines);
            // The rate stayed inside its own line: the move alone fires.
            assert!(past.fastest_rate_k_per_s.unwrap().abs() < 0.51);
            let note = past.note().unwrap();
            // Two decimals, so a move just past the line doesn't print as the line itself.
            let moved = if sign > 0.0 {
                "moved +3.01 K"
            } else {
                "moved -3.01 K"
            };
            assert!(note.contains(moved), "{note}");
            assert!(note.contains("`Temp (K)`"), "{note}");
            assert!(note.contains("altimeter-bay-temperature.md"), "{note}");
        }
    }

    /// The rate's line is 1 K/s over a second, its edge inside, with the move under 3 K.
    #[test]
    fn a_rate_past_one_kelvin_a_second_gets_a_note() {
        // Every half second, so the ramp's samples are exact and a second apart in pairs.
        let at = sensor(0.5, ramp(1.0, 2.0));
        assert_eq!(at.largest_move_k, 2.0);
        assert_eq!(at.fastest_rate_k_per_s, Some(1.0));
        assert!(!at.past_the_lines, "{at:?}");
        let past = sensor(0.5, ramp(1.02, 2.0));
        assert!((past.fastest_rate_k_per_s.unwrap() - 1.02).abs() < 1e-9);
        assert_eq!(past.largest_move_k, 2.0);
        assert!(past.past_the_lines);
        assert!(past.note().unwrap().contains("up to +1.02 K/s"));
        let cooling = sensor(0.5, ramp(-1.02, 2.0));
        assert!(cooling.past_the_lines);
        assert!(cooling.note().unwrap().contains("up to -1.02 K/s"));
        // A column written to a whole degree steps by 1 K between two samples: no fast change.
        let stepped = sensor(0.05, |t| (300.0 + 0.2 * (t - LIFTOFF_S).max(0.0)).floor());
        assert!(stepped.fastest_rate_k_per_s.unwrap() <= 1.0, "{stepped:?}");
        assert!(!stepped.past_the_lines);
    }

    /// What isn't the climb's change doesn't count: a spike of two samples, the cooling after
    /// apogee, and a pad that warmed for its 8 s up to liftoff.
    #[test]
    fn spikes_the_descent_and_a_warming_pad_are_not_the_climbs_change() {
        let spike = sensor(0.05, |t| {
            if (12.0..12.09).contains(&t) {
                350.0
            } else {
                300.0
            }
        });
        assert_eq!(spike.largest_move_k, 0.0);
        assert!(!spike.past_the_lines);

        let after = sensor(0.05, |t| 300.0 - 2.0 * (t - APOGEE_S - 0.5).max(0.0));
        assert!(after.largest_move_k.abs() < 1e-9, "{after:?}");
        assert!(!after.past_the_lines);

        // +4.8 K over the 8 s pad, then held: the pad's value is its last 5 s'.
        let warmed = sensor(0.05, |t| 300.0 + 0.6 * t.min(LIFTOFF_S));
        assert!((warmed.pad_k - (300.0 + 0.6 * (LIFTOFF_S - 2.5))).abs() < 0.2);
        assert!(warmed.largest_move_k.abs() <= 3.0, "{warmed:?}");
        assert!(!warmed.past_the_lines);
    }

    /// A column that isn't a sensor's gives none: a unit's zero throughout, or a pad value no
    /// air has. A sample out of range is left out of the climb's.
    #[test]
    fn a_column_that_isnt_a_sensors_is_not_read() {
        let zeros = read_log(&log(Some((0.05, &|_| 273.15))));
        assert_eq!(zeros.sensor_temperature, None);
        let hot = read_log(&log(Some((0.05, &|_| 500.0))));
        assert_eq!(hot.sensor_temperature, None);
        // At one sample a second nothing is filtered, and a reading of 0 K is still no sensor's.
        let dropout = sensor(1.0, |t| if (t - 12.0).abs() < 0.1 { 0.0 } else { 300.0 });
        assert_eq!(dropout.largest_move_k, 0.0);
        assert!(!dropout.past_the_lines);
        // Nor is a sample that isn't a number: it is left out, and moves nothing.
        let broken = sensor(1.0, |t| {
            if (t - 12.0).abs() < 0.1 {
                f64::NAN
            } else {
                300.0
            }
        });
        assert_eq!(broken.largest_move_k, 0.0);
        assert_eq!(broken.fastest_rate_k_per_s, Some(0.0));
        assert!(!broken.past_the_lines);
    }

    /// The lines are the research note's, and the note goes by the flag alone.
    #[test]
    fn the_lines_are_three_kelvin_and_one_kelvin_a_second() {
        assert_eq!(SENSOR_MOVE_K, 3.0);
        assert_eq!(SENSOR_RATE_K_PER_S, 1.0);
        let held = sensor(0.05, |_| 300.0);
        assert!(held.note().is_none());
        // `note` goes by the flag alone.
        let flagged = SensorTemperature {
            past_the_lines: true,
            fastest_rate_k_per_s: None,
            ..held
        };
        let note = flagged.note().unwrap();
        assert!(
            note.contains("moved +0.00 K") && !note.contains("K/s."),
            "{note}"
        );
        assert!(note.contains("past the 3 K or 1 K/s"), "{note}");
    }
}
