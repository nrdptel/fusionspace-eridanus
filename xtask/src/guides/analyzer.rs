//! The analyzer's guide (M10.2b4, ADR-447): its landing page, *FusionSpace HPR · Analyzer*, and
//! *A tour of the analyzer*.
//!
//! Both pages' numbers are quotes from the residuals report, which reads the public teams' logs
//! as `hpr analyze` reads any log and sets each beside HPR Sim's flight of the team's design. The
//! tour's end is a public flight picked by a rule ([`median_flight`]), never by hand: among the
//! flights whose log reaches the landing and whose apogee both sides read, the one whose apogee
//! miss, without its sign, is the median.

use super::{Quote, Reports, fixed, meters, percent, signed_percent};

/// The landing page.
pub(super) const LANDING: &str = "docs/the-analyzer.md";
/// The comparison with other log tools.
pub(super) const COMPARED: &str = crate::features::ANALYZER.page;
/// The tour.
pub(super) const TOUR: &str = "docs/analyzer-tour.md";
/// The analyzer's residuals against the public teams' logs (M7.3a).
pub(super) const RESIDUALS: &str = "validation/reports/flight-residuals.json";
/// That report's page, read for its ERA5 credit and its known issues' words.
pub(super) const RESIDUALS_PAGE: &str = "validation/reports/flight-residuals.md";

/// A flight's apogee as both sides read it, by its pointer in [`RESIDUALS`].
struct Apogee {
    /// The flight's place in the report's list.
    at: usize,
    /// The flight's pointer, `/flights/<at>`.
    flight: String,
    /// The apogee-height row's pointer, `/flights/<at>/rows/<row>`.
    row: String,
}

/// How many flights the report holds, counted from its list, so a flight dropped from it changes
/// the count a page shows.
fn flight_count(r: &Reports) -> Result<usize, String> {
    match r.get(RESIDUALS, "/flights")?.as_array().map_or(0, Vec::len) {
        0 => Err(format!("{RESIDUALS} holds no flights")),
        flights => Ok(flights),
    }
}

/// The pointer of flight `at`'s apogee-height row. Finding it reads the rows' names, which is a
/// lookup, not a value a quote shows, so they aren't recorded.
fn apogee_row(r: &Reports, at: usize) -> Result<String, String> {
    let rows = r
        .files
        .get(RESIDUALS)
        .and_then(|report| report.pointer(&format!("/flights/{at}/rows")))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| format!("{RESIDUALS}'s flight {at} has no rows"))?;
    let row = rows
        .iter()
        .position(|row| row["what"].as_str() == Some("apogee_height"))
        .ok_or_else(|| format!("{RESIDUALS}'s flight {at} has no apogee_height row"))?;
    Ok(format!("/flights/{at}/rows/{row}"))
}

/// Whether both the log and the simulation read the apogee at `row` as a value. A floor, a
/// reading that gives only a lower end, isn't one: its miss would be a bound, not a miss.
fn read_on_both(r: &Reports, row: &str) -> Result<bool, String> {
    for side in ["logged", "simulated"] {
        if r.text(RESIDUALS, &format!("{row}/{side}/status"))? != "read"
            || r.flag(RESIDUALS, &format!("{row}/{side}/is_floor"))?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The flights whose apogee both sides read, in the report's order.
fn apogees(r: &Reports) -> Result<Vec<Apogee>, String> {
    let mut read = Vec::new();
    for at in 0..flight_count(r)? {
        let row = apogee_row(r, at)?;
        if read_on_both(r, &row)? {
            read.push(Apogee {
                at,
                flight: format!("/flights/{at}"),
                row,
            });
        }
    }
    if read.is_empty() {
        return Err(format!("{RESIDUALS} reads no apogee on both sides"));
    }
    Ok(read)
}

/// A flight's apogee miss in percent: the simulated apogee less the logged one, over the logged
/// one, so a negative miss read low, as the simulator's guide writes a miss.
fn miss(r: &Reports, apogee: &Apogee) -> Result<f64, String> {
    let logged = r.number(RESIDUALS, &format!("{}/logged/value", apogee.row))?;
    let simulated = r.number(RESIDUALS, &format!("{}/simulated/value", apogee.row))?;
    if logged <= 0.0 {
        return Err(format!("{}'s logged apogee is {logged} m", apogee.flight));
    }
    Ok((simulated - logged) / logged * 100.0)
}

/// Every flight's apogee miss, of those both sides read.
fn misses(r: &Reports) -> Result<Vec<f64>, String> {
    apogees(r)?.iter().map(|apogee| miss(r, apogee)).collect()
}

/// The flights the rule picks among: those whose log reaches the landing, of those whose apogee
/// both sides read.
fn eligible(r: &Reports) -> Result<Vec<Apogee>, String> {
    let mut flights = Vec::new();
    for apogee in apogees(r)? {
        if r.flag(RESIDUALS, &format!("{}/reaches_landing", apogee.flight))? {
            flights.push(apogee);
        }
    }
    if flights.is_empty() {
        return Err(format!(
            "{RESIDUALS} has no flight that reaches its landing"
        ));
    }
    Ok(flights)
}

/// The flight the tour ends on: of the [`eligible`] flights, the one whose apogee miss, without
/// its sign, is the median, the lower of the two middle ones of an even count, ties broken by the
/// report's order. A rerun that moves the middle names another flight. The tour also gives the
/// apogee's time, so a median flight whose time either side withholds fails the quotes closed
/// ([`readings`]) rather than passing to another flight.
fn median_flight(r: &Reports) -> Result<Apogee, String> {
    let mut flights: Vec<(f64, Apogee)> = eligible(r)?
        .into_iter()
        .map(|apogee| Ok((miss(r, &apogee)?.abs(), apogee)))
        .collect::<Result<_, String>>()?;
    flights.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.at.cmp(&b.1.at)));
    let middle = (flights.len() - 1) / 2;
    Ok(flights.swap_remove(middle).1)
}

/// A flight's title without the motor its report names in brackets at the end: "Genesis, EuRoC
/// 2023". The site reads a bare designation as a label, and the guide names the flight.
fn title(r: &Reports, flight: &str) -> Result<String, String> {
    let title = r.text(RESIDUALS, &format!("{flight}/title"))?;
    Ok(match title.rfind(" (") {
        Some(at) if title.ends_with(')') => title[..at].to_owned(),
        _ => title.to_owned(),
    })
}

/// The analyzer's comparison page's quotes: the residuals it gives as what has been measured, and
/// the weather's credit. Its table is written from its record (`features.rs`).
pub(super) fn compared_quotes() -> Vec<Quote> {
    vec![
        Quote {
            template: "It has read {} public teams' logs, each beside HPR Sim's flight of the \
                       team's design. Where it read the apogee, HPR Sim's simulated apogee missed \
                       the logged one by {} on average without signs",
            holes: |r| {
                let (_, _, unsigned, _) = spread(r)?;
                Ok(vec![flight_count(r)?.to_string(), unsigned])
            },
        },
        copernicus(),
    ]
}

/// The landing page's quotes.
pub(super) fn landing_quotes() -> Vec<Quote> {
    vec![
        Quote {
            template: "read {} public teams' logs, each beside HPR Sim's flight of the team's \
                       design in its day's reanalyzed weather",
            holes: |r| Ok(vec![flight_count(r)?.to_string()]),
        },
        Quote {
            template: "It read the apogee from {} of them and withheld the other's. HPR Sim's \
                       apogees missed those {} by {} to {} one by one, {} on average without \
                       signs",
            holes: |r| {
                let read = withheld_one(r)?;
                let (least, most, unsigned, _) = spread(r)?;
                Ok(vec![
                    read.to_string(),
                    read.to_string(),
                    least,
                    most,
                    unsigned,
                ])
            },
        },
        copernicus(),
    ]
}

/// The ERA5 weather's credit, with the years the residuals report's page gives: its flights fly
/// in the weather RocketPy's examples read, which that page attributes.
fn copernicus() -> Quote {
    Quote {
        template: "generated using Copernicus Climate Change Service information {}, and contains \
                   modified Copernicus Climate Change Service information {}",
        holes: |r| {
            Ok(vec![
                r.copernicus_year_in(RESIDUALS_PAGE, "generated using")?,
                r.copernicus_year_in(RESIDUALS_PAGE, "contains modified")?,
            ])
        },
    }
}

/// The pointer of the apogee-height row of the one flight whose apogee isn't read on both sides,
/// when the log withholds it and the simulation reads it, as the pages say ("withheld the
/// other's"); else an error asking for the pages to be reworded.
fn withheld_row(r: &Reports) -> Result<String, String> {
    let mut rows = Vec::new();
    for at in 0..flight_count(r)? {
        let row = apogee_row(r, at)?;
        if !read_on_both(r, &row)? {
            rows.push(row);
        }
    }
    let [row] = rows.as_slice() else {
        return Err(format!(
            "{RESIDUALS} leaves {} flights' apogees unread on a side, not one: reword the \
             analyzer's pages and their quotes",
            rows.len()
        ));
    };
    if r.text(RESIDUALS, &format!("{row}/logged/status"))? != "withheld"
        || r.text(RESIDUALS, &format!("{row}/simulated/status"))? != "read"
    {
        return Err(format!(
            "{row} isn't an apogee the log withholds and the simulation reads: reword the \
             analyzer's pages and their quotes"
        ));
    }
    Ok(row.clone())
}

/// How many flights' apogees both sides read, when exactly one flight's is withheld by its log
/// ([`withheld_row`]).
fn withheld_one(r: &Reports) -> Result<usize, String> {
    withheld_row(r)?;
    apogees(r).map(|read| read.len())
}

/// The apogee misses' spread over every flight both sides read: the least and the largest, signed,
/// and the means without and with their signs, as the pages write them.
fn spread(r: &Reports) -> Result<(String, String, String, String), String> {
    let misses = misses(r)?;
    let least = misses.iter().copied().fold(f64::INFINITY, f64::min);
    let most = misses.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let count = misses.len() as f64;
    let unsigned = misses.iter().map(|miss| miss.abs()).sum::<f64>() / count;
    let signed = misses.iter().sum::<f64>() / count;
    Ok((
        signed_percent(least, 1),
        signed_percent(most, 1),
        percent(unsigned, super::MEAN_DECIMALS),
        signed_percent(signed, super::MEAN_DECIMALS),
    ))
}

/// The median flight's readings, as the report gives them.
struct Readings {
    logged: f64,
    bound: f64,
    low: f64,
    high: f64,
    simulated: f64,
    logged_s: f64,
    simulated_s: f64,
}

/// The pointer of flight `flight`'s row `what`. A lookup, as [`apogee_row`]'s.
fn row(r: &Reports, flight: &str, what: &str) -> Result<String, String> {
    let rows = r
        .files
        .get(RESIDUALS)
        .and_then(|report| report.pointer(&format!("{flight}/rows")))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| format!("{RESIDUALS}'s {flight} has no rows"))?;
    let at = rows
        .iter()
        .position(|row| row["what"].as_str() == Some(what))
        .ok_or_else(|| format!("{RESIDUALS}'s {flight} has no {what} row"))?;
    Ok(format!("{flight}/rows/{at}"))
}

/// The median flight's apogee readings: its height on both sides, the log's bound and interval,
/// and its time on both sides.
fn readings(r: &Reports) -> Result<Readings, String> {
    let it = median_flight(r)?;
    let height = |field: &str| r.number(RESIDUALS, &format!("{}/{field}", it.row));
    let time = row(r, &it.flight, "apogee_time")?;
    for side in ["logged", "simulated"] {
        if r.text(RESIDUALS, &format!("{time}/{side}/status"))? != "read" {
            return Err(format!(
                "{}'s apogee time isn't read on its {side} side",
                it.flight
            ));
        }
    }
    let seconds = |field: &str| r.number(RESIDUALS, &format!("{time}/{field}"));
    Ok(Readings {
        logged: height("logged/value")?,
        bound: height("logged/bound")?,
        low: height("logged/interval/low")?,
        high: height("logged/interval/high")?,
        simulated: height("simulated/value")?,
        logged_s: seconds("logged/value")?,
        simulated_s: seconds("simulated/value")?,
    })
}

/// Which way a miss read: "low" below the log, else "high".
fn read(miss: f64) -> &'static str {
    if miss < 0.0 { "low" } else { "high" }
}

/// Where the simulated apogee sits against the log's interval.
fn against_interval(it: &Readings) -> &'static str {
    if it.simulated < it.low {
        "below"
    } else if it.simulated > it.high {
        "above"
    } else {
        "inside"
    }
}

/// The tour's quotes.
pub(super) fn tour_quotes() -> Vec<Quote> {
    vec![
        Quote {
            template: "It's one of {} public teams' logs set beside HPR Sim's flight. Where the \
                       analyzer read the apogee, HPR Sim's missed the logged one by {} on average without signs",
            holes: |r| Ok(vec![flight_count(r)?.to_string(), spread(r)?.2]),
        },
        Quote {
            template: "Of the {} flights whose log reaches the landing and reads the apogee, it \
                       takes the one whose miss, without its sign, is the median. That's {}, the \
                       report's case {}",
            holes: |r| {
                let it = median_flight(r)?;
                Ok(vec![
                    eligible(r)?.len().to_string(),
                    title(r, &it.flight)?,
                    r.text(RESIDUALS, &format!("{}/id", it.flight))?.to_owned(),
                ])
            },
        },
        Quote {
            template: "{}'s log read the apogee at {} above the pad, {} s after liftoff. Its \
                       bound is {}, and its interval runs from {} to {}",
            holes: |r| {
                let it = median_flight(r)?;
                let name = title(r, &it.flight)?;
                let name = name.split(',').next().unwrap_or(&name).to_owned();
                let at = readings(r)?;
                Ok(vec![
                    name,
                    meters(at.logged, 0),
                    fixed(at.logged_s, 2),
                    meters(at.bound, 0),
                    meters(at.low, 0),
                    meters(at.high, 0),
                ])
            },
        },
        Quote {
            template: "Read the same way, HPR Sim's flight of its design topped out at {}, at {} s. \
                       That's a miss of {}, so HPR Sim read {}, {} the log's interval",
            holes: |r| {
                let at = readings(r)?;
                let miss = miss(r, &median_flight(r)?)?;
                Ok(vec![
                    meters(at.simulated, 0),
                    fixed(at.simulated_s, 2),
                    signed_percent(miss, 1),
                    read(miss).to_owned(),
                    against_interval(&at).to_owned(),
                ])
            },
        },
        Quote {
            template: "The log's own bound is {} than the gap between them",
            holes: |r| {
                let at = readings(r)?;
                Ok(vec![
                    if at.bound > (at.simulated - at.logged).abs() {
                        "wider"
                    } else {
                        "narrower"
                    }
                    .to_owned(),
                ])
            },
        },
        Quote {
            template: "For a waiver or a field's ceiling, {}",
            holes: |r| {
                // A miss is simulated less logged, over logged, so a negative one read low: the
                // side that flatters a ceiling
                // (`the_median_flights_miss_follows_from_its_readings_as_written` pins the sign).
                Ok(vec![
                    if miss(r, &median_flight(r)?)? < 0.0 {
                        "a low reading is the side that flatters: the rocket climbs past the \
                         height that was planned for"
                    } else {
                        "a high reading mainly costs height: the rocket tops out below the height \
                         that was planned for"
                    }
                    .to_owned(),
                ])
            },
        },
        Quote {
            template: "Of the report's {} logs, the analyzer read the apogee from {}. It withheld \
                       the other's: that log's top is a spike",
            holes: |r| {
                let read = withheld_one(r)?;
                // The page gives the withheld log's reason in words: hold it to the report's.
                let row = withheld_row(r)?;
                let detail = r.text(RESIDUALS, &format!("{row}/logged/detail"))?;
                if !detail.contains("Its top is a spike, such as a charge's") {
                    return Err(format!(
                        "the withheld apogee's reason is now \"{detail}\": reword the tour"
                    ));
                }
                Ok(vec![flight_count(r)?.to_string(), read.to_string()])
            },
        },
        Quote {
            template: "On those {}, HPR Sim's apogee missed by {} to {} one by one, {} on average \
                       without signs and {} with them",
            holes: |r| {
                let (least, most, unsigned, signed) = spread(r)?;
                // The paragraph goes on to the report's known issues in words: hold them to its.
                let page = r.text(RESIDUALS_PAGE, "")?;
                for words in [
                    "the altimeter is taken as barometric without evidence",
                    "the design's fin edges are guesses",
                ] {
                    if !page.contains(words) {
                        return Err(format!("{RESIDUALS_PAGE} no longer says \"{words}\""));
                    }
                }
                Ok(vec![
                    apogees(r)?.len().to_string(),
                    least,
                    most,
                    unsigned,
                    signed,
                ])
            },
        },
        copernicus(),
    ]
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use serde_json::json;

    use super::super::{Reports, written};
    use super::*;

    /// Reports holding flights with these (logged, simulated, reaches landing) apogees, ids `f0`,
    /// `f1`, …; a logged apogee of `None` is withheld.
    fn with(flights: &[(Option<f64>, f64, bool)]) -> Reports {
        let flights: Vec<_> = flights
            .iter()
            .enumerate()
            .map(|(at, (logged, simulated, landing))| {
                let logged = match logged {
                    Some(value) => json!({ "status": "read", "value": value, "is_floor": false }),
                    None => json!({ "status": "withheld", "detail": "a spike" }),
                };
                json!({
                    "id": format!("f{at}"),
                    "title": format!("F{at}, a team, 2023 (L995)"),
                    "reaches_landing": landing,
                    "rows": [
                        { "what": "apogee_time" },
                        {
                            "what": "apogee_height",
                            "logged": logged,
                            "simulated": {
                                "status": "read",
                                "value": simulated,
                                "is_floor": false
                            }
                        }
                    ]
                })
            })
            .collect();
        let mut files = std::collections::BTreeMap::new();
        files.insert(RESIDUALS, json!({ "flights": flights }));
        Reports {
            files,
            read: RefCell::new(Vec::new()),
        }
    }

    /// Sets the field at `pointer` of [`RESIDUALS`] in `r` to `value`.
    fn set(r: &mut Reports, pointer: &str, value: serde_json::Value) {
        let file = r.files.get_mut(RESIDUALS).unwrap();
        *file.pointer_mut(pointer).unwrap() = value;
    }

    fn picked(flights: &[(Option<f64>, f64, bool)]) -> String {
        name(&with(flights))
    }

    /// The id of the flight the rule picks in `r`.
    fn name(r: &Reports) -> String {
        let it = median_flight(r).unwrap();
        r.text(RESIDUALS, &format!("{}/id", it.flight))
            .unwrap()
            .to_owned()
    }

    /// The rule picks the middle miss without its sign among the flights that reach their landing
    /// and read the apogee on both sides, the lower of the two middle ones of an even count.
    #[test]
    fn the_tour_ends_on_the_median_miss_by_rule() {
        // Misses of −10%, +2% and +5%: without signs 2, 5 and 10, so the middle is f2's.
        assert_eq!(
            picked(&[
                (Some(100.0), 90.0, true),
                (Some(100.0), 102.0, true),
                (Some(100.0), 105.0, true)
            ]),
            "f2"
        );
        // Without its sign: −3% is the middle of 1%, 3% and 5%.
        assert_eq!(
            picked(&[
                (Some(100.0), 105.0, true),
                (Some(100.0), 97.0, true),
                (Some(100.0), 101.0, true)
            ]),
            "f1"
        );
        // A flight that doesn't reach its landing, or whose apogee the log withholds, is passed
        // over: of the two left, the lower middle (1%).
        assert_eq!(
            picked(&[
                (Some(100.0), 103.0, false),
                (None, 100.0, true),
                (Some(100.0), 101.0, true),
                (Some(100.0), 109.0, true)
            ]),
            "f2"
        );
        // Equal misses without their signs go by the report's order.
        assert_eq!(
            picked(&[(Some(100.0), 95.0, true), (Some(100.0), 105.0, true)]),
            "f0"
        );
        assert_eq!(
            picked(&[(Some(100.0), 105.0, true), (Some(100.0), 95.0, true)]),
            "f0"
        );
        // No flight that reaches its landing fails closed.
        assert!(median_flight(&with(&[(Some(100.0), 101.0, false)])).is_err());
        assert!(median_flight(&with(&[])).is_err());
    }

    /// The spread counts only the apogees both sides read, and the pages' "the other's" holds
    /// only while exactly one flight's apogee is withheld.
    #[test]
    fn the_spread_is_over_the_apogees_read() {
        let r = with(&[
            (Some(100.0), 90.0, true),
            (None, 100.0, false),
            (Some(100.0), 104.0, false),
        ]);
        let (least, most, unsigned, signed) = spread(&r).unwrap();
        assert_eq!(
            (least.as_str(), most.as_str(), unsigned.as_str()),
            ("−10.0%", "+4.0%", "7.0%")
        );
        assert_eq!(signed, "−3.0%");
        assert_eq!(withheld_one(&r).unwrap(), 2);
        assert!(withheld_one(&with(&[(Some(100.0), 90.0, true)])).is_err());
    }

    /// A floor on either side, a reading of only a lower end, isn't read: the rule passes over it,
    /// and the spread leaves it out.
    #[test]
    fn a_floor_is_not_an_apogee_read() {
        let flights = [
            (Some(100.0), 90.0, true),
            (Some(100.0), 102.0, true),
            (Some(100.0), 105.0, true),
        ];
        assert_eq!(picked(&flights), "f2");
        for side in ["logged", "simulated"] {
            let mut r = with(&flights);
            set(
                &mut r,
                &format!("/flights/2/rows/1/{side}/is_floor"),
                json!(true),
            );
            // Of 2% and 10% left, the lower middle.
            assert_eq!(name(&r), "f1");
            assert_eq!(apogees(&r).unwrap().len(), 2);
            // The floor isn't a withheld log, so the pages' "withheld the other's" fails closed.
            assert!(withheld_one(&r).is_err());
        }
    }

    /// "Withheld the other's" needs the one flight unread on a side to be withheld by its log and
    /// read by the simulation.
    #[test]
    fn the_withheld_apogee_is_the_logs_alone() {
        let mut r = with(&[(Some(100.0), 90.0, true), (Some(100.0), 95.0, true)]);
        set(
            &mut r,
            "/flights/1/rows/1/simulated/status",
            json!("withheld"),
        );
        assert!(withheld_one(&r).is_err());
        let mut r = with(&[(Some(100.0), 90.0, true), (None, 95.0, true)]);
        assert_eq!(withheld_one(&r).unwrap(), 1);
        set(
            &mut r,
            "/flights/1/rows/1/simulated/status",
            json!("withheld"),
        );
        assert!(withheld_one(&r).is_err());
    }

    /// The simulated apogee is placed against the log's interval on each side, its ends inside.
    #[test]
    fn the_simulated_apogee_is_placed_against_the_logs_interval() {
        let at = |simulated: f64| Readings {
            logged: 100.0,
            bound: 10.0,
            low: 95.0,
            high: 105.0,
            simulated,
            logged_s: 10.0,
            simulated_s: 10.0,
        };
        assert_eq!(against_interval(&at(90.0)), "below");
        assert_eq!(against_interval(&at(95.0)), "inside");
        assert_eq!(against_interval(&at(100.0)), "inside");
        assert_eq!(against_interval(&at(105.0)), "inside");
        assert_eq!(against_interval(&at(110.0)), "above");
    }

    /// On the committed report, a reader's subtraction of the median flight's two apogees as the
    /// page writes them gives the report's miss at the page's precision, and its sign says which
    /// way HPR Sim read.
    #[test]
    fn the_median_flights_miss_follows_from_its_readings_as_written() {
        let root = crate::designs::root().unwrap();
        let r = Reports::load(&root).unwrap();
        let it = readings(&r).unwrap();
        let miss_now = miss(&r, &median_flight(&r).unwrap()).unwrap();
        let (logged, simulated) = (written(it.logged, 0), written(it.simulated, 0));
        let miss_written = (simulated - logged) / logged * 100.0;
        assert_eq!(signed_percent(miss_written, 1), signed_percent(miss_now, 1));
        assert_eq!(read(miss_now) == "low", simulated < logged);
        // The interval the page gives holds the logged apogee it gives.
        assert!(it.low <= it.logged && it.logged <= it.high);
    }
}
