//! Tests of the digits check.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use super::*;

/// Every figure of `text` outside code and math, as written, with where the check placed it.
fn placed(text: &str) -> Vec<(String, Placed)> {
    let read = read(text, Renderer::Site);
    let mut all = Vec::new();
    for passage in &read.passages {
        for (seen, placed) in place_all(passage) {
            all.push((seen.written.clone(), placed));
        }
    }
    all
}

/// Where the check placed the one figure of `text` written `written`.
fn place_of(text: &str, written: &str) -> Placed {
    let all = placed(text);
    let found: Vec<&(String, Placed)> = all.iter().filter(|(w, _)| w == written).collect();
    assert_eq!(found.len(), 1, "`{written}` in `{text}`: {all:?}");
    found[0].1
}

/// What the check counts on a page of `text`, with `listed` as the figures placed one by one.
fn tally_with(text: &str, listed: &str) -> Tally {
    let listed: Listings = toml::from_str(listed).unwrap();
    let mut tally = Tally::default();
    check_text("page.md", text, Renderer::Site, &listed.figure, &mut tally);
    tally
}

/// What the check finds wrong on a page of `text`.
fn problems(text: &str) -> Vec<String> {
    tally_with(text, "").problems
}

/// A sentence for each kind: (the sentence, a figure in it as written, the kind it is).
const EXAMPLES: [(&str, &str, &Kind); 28] = [
    (
        "The altimeter logged an apogee of 2,591 m (8,501 ft).",
        "2,591 m",
        &APOGEE_LOGGED,
    ),
    (
        "HPR Sim predicts an apogee of 780 m (2,560 ft).",
        "780 m",
        &APOGEE_SIMULATED,
    ),
    (
        "The mean apogee error against the logs is 8.8%.",
        "8.8%",
        &ERROR_MEAN,
    ),
    (
        "This flight's simulated apogee is 10.39% above its log's.",
        "10.39%",
        &ERROR_FLIGHT,
    ),
    (
        "The accelerometer logged a top speed of 251 m/s (823 ft/s).",
        "251 m/s",
        &SPEED_LOGGED,
    ),
    (
        "On the scale the rocket weighed 5.012 kg (11.05 lb).",
        "5.012 kg",
        &MASS_WEIGHED,
    ),
    (
        "The design file gives the rocket a mass of 5.0 kg (11 lb).",
        "5.0 kg",
        &MASS_FILE,
    ),
    (
        "The rocket balanced with its center of gravity 0.811 m (31.9 in) from the nose.",
        "0.811 m",
        &CG_BALANCED,
    ),
    (
        "The stability margin is 1.70 calibers.",
        "1.70 calibers",
        &MARGIN,
    ),
    ("The stability margin off the rail is 1.7.", "1.7", &MARGIN),
    ("The drag coefficient is 0.557.", "0.557", &DRAG_COEFFICIENT),
    (
        "The motor's total impulse is 2,772 N·s.",
        "2,772 N·s",
        &IMPULSE,
    ),
    ("It has a burn time of 2.53 s.", "2.53 s", &BURN_TIME),
    (
        "The air temperature that morning was 21.4 °C.",
        "21.4 °C",
        &AIR_TEMPERATURE,
    ),
    ("The wind blows at 5.2 m/s (11.6 mph).", "5.2 m/s", &WIND),
    (
        "Under the main it descends at 5.4 m/s (17.7 ft/s).",
        "5.4 m/s",
        &DESCENT_RATE,
    ),
    (
        "HPR Sim puts burnout at 251.3 m/s (824.5 ft/s).",
        "251.3 m/s",
        &SIMULATED_OTHER,
    ),
    (
        "The log puts apogee 12.42 s after liftoff.",
        "12.42 s",
        &LOGGED_OTHER,
    ),
    (
        "The RMS height difference along the trace is 3.21%.",
        "3.21%",
        &TRACE_RMS,
    ),
    (
        "The sounding gives a surface pressure of 1,013.25 hPa.",
        "1,013.25 hPa",
        &WEATHER_OTHER,
    ),
    (
        "The terrain model puts the pad at 1,402.3 m (4,600.7 ft).",
        "1,402.3 m",
        &TERRAIN,
    ),
    (
        "A share of 62.53% of the runs came down inside the field.",
        "62.53%",
        &STATISTIC,
    ),
    (
        "The fins flutter at 412.7 m/s (1,354 ft/s).",
        "412.7 m/s",
        &FLUTTER,
    ),
    (
        "The geoid stands 28.43 m (93.3 ft) above the ellipsoid there.",
        "28.43 m",
        &MEASURED_OTHER,
    ),
    (
        "HPR Sim's drag coefficient comes within 1.93% of the file's.",
        "1.93%",
        &DIFFERENCE,
    ),
    (
        "HPR Sim's margin reads 0.0125 calibers above OpenRocket's.",
        "0.0125 calibers",
        &CODE_DIFFERENCE,
    ),
    (
        "HPR Sim's margin is within 0.02 calibers of OpenRocket's.",
        "0.02 calibers",
        &AGREEMENT,
    ),
    ("The two runs agree within 1e-9.", "1e-9", &AGREEMENT),
];

#[test]
fn rule_g_allows_two_digits_of_the_uncertainty() {
    // The digits note's worked cases: u = 0.36 allows 2 decimals, 2.5 allows 1, 36 allows 0.
    assert_eq!(most_decimals(Known::Absolute(0.36), 1.0, 1.0), Some(2));
    assert_eq!(most_decimals(Known::Absolute(2.5), 1.0, 1.0), Some(1));
    assert_eq!(most_decimals(Known::Absolute(36.0), 1.0, 1.0), Some(0));
    // A logged apogee of 2,591 m is known to 0.4%, 10.4 m: whole meters.
    assert_eq!(most_decimals(Known::Relative(0.004), 2591.0, 1.0), Some(0));
    // A simulated one of 3,412 m to 13.3%, 454 m: tens, the note's "3,410 m".
    assert_eq!(most_decimals(Known::Relative(0.133), 3412.0, 1.0), Some(-1));
    // A mean error to 1.7 points: tenths. One flight's to 0.4 point: hundredths.
    assert_eq!(most_decimals(Known::Absolute(1.7), 8.83, 1.0), Some(1));
    assert_eq!(most_decimals(Known::Absolute(0.4), 10.39, 1.0), Some(2));
    // The sign of the value doesn't matter.
    assert_eq!(
        most_decimals(Known::Relative(0.133), -3412.0, 1.0),
        Some(-1)
    );
}

#[test]
fn rule_g_is_applied_in_the_figures_own_unit() {
    // 1 mm is 0.001 m (four decimals of a meter) and 1 mm (one decimal of a millimeter).
    assert_eq!(most_decimals(Known::Absolute(0.001), 0.811, 1.0), Some(4));
    assert_eq!(most_decimals(Known::Absolute(0.001), 811.0, 0.001), Some(1));
    // 1.4 m/s is 3.1 mph and 5.0 km/h: tenths in each.
    assert_eq!(most_decimals(Known::Absolute(1.4), 5.0, 1.0), Some(1));
    assert_eq!(most_decimals(Known::Absolute(1.4), 11.0, 0.447_04), Some(1));
    assert_eq!(
        most_decimals(Known::Absolute(1.4), 18.0, 1.0 / 3.6),
        Some(1)
    );
    // 0.9 K is 1.62 °F: tenths of a degree Fahrenheit, hundredths of a kelvin.
    assert_eq!(
        most_decimals(Known::Absolute(0.9), 70.0, 5.0 / 9.0),
        Some(1)
    );
    assert_eq!(most_decimals(Known::Absolute(0.9), 21.0, 1.0), Some(2));
}

/// A code-to-code bound keeps one significant digit (ADR-389 decision 5, ADR-396): the
/// digits note's §3, after ISO B.5.
#[test]
fn a_bound_keeps_one_significant_digit() {
    assert_eq!(most_decimals(Known::Bound, 1e-9, 1.0), Some(9));
    assert_eq!(most_decimals(Known::Bound, 0.019, 1.0), Some(2));
    assert_eq!(most_decimals(Known::Bound, 0.12, 1.0), Some(1));
    assert_eq!(most_decimals(Known::Bound, 3.765, 1.0), Some(0));
    assert_eq!(most_decimals(Known::Bound, 105.0, 1.0), Some(-2));
    // In its own unit and either sign.
    assert_eq!(most_decimals(Known::Bound, -0.25, 0.001), Some(1));
    // On a page: `within 0.02 m` and `1e-9` pass; `within 0.019 m`, `2.5e-9` and `within 0.30
    // m` don't, and the message gives the bound rounded outward.
    let page = |figure: &str| format!("The two codes' apogees agree within {figure}.\n");
    for passes in ["0.02 m", "1e-9", "2%", "0.3 m", "300 m"] {
        assert_eq!(problems(&page(passes)), Vec::<String>::new(), "{passes}");
    }
    for (fails, allowed) in [
        ("0.019 m", "`0.02 m`"),
        ("2.5e-9", "`3e-9`"),
        ("0.30 m", "`0.3 m`"),
        ("0.21%", "`0.3%`"),
        ("0.95 m", "`1 m`"),
        ("0.091 m", "`0.1 m`"),
        ("105.0 mm", "`200 mm`"),
    ] {
        let found = problems(&page(fails));
        assert_eq!(found.len(), 1, "{fails}: {found:?}");
        assert!(
            found[0].contains(&format!("which allows {allowed}")),
            "{found:?}"
        );
    }
}

/// A bound is told from a difference by the words before it (ADR-396): `within`, `at most`,
/// `up to`, `agrees to`, `no more than`; a figure with a sign, or with no bound's word right
/// before it (`by 0.2%`), is a difference.
#[test]
fn a_bound_is_told_from_a_difference_by_its_words() {
    // The words alone, as the trace reads them too.
    for before in [
        "agree within",
        "by at most",
        "by up to",
        "agrees to",
        "by less than",
        "by no more than",
        "not greater than",
        "a tolerance of",
        "differ by ≤",
        "differ by <",
        "differ by ≤ `",
    ] {
        assert!(bounded(before), "{before}");
    }
    for before in [
        "by",
        "by more than",
        "greater than",
        "by no less than",
        "not fewer than",
        "reads",
        "to",
        "of",
        "",
    ] {
        assert!(!bounded(before), "{before}");
    }
    for (text, figure) in [
        (
            "The two runs' apogees are within 0.25 m of each other.",
            "0.25 m",
        ),
        (
            "Every metric moves by at most 0.25% between the runs.",
            "0.25%",
        ),
        (
            "Leaving it out moves the apogee by up to 3.75% of OpenRocket's.",
            "3.75%",
        ),
        ("The volume agrees to 0.25% with OpenRocket's.", "0.25%"),
        ("The two codes agree within 0.25 to 0.35 m.", "0.35 m"),
        ("The two codes' drifts agree to ≤ 0.25 m.", "0.25 m"),
    ] {
        assert_eq!(place_of(text, figure), Placed::Kind(&AGREEMENT), "{text}");
    }
    for (text, figure) in [
        (
            "HPR Sim's apogee differs from RocketPy's by −0.22% to +7.63%.",
            "−0.22%",
        ),
        (
            "HPR Sim's apogee differs from RocketPy's by −0.22% to +7.63%.",
            "+7.63%",
        ),
        (
            "HPR Sim differs from those codes by 19.51 mm of altitude.",
            "19.51 mm",
        ),
        (
            "The margin is 0.043 to 0.062 calibers further aft than OpenRocket's.",
            "0.062 calibers",
        ),
        // A signed power of ten is a difference.
        (
            "HPR Sim's apogee differs from RocketPy's by +3.5e-6.",
            "+3.5e-6",
        ),
    ] {
        assert_eq!(
            place_of(text, figure),
            Placed::Kind(&CODE_DIFFERENCE),
            "{text}"
        );
    }
}

/// A figure with no unit, or in percentage points (no unit the check reads), right after a
/// bound's words in a sentence that compares two codes or runs, is a code-to-code bound and
/// keeps one digit (ADR-396; #1739). The two sentences are the aerodynamics page's before
/// M0.9g15 rounded them by hand: read as a margin in calibers and as a whole rocket's drag
/// coefficient, they had passed.
#[test]
fn a_bound_with_no_unit_between_two_codes_keeps_one_digit() {
    for (text, figure, allowed) in [
        (
            "HPR Sim's stability margin is within 0.002 calibers of OpenRocket's. What the pods \
             change agrees to 0.32 percentage points of apogee (table below).",
            "0.32",
            "`0.4`",
        ),
        (
            "The change it makes to the rocket's drag is within 0.006 of OpenRocket's. The \
             exceptions are lugs and buttons, up to 0.072, HPR Sim's own lug and button drag \
             being higher.",
            "0.072",
            "`0.08`",
        ),
    ] {
        assert_eq!(place_of(text, figure), Placed::Kind(&AGREEMENT), "{text}");
        let found = problems(text);
        assert_eq!(found.len(), 1, "{text}: {found:?}");
        assert!(
            found[0].contains(&format!("which allows {allowed}")),
            "{found:?}"
        );
    }
    // One digit passes.
    assert!(problems("What the pods change agrees to 0.4 percentage points of apogee.").is_empty());
    // A bound in a sentence that compares no codes, or compares a code with a log, a
    // measurement or a published figure (a log's word at the sentence's end too), keeps the kind
    // its words give, and a figure in percentage points with no bound's word is a difference,
    // not a bound.
    for (text, figure) in [
        (
            "The fins' drag coefficient is up to 0.072 at Mach 2.",
            "0.072",
        ),
        (
            "HPR Sim's fitted drag coefficient is within 0.072 of the altimeter's.",
            "0.072",
        ),
        (
            "HPR Sim's fitted drag coefficient is within 0.072 of the flight's log.",
            "0.072",
        ),
        (
            "HPR Sim's drag coefficient is within 0.072 of the tunnel's.",
            "0.072",
        ),
        (
            "Switching the drag to OpenRocket's raises the apogee by 11.8 percentage points.",
            "11.8",
        ),
    ] {
        assert_ne!(place_of(text, figure), Placed::Kind(&AGREEMENT), "{text}");
    }
    // A figure the rules leave alone stays left, a bound's words and a code's name beside it
    // or not: the aerodynamics page's Mach number a check is made at, and a tolerance someone
    // set.
    for (text, figure) in [
        (
            "Against Calisto's, the one real RASAero II export, HPR Sim is within 10% at every \
             Mach number up to 0.8.",
            "0.8",
        ),
        (
            "Against Calisto's, HPR Sim is within 10% at every Mach number up to 0.85.",
            "0.85",
        ),
        (
            "The comparison with OpenRocket uses a tolerance of 0.015 on the drag coefficient.",
            "0.015",
        ),
    ] {
        assert_eq!(place_of(text, figure), Placed::Left(Left::Chosen), "{text}");
    }
}

/// A figure glued to a letter before it is part of a name, in exponent form too: a report's
/// number such as `RM A52E22` isn't a bound of 52 × 10²².
#[test]
fn an_exponent_glued_to_a_word_is_a_name() {
    let page = "The tables of RM A52E22 give lift and drag.";
    assert_eq!(place_of(page, "52E22"), Placed::Left(Left::Name));
    assert!(problems(page).is_empty());
    assert_eq!(
        place_of("They agree within 5E-3.", "5E-3"),
        Placed::Kind(&AGREEMENT)
    );
}

/// A bound is rounded away from zero, to its first significant digit when [`outward`] rounds
/// it: never toward the agreement it bounds.
#[test]
fn a_bound_rounds_outward() {
    assert_eq!(rounded_outward(0.25, 1), "0.3");
    assert_eq!(rounded_outward(0.21, 1), "0.3");
    assert_eq!(rounded_outward(0.3, 1), "0.3");
    assert_eq!(rounded_outward(0.95, 1), "1");
    assert_eq!(rounded_outward(105.0, -2), "200");
    assert_eq!(rounded_outward(-0.019, 2), "−0.02");
    // `0.09 + 0.01` falls just short of `0.1` in binary; the bound is still written `0.1`.
    assert_eq!(rounded_outward(0.091, 2), "0.1");
    assert_eq!(rounded_outward(0.0095, 3), "0.01");
    assert_eq!(outward(0.019), 0.02);
    assert_eq!(outward(0.12), 0.2);
    assert_eq!(outward(0.3), 0.3);
    assert_eq!(outward(0.95), 1.0);
    assert_eq!(outward(3.765), 4.0);
    assert_eq!(outward(1_234.0), 2_000.0);
    assert!(outward(0.0).is_nan() && outward(-1.0).is_nan() && outward(f64::NAN).is_nan());
}

#[test]
fn a_kind_with_nothing_to_hold_it_to_allows_any_digits() {
    assert_eq!(most_decimals(Known::Unsourced(UNSOURCED), 1.0, 1.0), None);
    // A bound of zero has no first digit to keep.
    assert_eq!(most_decimals(Known::Bound, 0.0, 1.0), None);
    // A share of nothing is no uncertainty.
    assert_eq!(most_decimals(Known::Relative(0.01), 0.0, 1.0), None);
    assert_eq!(most_decimals(Known::Absolute(0.0), 1.0, 1.0), None);
    assert_eq!(most_decimals(Known::Absolute(f64::NAN), 1.0, 1.0), None);
}

#[test]
fn the_power_of_ten_is_read_from_the_numbers_digits() {
    assert_eq!(exponent(10.0), Some(1));
    // One step below ten, where a logarithm may round up to 1.
    assert_eq!(exponent(9.999_999_999_999_998), Some(0));
    assert_eq!(exponent(1.0), Some(0));
    assert_eq!(exponent(0.999_999_999_999_999_9), Some(-1));
    assert_eq!(exponent(0.001), Some(-3));
    assert_eq!(exponent(0.36), Some(-1));
    assert_eq!(exponent(457.2), Some(2));
    assert_eq!(exponent(1e300), Some(300));
    assert_eq!(exponent(5e-324), Some(-324));
}

#[test]
fn a_rounded_figure_is_written_as_a_page_writes_it() {
    assert_eq!(rounded(782.4, -1), "780");
    assert_eq!(rounded(2567.0, -1), "2,570");
    assert_eq!(rounded(8.83, 1), "8.8");
    assert_eq!(rounded(12345.6, 0), "12,346");
    assert_eq!(rounded(999.5, 0), "1,000");
    assert_eq!(rounded(-70.56, 1), "−70.6");
    assert_eq!(rounded(-0.04, 1), "0.0");
    assert_eq!(rounded(0.5573, 3), "0.557");
    assert_eq!(rounded(1_234_567.0, -3), "1,235,000");
}

#[test]
fn the_lexer_reads_a_figures_value_and_decimals() {
    let one = |text: &str| {
        let found = figures(text);
        assert_eq!(found.len(), 1, "{text}: {found:?}");
        found[0].clone()
    };
    let read = |text: &str| {
        let figure = one(text);
        (figure.value, figure.decimals, figure.form)
    };
    assert_eq!(read("0.557"), (0.557, 3, Form::Number));
    assert_eq!(read("3,048 m"), (3048.0, 0, Form::Number));
    // A whole number's trailing zeros are negative decimals.
    assert_eq!(read("3,400 m"), (3400.0, -2, Form::Number));
    assert_eq!(read("780"), (780.0, -1, Form::Number));
    assert_eq!(read("10,000 ft"), (10000.0, -4, Form::Number));
    assert_eq!(read("1,234,567"), (1_234_567.0, 0, Form::Number));
    assert_eq!(read("0"), (0.0, 0, Form::Number));
    assert_eq!(read("8.0%"), (8.0, 1, Form::Number));
    // A sign, as a hyphen, a minus or a plus.
    assert_eq!(read("−70.5 m"), (-70.5, 1, Form::Number));
    assert_eq!(read("-70.5 m"), (-70.5, 1, Form::Number));
    assert_eq!(read("+8.0%"), (8.0, 1, Form::Number));
    assert_eq!(one("at −70.5 m").at, 3);
    // An exponent moves the decimals.
    assert_eq!(read("1e-9"), (1e-9, 9, Form::Exponent));
    assert_eq!(read("2.5e3"), (2500.0, -2, Form::Exponent));
    assert_eq!(read("1.2e−6"), (1.2e-6, 7, Form::Exponent));
    // A ratio of two whole numbers is its first figure, marked.
    assert_eq!(figures("1/4")[0].form, Form::Ratio);
}

#[test]
fn the_lexer_tells_a_name_from_a_number() {
    let forms = |text: &str| figures(text).iter().map(|f| f.form).collect::<Vec<_>>();
    for name in [
        "ADR-389",
        "M0.9g4",
        "x86-64",
        "2026-10-04",
        "1.13.0",
        "17th",
        "131G84",
        "#966",
        "15:30",
        "64-bit",
        "C_D0",
        "v2",
    ] {
        assert!(
            forms(name).iter().all(|form| *form == Form::Name),
            "{name}: {:?}",
            forms(name)
        );
    }
    for number in ["3 fins", "at 12.5 s", "(4,593 ft)", "is 0.73.", "5%, then"] {
        assert_eq!(forms(number), [Form::Number], "{number}");
    }
    // A comma that doesn't group three digits ends a figure.
    assert_eq!(figures("3, 5 and 10 m/s").len(), 3);
    assert_eq!(figures("1,23").len(), 2);
    assert_eq!(figures("12,3456").len(), 2);
}

#[test]
fn code_and_math_are_counted_and_not_placed() {
    let text = "Run `hpr sim --step 0.0025` and read $C_D = 0.5573$.\n\n```text\napogee 782.44 m \
                at 12.4183 s\n```\n\nThe drag coefficient is 0.557.\n";
    let read = read(text, Renderer::Site);
    assert_eq!(read.code, 3);
    assert_eq!(read.math, 1);
    let tally = tally_with(text, "");
    assert!(tally.problems.is_empty(), "{:?}", tally.problems);
    assert_eq!(tally.figures, 5);
    assert_eq!(tally.left[&Left::Code], 3);
    assert_eq!(tally.left[&Left::Math], 1);
    assert_eq!(tally.held[DRAG_COEFFICIENT.name], 1);
    // The mark a code span leaves is a word, so no figure joins across it.
    assert_eq!(
        placed("The flag `--step` 0.5573 sets the drag coefficient."),
        [("0.5573".to_owned(), Placed::Kind(&DRAG_COEFFICIENT))]
    );
}

#[test]
fn each_kind_has_a_sentence_that_places_a_figure_in_it() {
    for (sentence, written, kind) in EXAMPLES {
        assert_eq!(
            place_of(sentence, written),
            Placed::Kind(kind),
            "{sentence}"
        );
        assert!(
            problems(sentence).is_empty(),
            "{sentence}: {:?}",
            problems(sentence)
        );
    }
    let reached: BTreeSet<&str> = EXAMPLES.iter().map(|(_, _, kind)| kind.name).collect();
    let all: BTreeSet<&str> = KINDS.iter().map(|kind| kind.name).collect();
    assert_eq!(reached, all);
    assert_eq!(all.len(), KINDS.len(), "two kinds share a name");
}

#[test]
fn a_figure_past_its_kinds_digits_fails_with_a_unit_or_without() {
    for (page, figure, allowed) in [
        // With a unit.
        ("HPR Sim predicts an apogee of 782 m.", "782 m", "`780 m`"),
        (
            "The altimeter logged an apogee of 2,591.4 m.",
            "2,591.4 m",
            "`2,591 m`",
        ),
        (
            "The accelerometer logged a top speed of 251.37 m/s.",
            "251.37 m/s",
            "`251.4 m/s`",
        ),
        (
            "On the scale the rocket weighed 5.0123 kg.",
            "5.0123 kg",
            "`5.012 kg`",
        ),
        (
            "The design file gives the rocket a mass of 5.012 kg.",
            "5.012 kg",
            "`5.01 kg`",
        ),
        (
            "The stability margin is 1.704 calibers.",
            "1.704 calibers",
            "`1.70 calibers`",
        ),
        // A balance is known to 0.7 mm: hundredths of a millimeter at most.
        (
            "The rocket balanced with its center of gravity 0.811234 m from the nose.",
            "0.811234 m",
            "`0.81123 m`",
        ),
        (
            "The motor's total impulse is 2,772.4 N·s.",
            "2,772.4 N·s",
            "`2,772 N·s`",
        ),
        ("It has a burn time of 2.5341 s.", "2.5341 s", "`2.534 s`"),
        (
            "The air temperature that morning was 21.437 °C.",
            "21.437 °C",
            "`21.44 °C`",
        ),
        ("The wind blows at 5.23 m/s.", "5.23 m/s", "`5.2 m/s`"),
        (
            "Under the main it descends at 5.437 m/s.",
            "5.437 m/s",
            "`5.44 m/s`",
        ),
        // A percentage.
        (
            "The mean apogee error against the logs is 8.83%.",
            "8.83%",
            "`8.8%`",
        ),
        (
            "This flight's simulated apogee is 10.394% above its log's.",
            "10.394%",
            "`10.39%`",
        ),
        // With no unit at all.
        ("The drag coefficient is 0.5573.", "0.5573", "`0.557`"),
        (
            "The stability margin off the rail is 1.704.",
            "1.704",
            "`1.70`",
        ),
    ] {
        let found = problems(page);
        assert_eq!(found.len(), 1, "{page}: {found:?}");
        assert!(
            found[0].starts_with(&format!(
                "page.md:1: `{figure}` has more digits than its kind"
            )),
            "{}",
            found[0]
        );
        assert!(
            found[0].contains(&format!("which allows {allowed}")),
            "{}",
            found[0]
        );
        assert!(
            found[0].contains("(docs/writing.md, *Digits*)"),
            "{}",
            found[0]
        );
    }
}

#[test]
fn a_figure_at_its_kinds_digits_passes() {
    for page in [
        "HPR Sim predicts an apogee of 780 m.",
        "HPR Sim predicts an apogee of 3,410 m.",
        "The altimeter logged an apogee of 2,591 m.",
        "The accelerometer logged a top speed of 251.4 m/s.",
        "On the scale the rocket weighed 5.012 kg.",
        "The design file gives the rocket a mass of 5.01 kg.",
        "The stability margin is 1.70 calibers.",
        "The mean apogee error against the logs is 8.8%.",
        "This flight's simulated apogee is 10.39% above its log's.",
        "The drag coefficient is 0.557.",
        "The stability margin off the rail is 1.70.",
    ] {
        let tally = tally_with(page, "");
        assert!(tally.problems.is_empty(), "{page}: {:?}", tally.problems);
        assert_eq!(tally.held.values().sum::<usize>(), 1, "{page}");
    }
}

/// A pure number per radian is a normal force's slope or coefficient: a tunnel's or a paper's
/// where its words say it was measured, else a code's, in a sentence or under a column's head.
/// Before the rule a table of slopes read as a center of pressure, or not at all.
#[test]
fn a_slope_per_radian_is_measured_or_a_codes() {
    assert_eq!(
        place_of("At the rail exit its net slope is 0.59 per radian.", "0.59"),
        Placed::Kind(&SIMULATED_OTHER)
    );
    assert_eq!(
        place_of("The tunnel measured a slope of 1.908 per radian.", "1.908"),
        Placed::Kind(&MEASURED_OTHER)
    );
    let table = "| Mach | measured, per rad | HPR Sim, per rad | CP measured, diameters |\n\
                 |--:|--:|--:|--:|\n| 1.5 | 1.908 | 1.885 | 1.00 |\n";
    assert_eq!(place_of(table, "1.908"), Placed::Kind(&MEASURED_OTHER));
    assert_eq!(place_of(table, "1.885"), Placed::Kind(&SIMULATED_OTHER));
    // Neither kind has a sourced uncertainty, so the slopes' digits pass; a center of pressure
    // beside them is still held to its own.
    assert!(problems(table).is_empty(), "{:?}", problems(table));
    assert_eq!(place_of(table, "1.00"), Placed::Kind(&MARGIN));
    // A figure with a unit is not one, nor is a pure number beside a word that only starts
    // with the cue.
    assert_ne!(
        place_of("The simulated apogee is 780 m per radian.", "780 m"),
        Placed::Kind(&SIMULATED_OTHER)
    );
    assert_ne!(
        place_of("It came to 4.25 per radius.", "4.25"),
        Placed::Kind(&SIMULATED_OTHER)
    );
    // The short form ends at any mark, not only a space.
    assert_eq!(
        place_of("Its slope came to 4.25 per rad.", "4.25"),
        Placed::Kind(&SIMULATED_OTHER)
    );
    // A roll forcing per degree of cant is a slope too, measured or a code's; a statistic per
    // degree of freedom is not.
    let roll = "| Mach | measured, per degree of cant | HPR Sim's, per degree of cant |\n\
                |--:|--:|--:|\n| 1.5 | 0.1684 | 0.2489 |\n";
    assert_eq!(place_of(roll, "0.1684"), Placed::Kind(&MEASURED_OTHER));
    assert_eq!(place_of(roll, "0.2489"), Placed::Kind(&SIMULATED_OTHER));
    assert_eq!(
        place_of(
            "Its chi-squared came to 1.25 per degree of freedom.",
            "1.25"
        ),
        Placed::Unknown
    );
}

/// `aft of the tip` measures a station from the tip, not a difference: a center of pressure
/// there is held to its kind's digits. `aft of` anything else is still a difference.
#[test]
fn a_station_aft_of_the_tip_is_not_a_difference() {
    let text = "That share's center of pressure is 1.382 calibers aft of the tip.";
    assert_eq!(place_of(text, "1.382 calibers"), Placed::Kind(&MARGIN));
    assert!(!problems(text).is_empty());
    assert!(
        problems("That share's center of pressure is 1.38 calibers aft of the tip.").is_empty()
    );
    for differs in [
        "Its center of pressure is 0.074 calibers aft of OpenRocket's.",
        "Its center of pressure is 0.074 calibers aft of the nose's own reading.",
        "Its center of pressure is 0.074 calibers aft of the tipped one's.",
    ] {
        assert_ne!(
            place_of(differs, "0.074 calibers"),
            Placed::Kind(&MARGIN),
            "{differs}"
        );
    }
    assert!(station(" of the nose tip"));
    assert!(!station(" of the nosecone's"));
    assert!(!differs("", "aft of the tip"));
    assert!(differs("", "over the tip"));
}

#[test]
fn a_figure_whose_kind_the_check_cant_tell_fails() {
    for (page, figure) in [
        ("It came to 4.25 there.", "4.25"),
        ("It came to 4.25 kg there.", "4.25 kg"),
        ("Then 12.5 m/s.", "12.5 m/s"),
        ("About 3.5% of them.", "3.5%"),
        ("It reads 1,250 Pa.", "1,250 Pa"),
    ] {
        assert_eq!(place_of(page, figure), Placed::Unknown, "{page}");
        let found = problems(page);
        assert_eq!(found.len(), 1, "{page}: {found:?}");
        assert!(
            found[0].starts_with(&format!(
                "page.md:1: `{figure}`: the digits check can't tell what kind of figure this is"
            )),
            "{}",
            found[0]
        );
        assert!(found[0].contains(LISTED), "{}", found[0]);
    }
}

#[test]
fn a_height_is_simulated_unless_its_sentence_says_it_was_logged() {
    let logged = "The altimeter logged 2,591 m at apogee.";
    assert_eq!(place_of(logged, "2,591 m"), Placed::Kind(&APOGEE_LOGGED));
    assert!(problems(logged).is_empty());
    for simulated in [
        "HPR Sim predicts an apogee of 2,591 m.",
        // No word for either: the stricter kind.
        "The apogee is 2,591 m.",
    ] {
        assert_eq!(
            place_of(simulated, "2,591 m"),
            Placed::Kind(&APOGEE_SIMULATED)
        );
        assert_eq!(problems(simulated).len(), 1, "{simulated}");
    }
    // The nearer word decides when a sentence has both.
    let both = "The log's apogee of 2,591 m stands against a simulated 2,790 m.";
    assert_eq!(place_of(both, "2,591 m"), Placed::Kind(&APOGEE_LOGGED));
    assert_eq!(place_of(both, "2,790 m"), Placed::Kind(&APOGEE_SIMULATED));
}

#[test]
fn an_error_against_logs_is_a_means_or_one_flights() {
    let mean = "Over the seven public flights the mean apogee error is 8.83%.";
    assert_eq!(place_of(mean, "8.83%"), Placed::Kind(&ERROR_MEAN));
    assert_eq!(problems(mean).len(), 1);
    let one = "On this public flight the apogee error is 8.83%.";
    assert_eq!(place_of(one, "8.83%"), Placed::Kind(&ERROR_FLIGHT));
    assert!(problems(one).is_empty());
    // A word for an average in another clause of the sentence doesn't make a range a mean.
    let range = "The mean apogee error is 8.8% over the logged flights; each one's apogee error \
                 runs from 9.22% below to 10.39% above its log.";
    assert_eq!(place_of(range, "8.8%"), Placed::Kind(&ERROR_MEAN));
    assert_eq!(place_of(range, "9.22%"), Placed::Kind(&ERROR_FLIGHT));
    assert_eq!(place_of(range, "10.39%"), Placed::Kind(&ERROR_FLIGHT));
}

#[test]
fn a_difference_is_placed_by_what_it_is_taken_against() {
    // Another code.
    // Another code: a difference between the two results, or a bound on how far they agree.
    let codes = "HPR Sim's apogee is 1.25% above OpenRocket's.";
    assert_eq!(place_of(codes, "1.25%"), Placed::Kind(&CODE_DIFFERENCE));
    let bound = "HPR Sim's apogee is within 1.25% of OpenRocket's.";
    assert_eq!(place_of(bound, "1.25%"), Placed::Kind(&AGREEMENT));
    // A log, though two codes are named: each code's error against it.
    let logs = "HPR Sim reads 8.0% above the logs on average and OpenRocket 6.7%.";
    assert_eq!(place_of(logs, "8.0%"), Placed::Kind(&ERROR_MEAN));
    assert_eq!(place_of(logs, "6.7%"), Placed::Kind(&ERROR_MEAN));
    // A published figure.
    let reference = "The model's drag is within 3.25% of the tunnel's.";
    assert_eq!(place_of(reference, "3.25%"), Placed::Kind(&DIFFERENCE));
    // A length above a place is a height, not a difference; `within` makes it one.
    let place = "The site is 1,400 m above sea level.";
    assert_eq!(place_of(place, "1,400 m"), Placed::Left(Left::Chosen));
    let within = "The two codes' apogees agree within 0.25 m.";
    assert_eq!(place_of(within, "0.25 m"), Placed::Kind(&AGREEMENT));
}

#[test]
fn a_range_or_a_list_shares_its_last_figures_unit() {
    let list = "The wind blows at 3.21, 5.43 and 10.65 m/s.";
    for written in ["3.21", "5.43", "10.65 m/s"] {
        assert_eq!(place_of(list, written), Placed::Kind(&WIND), "{written}");
    }
    assert_eq!(problems(list).len(), 3);
    let range = "The mean apogee error runs from 3.25 to 9.45% against the logs.";
    assert_eq!(place_of(range, "3.25"), Placed::Kind(&ERROR_MEAN));
    assert_eq!(problems(range).len(), 2);
    // A comma alone doesn't join: the drag coefficient is no percentage.
    let apart = "HPR Sim's drag coefficient is 0.714, 1.9% under the file's.";
    assert_eq!(place_of(apart, "0.714"), Placed::Kind(&DRAG_COEFFICIENT));
    assert_eq!(place_of(apart, "1.9%"), Placed::Kind(&DIFFERENCE));
}

#[test]
fn a_brackets_conversion_goes_where_its_figure_went() {
    let page = "HPR Sim predicts an apogee of 780 m (2,560 ft).";
    assert_eq!(place_of(page, "2,560 ft"), Placed::Kind(&APOGEE_SIMULATED));
    assert!(problems(page).is_empty());
    // And is held to the kind in its own unit.
    let found = problems("HPR Sim predicts an apogee of 780 m (2,559 ft).");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("`2,559 ft` has more digits"),
        "{}",
        found[0]
    );
    assert!(found[0].contains("which allows `2,560 ft`"), "{}", found[0]);
    // The bracket goes with its figure though another word stands nearer to it: read alone,
    // `8,501 ft` is nearer to "simulated" and would fail as a simulated height.
    let both = "The log's apogee of 2,591 m (8,501 ft), simulated 2,790 m (9,200 ft).";
    assert_eq!(place_of(both, "8,501 ft"), Placed::Kind(&APOGEE_LOGGED));
    assert_eq!(place_of(both, "9,200 ft"), Placed::Kind(&APOGEE_SIMULATED));
    assert!(problems(both).is_empty(), "{:?}", problems(both));
    // A setting's conversion is a setting.
    let rail = "It leaves a 3 m (9.8 ft) rail.";
    assert_eq!(place_of(rail, "9.8 ft"), Placed::Left(Left::Chosen));
}

#[test]
fn a_conversion_may_keep_the_place_of_the_figure_it_converts() {
    // 3,890 m is a simulated height known to its hundreds, written to its tens; in feet, alone,
    // it would be held to hundreds, which the units check refuses for tens of meters (M0.9g8).
    // Tens of meters are 32.8 ft, so the feet may keep their tens, and no more.
    let page = |feet: &str| format!("HPR Sim predicts an apogee of 3,890 m ({feet}).");
    assert!(
        problems(&page("12,760 ft")).is_empty(),
        "{:?}",
        problems(&page("12,760 ft"))
    );
    let found = problems(&page("12,762 ft"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("`12,762 ft` has more digits"),
        "{}",
        found[0]
    );
    // A figure alone keeps its kind's place in its own unit.
    let alone = problems("HPR Sim predicts an apogee of 12,760 ft.");
    assert_eq!(alone.len(), 1, "{alone:?}");
    // A bound's conversion keeps one digit, as the bound does.
    let bound = problems("The two codes' apogees agree within 0.02 m (0.066 ft).");
    assert_eq!(bound.len(), 1, "{bound:?}");
    assert!(problems("The two codes' apogees agree within 0.02 m (0.07 ft).").is_empty());
    // 0.4 m is 1.312 ft. Its one digit outward, 2 ft, is 0.688 ft off, past the 0.5 ft and
    // 0.164 ft the units check allows, so the feet keep the place of a tenth of a meter (ADR-402):
    // `1.4 ft`, never the inward `1.3 ft`. Fewer digits pass this check; the units check holds
    // the 2 ft.
    let tenths = problems("The two codes' apogees agree within 0.4 m (1.3 ft).");
    assert_eq!(tenths.len(), 1, "{tenths:?}");
    assert!(tenths[0].contains("write `1.4 ft`"), "{}", tenths[0]);
    assert!(problems("The two codes' apogees agree within 0.4 m (1.4 ft).").is_empty());
    assert!(problems("The two codes' apogees agree within 0.4 m (2 ft).").is_empty());
    // Unless the units check would refuse its one digit: 3 mm is 0.118 in, and 0.2 in is more
    // than half a tenth and half a millimeter off it, so the inches keep hundredths (ADR-402).
    let mm = |inches: &str| problems(&format!("The two codes agree within 3 mm ({inches})."));
    assert!(mm("0.12 in").is_empty(), "{:?}", mm("0.12 in"));
    let past = mm("0.118 in");
    assert_eq!(past.len(), 1, "{past:?}");
    assert!(
        past[0].contains("`0.118 in` has more digits"),
        "{}",
        past[0]
    );
    // And a bound's conversion is never smaller than the bound, at any place.
    for inward in ["0.1 in", "0.11 in"] {
        let found = mm(inward);
        assert_eq!(found.len(), 1, "{inward}: {found:?}");
        assert!(
            found[0].contains("converts a bound inward") && found[0].contains("`0.12 in`"),
            "{}",
            found[0]
        );
    }
    let feet = problems("The two codes' apogees agree within 0.4 m (1 ft).");
    assert_eq!(feet.len(), 1, "{feet:?}");
    assert!(feet[0].contains("write `1.4 ft`"), "{}", feet[0]);
    // Whole figures take the units check's own reading: 50 m is 164.0 ft, where `200 ft` and
    // `170 ft` are refused, so `165 ft`; 300 m is 984.3 ft, so `985 ft`.
    let whole = |text: &str| problems(&format!("The two codes' apogees agree within {text}."));
    assert!(
        whole("50 m (165 ft)").is_empty(),
        "{:?}",
        whole("50 m (165 ft)")
    );
    assert!(
        whole("300 m (985 ft)").is_empty(),
        "{:?}",
        whole("300 m (985 ft)")
    );
    for (inward, want) in [
        ("50 m (164 ft)", "`165 ft`"),
        ("300 m (984 ft)", "`985 ft`"),
    ] {
        let found = whole(inward);
        assert_eq!(found.len(), 1, "{inward}: {found:?}");
        assert!(found[0].contains(want), "{}", found[0]);
    }
    // The figure to write is one the check passes: 0.3 m is 0.984 ft, so `1 ft`, not `1.0 ft`.
    let found = whole("0.3 m (0.9 ft)");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("allows `1 ft`"), "{}", found[0]);
    assert!(
        whole("0.3 m (1 ft)").is_empty(),
        "{:?}",
        whole("0.3 m (1 ft)")
    );
    // A range's conversion pairs its ends with the SI range's, which the figure before the
    // bracket alone doesn't give, so it isn't checked for rounding inward.
    let range = whole("0.3–0.5 m (1–2 ft)");
    assert!(range.is_empty(), "{range:?}");
    // A difference's conversion isn't a bound, and may round either way.
    assert!(problems("The vertical rail's flight moves by 6 mm (0.2 in).").is_empty());
}

#[test]
fn a_table_cell_is_placed_by_the_passage_before_the_table() {
    // The paragraph that opens the table says what its figures are taken against (M0.9g8).
    let table = "| case | apogee, % |\n|---|--:|\n| `alpha` | +0.052% |\n";
    assert_eq!(place_of(table, "+0.052%"), Placed::Unknown);
    let opened = format!("Every result, as HPR Sim's difference from RocketPy:\n\n{table}");
    assert_eq!(place_of(&opened, "+0.052%"), Placed::Kind(&CODE_DIFFERENCE));
    // A table right after another shares its opening passage.
    let second = format!("{opened}\n| case | top speed, % |\n|---|--:|\n| `alpha` | +0.015% |\n");
    assert_eq!(place_of(&second, "+0.015%"), Placed::Kind(&CODE_DIFFERENCE));
    // A paragraph between two tables opens the second in its place.
    let between = format!(
        "{opened}\nThe next table gives its own figures.\n\n\
         | case | top speed, % |\n|---|--:|\n| `alpha` | +0.015% |\n"
    );
    assert_eq!(place_of(&between, "+0.015%"), Placed::Unknown);
    // It counts last: a cell its own head or row places keeps that place.
    let logged = "The flights, as logged:\n\n| flight | simulated apogee (m) |\n|---|--:|\n\
                  | Valetudo | 780 |\n";
    assert_eq!(place_of(logged, "780"), Placed::Kind(&APOGEE_SIMULATED));
}

#[test]
fn the_accuracy_pages_words_place_their_figures() {
    // Words the accuracy page brought to the check (M0.9g8), each placing a figure as it means.
    for (text, written, place) in [
        // A bound set on a comparison, and a flight count's threshold.
        (
            "Its height RMS is about a third of its 110.3 m bound.",
            "110.3 m",
            Placed::Left(Left::Chosen),
        ),
        (
            "| over 60 flights | flights within 5% |\n|---|--:|\n| HPR Sim | 12 |\n",
            "5%",
            Placed::Left(Left::Chosen),
        ),
        // A trace's RMS between two codes is a difference, not a height.
        (
            "Against RocketPy, Juno III's height RMS is 14.6 m.",
            "14.6 m",
            Placed::Kind(&CODE_DIFFERENCE),
        ),
        // A swap's part is taken against the other code.
        (
            "Its mean absolute part is 0.94% of the apogee.",
            "0.94%",
            Placed::Kind(&CODE_DIFFERENCE),
        ),
        // MAPLEAF is a code compared with.
        (
            "HPR Sim's apogee differs by 0.22% from MAPLEAF's.",
            "0.22%",
            Placed::Kind(&CODE_DIFFERENCE),
        ),
        // A peak's time.
        (
            "The simulated acceleration peaks at 1.568 s.",
            "1.568 s",
            Placed::Kind(&SIMULATED_OTHER),
        ),
        // A table's number is its name.
        (
            "The values printed in Table 3.5 of the standard.",
            "3.5",
            Placed::Left(Left::Name),
        ),
    ] {
        assert_eq!(place_of(text, written), place, "{text}");
    }
}

#[test]
fn a_table_cell_is_placed_by_its_columns_head_and_its_rows_label() {
    let table = |row: &str| {
        format!(
            "| Rocket | Simulated apogee (m) | Logged apogee, m | Margin |\n|---|---|---|---|\n\
             {row}\n"
        )
    };
    let good = table("| Valetudo | 780 | 713 | 1.70 |");
    assert_eq!(place_of(&good, "780"), Placed::Kind(&APOGEE_SIMULATED));
    assert_eq!(place_of(&good, "713"), Placed::Kind(&APOGEE_LOGGED));
    assert_eq!(place_of(&good, "1.70"), Placed::Kind(&MARGIN));
    assert!(problems(&good).is_empty(), "{:?}", problems(&good));
    let bad = problems(&table("| Valetudo | 782 | 713.25 | 1.704 |"));
    assert_eq!(bad.len(), 3, "{bad:?}");
    assert!(
        bad[0].starts_with("page.md:3: `782` has more digits"),
        "{}",
        bad[0]
    );
    assert!(bad[0].contains("which allows `780 m`"), "{}", bad[0]);
    // The row's label places a cell whose column's head doesn't.
    let rows = "| Quantity | Value |\n|---|---|\n| Drag coefficient | 0.5573 |\n| Fins | 3 |\n";
    assert_eq!(place_of(rows, "0.5573"), Placed::Kind(&DRAG_COEFFICIENT));
    assert_eq!(place_of(rows, "3"), Placed::Left(Left::Count));
    assert_eq!(problems(rows).len(), 1);
}

#[test]
fn names_counts_settings_constants_and_worked_terms_are_left_alone() {
    for (page, written, left) in [
        ("See ADR-389 for the split.", "389", Left::Name),
        ("It ships in release 0.2.", "0.2", Left::Name),
        ("It was read on October 4, 2026.", "4", Left::Name),
        ("It was read on October 4, 2026.", "2026", Left::Name),
        ("Use OpenRocket 24.12 to check.", "24.12", Left::Name),
        ("It costs 49.99 USD.", "49.99 USD", Left::Name),
        ("A \\$38.49 two-pack.", "38.49", Left::Name),
        ("It asks for CC BY 4.0's credit.", "4.0", Left::Name),
        ("It uses the formula (eq. 12.16).", "12.16", Left::Name),
        ("See eqs. 12.15 and 12.16.", "12.15", Left::Name),
        ("See eqs. 12.15 and 12.16.", "12.16", Left::Name),
        ("These are templates 5.2 and 5.3.", "5.3", Left::Name),
        ("The handbook, issue 5.0, has it.", "5.0", Left::Name),
        ("GRIB2 calls it template 5.40.", "5.40", Left::Name),
        ("The rocket has 3 fins.", "3", Left::Count),
        ("Run 1/4 of the widths.", "1", Left::Count),
        ("The file is 1.25 MB.", "1.25 MB", Left::Count),
        ("It leaves a 3 m (9.8 ft) rail.", "3 m", Left::Chosen),
        ("The check is made at Mach 0.85.", "0.85", Left::Chosen),
        (
            "The apogee target is 3,048 m (10,000 ft).",
            "3,048 m",
            Left::Chosen,
        ),
        ("The plot is 640.5 px wide.", "640.5 px", Left::Chosen),
        ("The tube is 66.04 mm (2.6 in).", "66.04 mm", Left::Chosen),
        (
            "A foot is 0.3048 m by definition.",
            "0.3048 m",
            Left::Constant,
        ),
        ("So the gap is 1.70 × 66 mm.", "1.70", Left::Worked),
        ("So the gap is 1.70 × 66 mm.", "66 mm", Left::Worked),
    ] {
        assert_eq!(place_of(page, written), Placed::Left(left), "{page}");
        assert!(problems(page).is_empty(), "{page}: {:?}", problems(page));
    }
}

#[test]
fn a_numbering_column_names_its_figures_and_known_to_gives_a_kinds_uncertainty() {
    // A figure with no unit under a numbering word's head is a name, wherever the cell has it.
    let releases = "| release | estimate |\n|---|---|\n| 0.2 the flight analyzer | by December \
                    |\n| after 1.0 | later |\n";
    assert_eq!(place_of(releases, "0.2"), Placed::Left(Left::Name));
    assert_eq!(place_of(releases, "1.0"), Placed::Left(Left::Name));
    assert!(problems(releases).is_empty(), "{:?}", problems(releases));
    // Under another head the same cell's figure has no kind.
    let other = "| what | estimate |\n|---|---|\n| 0.2 the flight analyzer | by December |\n";
    assert_eq!(place_of(other, "0.2"), Placed::Unknown);
    // A product's name over a column of its results names nothing.
    let results = "| Mach | HPR Sim | OpenRocket |\n|---|---|---|\n| 0.8 | 0.452 | 0.4617 |\n";
    assert_ne!(place_of(results, "0.4617"), Placed::Left(Left::Name));
    // A unit keeps the figure a measure, under any head.
    let level = "| level | height |\n|---|---|\n| 850.5 hPa | high |\n";
    assert_ne!(place_of(level, "850.5 hPa"), Placed::Left(Left::Name));
    // `known to` right before a figure, or a `Known to` column, gives a kind's uncertainty: the
    // rule's definition, any digits.
    let rule = "A simulated apogee is known to 13.3% of its height.";
    assert_eq!(place_of(rule, "13.3%"), Placed::Left(Left::Constant));
    let table = "| Kind | Known to |\n|---|---|\n| A weighed mass | 0.33% to 0.5% of the mass |\n";
    assert_eq!(place_of(table, "0.33%"), Placed::Left(Left::Constant));
    assert_eq!(place_of(table, "0.5%"), Placed::Left(Left::Constant));
    assert!(problems(table).is_empty(), "{:?}", problems(table));
    // Either word alone doesn't: a result after `to` stays a result.
    for page in [
        "The mean apogee error over 12 flights fell to 8.83% after the fix.",
        "The mean apogee error over 12 flights is known, at 8.83%.",
    ] {
        assert_eq!(place_of(page, "8.83%"), Placed::Kind(&ERROR_MEAN), "{page}");
    }
}

#[test]
fn a_numbering_word_names_only_the_figure_right_after_it() {
    // A comma or a colon between the word and the figure keeps the figure a result.
    for page in [
        "In this template, 0.4312 is the rocket's drag coefficient from the code.",
        "One issue: 0.4312 is the rocket's drag coefficient from the code.",
    ] {
        assert_ne!(place_of(page, "0.4312"), Placed::Left(Left::Name), "{page}");
        assert_eq!(problems(page).len(), 1, "{page}");
    }
    // So does a unit after the figure.
    let unit = "In this issue the simulated apogee is 782.4 m.";
    assert_ne!(place_of(unit, "782.4 m"), Placed::Left(Left::Name));
    let after = "The simulated apogee by template 782.4 m is too exact.";
    assert_ne!(place_of(after, "782.4 m"), Placed::Left(Left::Name));
    assert_eq!(problems(after).len(), 1);
}

#[test]
fn a_mach_number_a_flight_reached_is_a_speed() {
    let reached = "The accelerometer's log puts the top speed at Mach 1.2345.";
    assert_eq!(place_of(reached, "1.2345"), Placed::Kind(&SPEED_LOGGED));
    assert_eq!(problems(reached).len(), 1);
    let simulated = "HPR Sim has it reach Mach 1.2345.";
    assert_eq!(
        place_of(simulated, "1.2345"),
        Placed::Kind(&SIMULATED_OTHER)
    );
    let condition = "The table is checked at Mach 1.2345.";
    assert_eq!(place_of(condition, "1.2345"), Placed::Left(Left::Chosen));
}

#[test]
fn a_g_beside_a_word_for_acceleration_is_gravity() {
    let rest = "The logger's acceleration is 1.02 g at rest.";
    assert_eq!(place_of(rest, "1.02 g"), Placed::Kind(&LOGGED_OTHER));
    let mass = "On the scale the rocket weighed 450.2 g.";
    assert_eq!(place_of(mass, "450.2 g"), Placed::Kind(&MASS_WEIGHED));
    // An accelerometer, gravity, m/s² or a sign beside it also make it gravity, which no
    // tolerance on a mass then holds.
    let dim = |text: &str, written: &str| {
        let read = read(text, Renderer::Site);
        read.passages
            .iter()
            .flat_map(place_all)
            .find(|(seen, _)| seen.written == written)
            .and_then(|(seen, _)| seen.unit)
            .map(|(_, dim, _)| dim)
    };
    for (text, written) in [
        ("The 10 accelerometer checks read 1.0531 g.", "1.0531 g"),
        ("Others take gravity's 1 g out on the pad.", "1 g"),
        ("It gives 2.09 g, or 20.50 m/s².", "2.09 g"),
        ("Its counts are kept at +1 g and at −1 g.", "−1 g"),
        ("The part is rated for ±50 g.", "50 g"),
    ] {
        assert_eq!(dim(text, written), Some(Dim::Acceleration), "{text}");
    }
    // A signed change in a mass stays grams.
    assert_eq!(
        dim("The finished rocket came out +12.3 g heavier.", "+12.3 g"),
        Some(Dim::Mass)
    );
    // A center of gravity is a place, and a weighed part beside it still weighs grams.
    let ballast = "A 12.5 g weight moves the center of gravity aft.";
    assert_eq!(dim(ballast, "12.5 g"), Some(Dim::Mass));
}

#[test]
fn a_worked_example_runs_over_its_paragraph_or_its_headings_section() {
    let worked = Placed::Left(Left::Worked);
    // A paragraph opens one: it runs over that paragraph, a formula and a table right after it,
    // and ends at the next paragraph.
    let page = "**A worked example.** The parts weigh 0.3996 kg.\n\n$$x = y$$\n\n\
                | quantity | value |\n|---|---|\n| pitch inertia | 2.53675e-4 kg m² |\n\n\
                So the stage weighs 2.3996 kg.\n";
    let all = placed(page);
    assert_eq!(all[0], ("0.3996 kg".to_owned(), worked), "{all:?}");
    assert_eq!(all[1], ("2.53675e-4 kg".to_owned(), worked), "{all:?}");
    assert_ne!(all[2].1, worked, "{all:?}");
    // A heading that names one opens it to the next heading or the next paragraph that opens
    // with words in bold; bold elsewhere, a list item's or a cell's, doesn't end it.
    let page = "## A worked example\n\nIt weighs 0.3996 kg.\n\nThe **total** is 1.2345 kg.\n\n\
                - **Mass.** 2.3456 kg\n\n| **a** | b |\n|---|---|\n| x | 3.4567 kg |\n\n\
                **How well.** It weighs 4.5678 kg.\n\n## A worked example\n\nIt weighs 5.6789 kg.\n\n\
                ## Results\n\nIt weighs 6.7891 kg.\n";
    for written in [
        "0.3996 kg",
        "1.2345 kg",
        "2.3456 kg",
        "3.4567 kg",
        "5.6789 kg",
    ] {
        assert_eq!(place_of(page, written), worked, "{written}");
    }
    assert_ne!(place_of(page, "4.5678 kg"), worked);
    assert_ne!(place_of(page, "6.7891 kg"), worked);
    // Inside one, a flight's or a code's result is still held, and so is a bound: by its words
    // (`agrees to 1.5e-13`), or as a power of ten with no sign of arithmetic beside it, and either
    // no unit or a unit right after `to` (`to 4.3e-7`, `to 1.2e-12 m`). A power of ten in a sum,
    // or with a unit not after `to`, is the example's.
    let page = "**A worked example.** It reaches an apogee of 1,234.5 m, its drag coefficient is \
                0.6312, and it agrees to 1.5e-13, to 4.3e-7 and to 1.2e-12 m, and within 0.12%. Its inertia is \
                2 × (2.53675e-4 + 1.6781e-4) ≈ 8.4298e-4 kg m².\n";
    assert_eq!(place_of(page, "1,234.5 m"), Placed::Kind(&APOGEE_SIMULATED));
    assert_eq!(place_of(page, "0.6312"), Placed::Kind(&DRAG_COEFFICIENT));
    for written in ["1.5e-13", "4.3e-7", "1.2e-12 m", "0.12%"] {
        assert_eq!(
            place_of(page, written),
            Placed::Kind(&AGREEMENT),
            "{written}"
        );
    }
    for written in ["2.53675e-4", "1.6781e-4", "8.4298e-4 kg"] {
        assert_eq!(place_of(page, written), worked, "{written}");
    }
    assert_eq!(problems(page).len(), 6, "{:?}", problems(page));
    // A sentence about several doesn't open one, nor does a list item or a table's cell.
    for page in [
        "Worked examples follow below. It weighs 0.3996 kg.\n",
        "| case | note |\n|---|---|\n| Worked example | it weighs 0.3996 kg |\n",
        "- A worked example: it weighs 0.3996 kg.\n- It weighs 2.3996 kg.\n",
    ] {
        assert_ne!(place_of(page, "0.3996 kg"), worked, "{page}");
    }
}

#[test]
fn a_listed_tables_cell_may_be_told_by_its_rows_label() {
    let page = "The standard atmosphere defines them all:\n\n| base (km) | gradient (K/km) |\n|--:|--:|\n\
                | 11 | 0 |\n| 47 | 0 |\n| 51 | −2.8 |\n";
    let line = |near: &str, figure: &str| {
        format!(
            "[[figure]]\npage = \"page.md\"\nfigure = \"{figure}\"\nnear = \"{near}\"\n\
             is = \"constant\"\nwhy = \"The standard's gradient for the layer.\"\n\n"
        )
    };
    let listed = [line("11", "0"), line("47", "0"), line("51", "−2.8")].concat();
    let tally = tally_with(page, &listed);
    assert!(tally.problems.is_empty(), "{:?}", tally.problems);
    assert_eq!(tally.left[&Left::Listed], 3);
    // The label is matched whole: `1` is not the row `11`'s.
    let tally = tally_with(page, &line("1", "0"));
    assert!(
        !tally.left.contains_key(&Left::Listed),
        "{:?}",
        tally.placed
    );
}

#[test]
fn a_listed_figure_goes_where_its_line_says() {
    let page = "It came to 4.25 there. Later it came to 4.25 again, and to 7.5 kg.";
    assert_eq!(problems(page).len(), 3);
    // A line places one figure: `near` tells a figure from the page's others written the same.
    let listed = "[[figure]]\npage = \"page.md\"\nfigure = \"4.25\"\nnear = \"there\"\n\
                  is = \"worked\"\nwhy = \"An example's made-up value, not a result.\"\n\n\
                  [[figure]]\npage = \"page.md\"\nfigure = \"4.25\"\nnear = \"again\"\n\
                  is = \"worked\"\nwhy = \"The same made-up value, once more.\"\n\n\
                  [[figure]]\npage = \"page.md\"\nfigure = \"7.5 kg\"\n\
                  is = \"a weighed mass\"\nwhy = \"The flier weighed it at the pad.\"\n";
    let tally = tally_with(page, listed);
    assert!(tally.problems.is_empty(), "{:?}", tally.problems);
    assert_eq!(tally.left[&Left::Listed], 2);
    assert_eq!(tally.held[MASS_WEIGHED.name], 1);
    // A listed kind still holds its figure to its digits.
    let listed = "[[figure]]\npage = \"page.md\"\nfigure = \"7.5123 kg\"\nis = \"a weighed mass\"\n\
                  why = \"The flier weighed it at the pad.\"\n";
    let found = tally_with("It came to 7.5123 kg.", listed).problems;
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("has more digits"), "{}", found[0]);
    // Another page's line, or another sentence's, places nothing here.
    let elsewhere = "[[figure]]\npage = \"other.md\"\nfigure = \"4.25\"\nis = \"worked\"\n\
                     why = \"An example's made-up value.\"\n\n\
                     [[figure]]\npage = \"page.md\"\nfigure = \"4.25\"\nnear = \"not here\"\n\
                     is = \"worked\"\nwhy = \"An example's made-up value.\"\n";
    assert_eq!(
        tally_with("It came to 4.25 there.", elsewhere)
            .problems
            .len(),
        1
    );
}

/// A workspace in a temporary directory: both READMEs, one page and the list.
fn workspace(page: &str, listed: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let files = [
        ("README.md", "# A\n\nThe rocket has 3 fins.\n"),
        (
            "crates/hpr-py/README.md",
            "# B\n\nIt ships in release 0.2.\n",
        ),
        ("docs/page.md", page),
        ("docs/format/eng.md", "It came to 4.25 there.\n"),
        (LISTED, listed),
    ];
    for (path, text) in files {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

/// What [`check`] finds in a [`workspace`].
fn checked(page: &str, listed: &str) -> Result<Tally, String> {
    let dir = workspace(page, listed);
    let pages = ["page.md".to_owned(), "format/eng.md".to_owned()];
    check(dir.path(), "docs", &pages)
}

#[test]
fn the_check_reads_both_readmes_and_the_pages_it_holds() {
    let tally = checked("# Page\n\nThe drag coefficient is 0.557.\n", "").unwrap();
    assert!(tally.problems.is_empty(), "{:?}", tally.problems);
    // Not the page under `format/`, which a later increment brings in.
    assert_eq!(tally.files, 3);
    assert_eq!(tally.figures, 3);
    assert_eq!(tally.held[DRAG_COEFFICIENT.name], 1);
    assert_eq!(tally.left[&Left::Count], 1);
    assert_eq!(tally.left[&Left::Name], 1);
    let lines = tally.lines();
    assert!(
        lines[0].starts_with("site digits: 3 figures read in 3 files"),
        "{}",
        lines[0]
    );
    assert!(
        lines[0].ends_with(
            "1 held to their kind's digits, 0 of a kind with no sourced uncertainty yet, 0 zeros \
             of a kind known to a share of its value or bounds of zero, 2 left alone, none of a \
             kind the check can't tell"
        ),
        "{}",
        lines[0]
    );
    // A line for the kind held, one for each class left alone, empty or not, and two for the
    // page under `format/`: the pages not held yet in all, and its increment's.
    assert_eq!(lines.len(), 1 + 1 + Left::ALL.len() + 2);
    assert_eq!(
        lines[lines.len() - 2],
        "  not held yet, in all: 1 page of the contents, with 1 figures outside code and math; \
         read by today's rules, 1 of them have no kind and 0 are past their kind's digits"
    );
    assert_eq!(
        lines.last().unwrap(),
        "  not held yet (M0.9g7): 1 page of the contents, with 1 figures outside code and math; \
         read by today's rules, 1 of them have no kind and 0 are past their kind's digits"
    );
    assert_eq!(
        tally.later_pages,
        [
            "docs/format/eng.md: not held until M0.9g7: 1 figures outside code and math, 1 with \
             no kind, 0 past their kind's digits"
        ]
    );
    let found = checked("# Page\n\nThe drag coefficient is 0.5573.\n", "")
        .unwrap()
        .problems;
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("docs/page.md:3: `0.5573` has more digits"),
        "{}",
        found[0]
    );
}

#[test]
fn the_counts_name_each_kind_with_no_sourced_uncertainty_and_its_issue() {
    let page = "# Page\n\nHPR Sim puts burnout at 251.3 m/s (824.5 ft/s). The two runs agree \
                within 1e-9.\n";
    let lines = checked(page, "").unwrap().lines();
    // Two of a kind with no sourced uncertainty; the agreement is a bound, held to one digit.
    assert!(
        lines[0].contains(
            "1 held to their kind's digits, 2 of a kind with no sourced uncertainty yet, 0 zeros"
        ),
        "{}",
        lines[0]
    );
    let unheld: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("  not held:"))
        .collect();
    assert_eq!(unheld.len(), 1, "{lines:?}");
    assert!(unheld.iter().any(|line| {
        line.starts_with("  not held: 2 of the kind \"a simulated speed")
            && line.ends_with("(no sourced uncertainty, #1694)")
    }));
    assert!(
        lines.contains(
            &"  held: 1 of the kind \"how far two codes, or two runs of one code, agree\""
                .to_owned()
        ),
        "{lines:?}"
    );
    // A difference between two codes' results is a kind of its own with no sourced uncertainty.
    let page = "# Page\n\nHPR Sim's apogee reads 1.234% above OpenRocket's.\n";
    let lines = checked(page, "").unwrap().lines();
    assert!(
        lines.iter().any(|line| line.starts_with(
            "  not held: 1 of the kind \"a difference between two codes' or two runs' results"
        ) && line.ends_with("(no sourced uncertainty, #1694)")),
        "{lines:?}"
    );
}

#[test]
fn a_line_of_the_list_must_place_a_figure_name_a_kind_and_give_its_reason() {
    let line = |figure: &str, is: &str, why: &str| {
        format!(
            "[[figure]]\npage = \"docs/page.md\"\nfigure = \"{figure}\"\nis = \"{is}\"\n\
             why = \"{why}\"\n"
        )
    };
    let page = "# Page\n\nIt came to 4.25 there.\n";
    let good = checked(page, &line("4.25", "worked", "An example's made-up value.")).unwrap();
    assert!(good.problems.is_empty(), "{:?}", good.problems);
    assert_eq!(good.left[&Left::Listed], 1);
    // A line whose figure the page no longer holds.
    let stale = checked(
        page,
        &format!(
            "{}{}",
            line("4.25", "worked", "An example's made-up value."),
            line("9.75", "worked", "An example's made-up value.")
        ),
    )
    .unwrap()
    .problems;
    assert_eq!(stale.len(), 1, "{stale:?}");
    assert!(
        stale[0].contains("`9.75` on docs/page.md places no figure"),
        "{}",
        stale[0]
    );
    // A line that would place two figures, so a figure added later and written the same can't
    // pass on an old line: with no `near`, and with `near` words both sentences have.
    let twice = "# Page\n\nIt came to 4.25 there. Later it came to 4.25 again.\n";
    for near in ["", "near = \"came to\"\n"] {
        let pattern = format!(
            "[[figure]]\npage = \"docs/page.md\"\nfigure = \"4.25\"\n{near}is = \"worked\"\n\
             why = \"An example's made-up value.\"\n"
        );
        let found = checked(twice, &pattern).unwrap().problems;
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("`4.25` on docs/page.md")
                && found[0].contains("places 2 figures, and a line places one"),
            "{}",
            found[0]
        );
    }
    let apart = "[[figure]]\npage = \"docs/page.md\"\nfigure = \"4.25\"\nnear = \"there\"\n\
                 is = \"worked\"\nwhy = \"An example's made-up value.\"\n\n\
                 [[figure]]\npage = \"docs/page.md\"\nfigure = \"4.25\"\nnear = \"again\"\n\
                 is = \"worked\"\nwhy = \"The same made-up value, once more.\"\n";
    let found = checked(twice, apart).unwrap().problems;
    assert!(found.is_empty(), "{found:?}");
    // No reason, and a place that is no kind's name.
    let bare = checked(page, &line("4.25", "worked", "Exempt."))
        .unwrap()
        .problems;
    assert_eq!(bare.len(), 1, "{bare:?}");
    assert!(bare[0].contains("`why` gives no reason"), "{}", bare[0]);
    let nowhere = checked(
        page,
        &line("4.25", "the rest", "An example's made-up value."),
    )
    .unwrap()
    .problems;
    assert!(
        nowhere.iter().any(|p| p.contains("is no kind's name")),
        "{nowhere:?}"
    );
    // The figure stays unplaced, so the page fails too.
    assert!(
        nowhere.iter().any(|p| p.contains("can't tell what kind")),
        "{nowhere:?}"
    );
    // A key the list doesn't have, and a missing list.
    let err = checked(
        page,
        "[[figure]]\npage = \"a\"\nfigure = \"1\"\nis = \"count\"\nwhy = \"x\"\npattern = \".*\"\n",
    )
    .unwrap_err();
    assert!(err.starts_with(LISTED), "{err}");
    let dir = workspace(page, "");
    fs::remove_file(dir.path().join(LISTED)).unwrap();
    let err = check(dir.path(), "docs", &["page.md".to_owned()]).unwrap_err();
    assert!(
        err.starts_with(&format!("could not read {LISTED}")),
        "{err}"
    );
}

/// The workspace's root.
fn root() -> PathBuf {
    crate::designs::root().unwrap()
}

#[test]
fn the_check_holds_the_first_guides_and_names_an_increment_for_every_other_page() {
    let pages = crate::site::contents(&root()).unwrap();
    let held_now: Vec<&str> = pages
        .iter()
        .map(String::as_str)
        .filter(|page| held(page))
        .collect();
    assert_eq!(
        held_now,
        [
            "start-here.md",
            "getting-started.md",
            "fly-your-ork.md",
            "pick-a-motor.md",
            "stability-for-certification.md",
            "recording-a-trajectory.md",
            "exporting-a-flight.md",
            "the-builder.md",
            "python.md",
            "custom-models.md",
            "monte-carlo.md",
            "sensitivity.md",
            "optimization.md",
            "cli.md",
            "online-data.md",
            "weather.md",
            "soundings.md",
            "nomads.md",
            "elevation.md",
            "motor-stock.md",
            "reading-a-flight-log.md",
            "your-own-logger.md",
            "comparing-a-flight.md",
            "fitting-a-flight.md",
            "your-own-rocket.md",
            "how-a-flight-is-simulated.md",
            "accuracy.md",
            "the-simulator.md",
            "simulator-tour.md",
            "simulator-compared.md",
            "trusting-a-simulation.md",
            "stability-in-flight.md",
            "when-fins-flutter.md",
            "drag-through-mach-1.md",
            "physics/frames.md",
            "physics/geodesy.md",
            "physics/gravity.md",
            "physics/magnetic.md",
            "physics/atmosphere.md",
            "physics/wind.md",
            "physics/turbulence.md",
            "physics/design.md",
            "physics/shapes.md",
            "physics/mass.md",
            "physics/motor.md",
            "physics/aero.md",
            "physics/flight.md",
            "physics/integration.md",
            "physics/recovery.md",
            "physics/staging.md",
            "physics/moving-mass.md",
            "physics/released-mass.md",
            "physics/metrics.md",
            "physics/flutter.md",
            "physics/log-readings.md",
            "physics/synthetic-flights.md",
            "physics/smoother.md",
            "physics/flight-fit.md",
            "physics/interpolation.md",
            "physics/quadrature.md",
            "format/ork.md",
            "format/flight-logs.md",
            "checking-a-claim.md",
            "evidence.md",
            "VALIDATION.md",
            "api.md",
            "releasing.md",
            "glossary.md",
            "writing.md",
            "voice-report.md",
            "plan.md",
        ]
    );
    // Since M0.9g11 it holds every page outside the model and format folders but the records
    // page, since M0.9g6 the air, Earth and rocket model pages, since M0.9g12 the flight model
    // pages, since M0.9g13 the log model pages, since M0.9g16 the aerodynamics page whole
    // (M0.9g14 held its bodies, M0.9g15 its fins and drag; ADR-393), and since M0.9g17 the `.ork`
    // and log format pages.
    let held_models = [
        "frames",
        "geodesy",
        "gravity",
        "magnetic",
        "atmosphere",
        "wind",
        "turbulence",
        "design",
        "shapes",
        "mass",
        "motor",
        "aero",
        "moving-mass",
        "released-mass",
        "flight",
        "integration",
        "recovery",
        "staging",
        "metrics",
        "flutter",
        "log-readings",
        "synthetic-flights",
        "smoother",
        "flight-fit",
        "interpolation",
        "quadrature",
    ]
    .map(|name| format!("physics/{name}.md"));
    for page in &pages {
        let later = (page.starts_with("physics/") && !held_models.contains(page))
            || (page.starts_with("format/")
                && !["format/ork.md", "format/flight-logs.md"].contains(&page.as_str()))
            || page == "decisions-and-roadmap.md";
        assert_eq!(held(page), !later, "{page}");
    }
    let roadmap = fs::read_to_string(root().join("docs/ROADMAP.md")).unwrap();
    for (page, increment) in HELD_LATER {
        // Each line names a page, or a folder, of the contents, and no two the same.
        let named = pages
            .iter()
            .filter(|name| *name == page || (page.ends_with('/') && name.starts_with(page)))
            .count();
        assert!(named > 0, "{page} is no page of the contents");
        assert_eq!(
            HELD_LATER
                .iter()
                .filter(|(other, _)| other == &page)
                .count(),
            1,
            "{page}"
        );
        // And each increment that brings it in is open work on the roadmap.
        for increment in increment.split(" to ") {
            assert!(
                roadmap.contains(&format!("- [ ] **{increment} ")),
                "{increment}, for {page}, has no entry in docs/ROADMAP.md"
            );
        }
    }
    for (page, heading, increment) in HELD_FROM {
        // Each line names a page of the contents held in part, no page twice nor on the list of
        // pages held later, and a heading the page has once.
        assert!(
            pages.iter().any(|name| name == page),
            "{page} is no page of the contents"
        );
        assert!(held(page), "{page}");
        assert_eq!(
            HELD_FROM
                .iter()
                .filter(|(other, _, _)| other == &page)
                .count(),
            1
        );
        let text = fs::read_to_string(root().join(crate::site::SOURCE).join(page)).unwrap();
        let (_, rest) = held_part(page, &text).unwrap();
        let (later, from) = rest.unwrap();
        assert!(
            later
                .lines()
                .next()
                .is_some_and(|line| is_heading(line.trim(), heading))
        );
        assert_eq!(from, increment);
        for increment in increment.split(" to ") {
            assert!(
                roadmap.contains(&format!("- [ ] **{increment} ")),
                "{increment}, for {page} from `{heading}`, has no entry in docs/ROADMAP.md"
            );
        }
    }
    assert!(held("physics/gravity.md"));
    assert!(held("physics/flight.md"));
    assert!(held("physics/log-readings.md"));
    // Since M0.9g16 the aerodynamics page whole (since M0.9g14 through *Bodies of revolution*,
    // since M0.9g15 through *Drag*), and no page in part.
    assert!(held("physics/aero.md"));
    assert!(HELD_FROM.is_empty());
    assert!(
        HELD_LATER
            .iter()
            .all(|(page, _)| !page.starts_with("physics/"))
    );
    assert!(held("accuracy.md"));
    assert!(held("cli.md"));
    assert!(held("weather.md"));
    assert!(held("glossary.md"));
    assert!(!held("decisions-and-roadmap.md"));
    assert!(held("format/ork.md"));
    assert!(held("format/flight-logs.md"));
    assert!(!held("format/eng.md"));
    assert_eq!(brought_in_by("format/eng.md"), Some("M0.9g7"));
    assert_eq!(brought_in_by("format/ork.md"), None);
    // A page no line names is held from the day it is written.
    assert!(held("physics/a-new-model.md"));
    assert!(held("physics.md"));
}

/// A list of pages held in part for the tests of [`held_part_in`], as [`HELD_FROM`] read while
/// M0.9g16 was open: [`HELD_FROM`] itself is empty since.
const HELD_FROM_ONCE: [(&str, &str, &str); 1] =
    [("physics/aero.md", "Limits and verification", "M0.9g16")];

/// A page held in part: the check holds its lines above the heading the list names, with the
/// link definitions below, and counts the rest for the increment that brings it in.
#[test]
fn a_page_held_in_part_is_held_down_to_its_heading() {
    let (page, heading, increment) = HELD_FROM_ONCE[0];
    let text = format!(
        "# A model\n\nThe simulated apogee is [780 m][run] (2,560 ft).\n\n```text\n## {heading}\n```\n\n\
         ## {heading}\n\nThe simulated apogee is 782.4 m.\n\n[^note]: A note of 1.234 m.\n\n\
         ```text\n[code]: 1.2345 m\n```\n\n[run]: https://example.org/run\n"
    );
    let (held, rest) = held_part_in(&HELD_FROM_ONCE, page, &text).unwrap();
    // The lines above, whole, so at their own line numbers, and the link definition from below;
    // not the heading inside the fence, which is code, nor the footnote's words, nor a line
    // inside a fence below that looks like a definition.
    let above = &text[..=text.rfind(&format!("\n## {heading}\n")).unwrap()];
    assert_eq!(held, format!("{above}\n[run]: https://example.org/run\n"));
    assert!(held.contains("[780 m][run] (2,560 ft)"));
    assert!(held.ends_with("[run]: https://example.org/run\n"));
    assert!(!held.contains("782.4 m"));
    assert!(!held.contains("1.234 m"));
    let (later, from) = rest.unwrap();
    assert!(later.starts_with(&format!("## {heading}\n")));
    assert_eq!(from, increment);
    // The part held passes, the link rendered as its words; the part held later would fail.
    assert!(problems(&held).is_empty(), "{:?}", problems(&held));
    assert!(!problems(later).is_empty());
    // A page no line names is held whole.
    let (whole, none) = held_part_in(&HELD_FROM_ONCE, "physics/flight.md", &text).unwrap();
    assert_eq!(whole, text);
    assert!(none.is_none());
}

/// A page held in part whose heading is gone, or written twice, fails rather than move where
/// the part held stops; a heading only alike in its words doesn't count.
#[test]
fn a_page_held_in_part_needs_its_heading_once() {
    let (page, heading, _) = HELD_FROM_ONCE[0];
    let none = format!("# A model\n\n## {heading} and more\n\nText.\n");
    assert!(
        held_part_in(&HELD_FROM_ONCE, page, &none)
            .unwrap_err()
            .contains("0 such headings")
    );
    let twice = format!("## {heading}\n\nText.\n\n### {heading} ##\n\nText.\n");
    assert!(
        held_part_in(&HELD_FROM_ONCE, page, &twice)
            .unwrap_err()
            .contains("2 such headings")
    );
    assert!(is_heading(&format!("#### {heading}"), heading));
    assert!(!is_heading(&format!("####### {heading}"), heading));
    assert!(!is_heading(&format!("#{heading}"), heading));
    assert!(is_link_definition("   [adr-280]: ../decisions/0280.md"));
    assert!(!is_link_definition("    [adr-280]: ../decisions/0280.md"));
    assert!(!is_link_definition("[^1]: A footnote."));
    assert!(!is_link_definition("[a link](x): not one"));
}

/// The files the check holds, from the workspace's root, each with how it renders and the text
/// the check holds of it: the whole file, or for a page held in part ([`HELD_FROM`]) that part.
fn held_files() -> Vec<(String, Renderer, String)> {
    let mut files: Vec<(String, Renderer, String)> = crate::site::READMES
        .iter()
        .map(|readme| {
            let text = fs::read_to_string(root().join(readme)).unwrap();
            ((*readme).to_owned(), Renderer::GitHub, text)
        })
        .collect();
    for page in crate::site::contents(&root()).unwrap() {
        if held(&page) {
            let file = format!("{}/{page}", crate::site::SOURCE);
            let text = fs::read_to_string(root().join(&file)).unwrap();
            let (part, _) = held_part(&page, &text).unwrap();
            files.push((file, Renderer::Site, part));
        }
    }
    files
}

#[test]
fn the_committed_pages_pass() {
    let pages = crate::site::contents(&root()).unwrap();
    let tally = check(&root(), crate::site::SOURCE, &pages).unwrap();
    assert!(tally.problems.is_empty(), "{}", tally.problems.join("\n"));
    assert_eq!(tally.files, 73);
    // The pages hold figures of sourced kinds, so the pass isn't an empty one.
    assert!(tally.held.values().sum::<usize>() >= 50, "{:?}", tally.held);
    assert!(tally.held.len() >= 6, "{:?}", tally.held);
    assert_eq!(
        tally.figures,
        tally.held.values().sum::<usize>()
            + tally.unheld.values().sum::<usize>()
            + tally.left.values().sum::<usize>()
    );
    assert_eq!(
        tally.placed.len(),
        tally.figures - tally.left[&Left::Code] - tally.left[&Left::Math]
    );
}

#[test]
fn one_more_digit_on_any_held_figure_of_the_committed_pages_fails() {
    let mut probed = 0;
    // A figure the list places is held by its line, not by the words probed here: the test asks
    // `Listing::places`, the check's own match (#1732).
    let listed = listings(&root()).unwrap();
    for (file, renderer, text) in held_files() {
        // Each held figure: where its digits end in the page, the digits, and the extra ones
        // that take it one decimal past what its kind allows.
        let mut probes: Vec<(usize, String, String)> = Vec::new();
        let before = read(&text, renderer);
        for passage in &before.passages {
            for (seen, placed) in place_all(passage) {
                let Placed::Kind(kind) = placed else { continue };
                if listed
                    .figure
                    .iter()
                    .any(|listing| listing.places(&file, passage, &seen))
                {
                    continue;
                }
                let Some(most) = allowed_decimals(kind, &seen) else {
                    continue;
                };
                let figure = &seen.figure;
                assert!(figure.decimals <= most, "{file}: {}", seen.written);
                let digits = passage.text[figure.at..figure.end].to_owned();
                // In exponent form the extra digits go on the mantissa: `1e-9` becomes `1.1e-9`.
                let mantissa = digits.find(['e', 'E']).unwrap_or(digits.len());
                let more = usize::try_from(most + 1 - figure.decimals).unwrap();
                let extra = if digits[..mantissa].contains('.') {
                    "1".repeat(more)
                } else if mantissa < digits.len() {
                    format!(".{}", "1".repeat(more))
                } else {
                    format!(
                        ".{}",
                        "1".repeat(usize::try_from((most + 1).max(1)).unwrap())
                    )
                };
                let wanted = format!("`{}{extra}{}", &digits[..mantissa], &digits[mantissa..]);
                // The mantissa's last digit's place in the page, then one past it: a figure's
                // digits are one run of the page's text.
                let at = passage.source(figure.at + mantissa - 1) + 1;
                probes.push((at, wanted, extra));
            }
        }
        for (nth, (at, wanted, extra)) in probes.into_iter().enumerate() {
            let mut mutated = text.clone();
            mutated.insert_str(at, &extra);
            // The page is read whole, as the check reads it, and then only the passages whose
            // text the extra digits changed are checked (every passage, if their number
            // changed). The check's problems are `check_passage`'s over every passage, each
            // from the same passage the whole check would hand it, so the problems seen here
            // are among those the whole check gives: where this test passes, the same test
            // against the whole page passes too. Checking every passage for every figure took
            // 339 s in one test on windows-11-arm (the note on the test parts in
            // `.github/workflows/ci.yml` names the run).
            let line = crate::site::line_index(&mutated);
            let after = read(&mutated, renderer);
            let changed: Vec<&Passage> = if after.passages.len() == before.passages.len() {
                after
                    .passages
                    .iter()
                    .zip(&before.passages)
                    .filter(|(new, old)| new.text != old.text)
                    .map(|(new, _)| new)
                    .collect()
            } else {
                after.passages.iter().collect()
            };
            let mut tally = Tally::default();
            for passage in changed {
                check_passage(&file, &line, passage, &[], &mut tally);
            }
            // A page's first probe goes through the whole check too: its problems must be
            // `check_passage`'s over every passage of the page, in order, and hold every
            // problem the changed passages gave.
            if nth == 0 {
                let mut whole = Tally::default();
                check_text(&file, &mutated, renderer, &[], &mut whole);
                let mut each = Tally::default();
                for passage in &after.passages {
                    check_passage(&file, &line, passage, &[], &mut each);
                }
                assert_eq!(whole.problems, each.problems, "{file}");
                for problem in &tally.problems {
                    assert!(whole.problems.contains(problem), "{file}: {problem}");
                }
            }
            assert!(
                tally
                    .problems
                    .iter()
                    .any(|problem| problem.contains(&wanted) && problem.contains("has more digits")),
                "{file}: {wanted}` passes: {:?}",
                tally.problems
            );
            probed += 1;
        }
    }
    assert!(probed >= 50, "{probed} figures probed");
}

#[test]
fn the_writing_page_gives_the_rule_and_its_table() {
    let page = fs::read_to_string(root().join("docs/writing.md")).unwrap();
    let section = page
        .split_once("\n### Digits\n")
        .map(|(_, rest)| rest.split("\n## ").next().unwrap_or(rest))
        .map(|rest| rest.split("\n### ").next().unwrap_or(rest))
        .expect("docs/writing.md has a *Digits* section");
    // The rule, in words and in symbols.
    assert!(
        section.contains("more than 1 − k decimals"),
        "the rule's statement"
    );
    // A row for each kind: its name, what it is known to, and where that is sourced.
    for kind in KINDS {
        let row = section
            .lines()
            .find(|line| line.starts_with(&format!("| {} |", sentence_case(kind.name))))
            .unwrap_or_else(|| panic!("no row for the kind \"{}\"", kind.name));
        assert!(row.contains(&format!("| {} |", kind.words)), "{row}");
        assert!(row.contains(kind.source), "{row}");
    }
    let rows = section
        .lines()
        .filter(|line| line.starts_with("| "))
        .count();
    // The head's row, a row a kind, and no other table in the section.
    assert_eq!(rows, 1 + KINDS.len());
    // What is left alone, each class as the check prints it.
    let flat = section.split_whitespace().collect::<Vec<_>>().join(" ");
    for class in Left::ALL {
        assert!(
            flat.contains(&format!("- {}", class.why())),
            "{}",
            class.why()
        );
    }
    assert!(section.contains(LISTED));
    // Every kind's source is a note that exists, or the issue that asks for one.
    for kind in KINDS {
        match kind.known {
            Known::Unsourced(issue) => assert_eq!(kind.source, format!("#{issue}")),
            _ => assert!(
                root().join("docs/research").join(kind.source).is_file(),
                "{}",
                kind.source
            ),
        }
    }
}

/// `text` with its first letter a capital, as a table's row opens.
fn sentence_case(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        format!("{}{}", first.to_uppercase(), chars.as_str())
    })
}

#[test]
fn every_rule_names_units_it_can_meet_and_cues_in_lower_case() {
    for rule in RULES {
        assert!(!rule.dims.is_empty() && !rule.cues.is_empty());
        for cue in rule.cues {
            assert_eq!(
                *cue,
                cue.to_lowercase(),
                "a cue is matched against lower-cased words"
            );
            assert!(!cue.trim().is_empty());
        }
    }
    for cue in LOGGED
        .iter()
        .chain(SIMULATED)
        .chain(AGAINST_LOGS)
        .chain(AGAINST_CODES)
    {
        assert_eq!(*cue, cue.to_lowercase());
    }
    // Each unit is listed once, with a size.
    for (index, (unit, _, factor)) in UNITS.iter().enumerate() {
        assert!(*factor > 0.0, "{unit}");
        assert!(
            UNITS[..index].iter().all(|(other, _, _)| other != unit),
            "{unit} twice"
        );
    }
    for (unit, _) in BY_UNIT {
        assert!(UNITS.iter().any(|(listed, _, _)| *listed == unit), "{unit}");
    }
}

#[test]
fn a_cue_is_measured_from_the_figure_whatever_stands_before_it() {
    // Each curly apostrophe is two bytes shorter once straightened, and `İ` one longer in lower
    // case: the distances are taken where the figure stands afterwards.
    for before in [
        "",
        "İİİİİİİİİİİİ, and ",
        "The rocket’s flier’s log’s day’s end’s, and ",
    ] {
        let page = format!(
            "{before}the log's apogee of 2,591 m stands against a simulated 2,790 m; the mean \
             apogee error against the logs is 8.83%; this flight’s apogee error is 9.22%."
        );
        assert_eq!(
            place_of(&page, "2,591 m"),
            Placed::Kind(&APOGEE_LOGGED),
            "{before}"
        );
        assert_eq!(
            place_of(&page, "2,790 m"),
            Placed::Kind(&APOGEE_SIMULATED),
            "{before}"
        );
        assert_eq!(
            place_of(&page, "8.83%"),
            Placed::Kind(&ERROR_MEAN),
            "{before}"
        );
        assert_eq!(
            place_of(&page, "9.22%"),
            Placed::Kind(&ERROR_FLIGHT),
            "{before}"
        );
    }
}

#[test]
fn hostile_text_neither_panics_nor_hangs() {
    for text in [
        "",
        "0",
        "−",
        "1e",
        "1e+",
        "1,",
        "1,2,3,4",
        "9".repeat(400).as_str(),
        "1.".repeat(400).as_str(),
        "0.1 ".repeat(2000).as_str(),
        "| 1 |\n|---|\n| 2 | 3 | 4 |\n",
        "é1é 2é ⌷3⌷ 4 % ° 5′",
        "1e999999999999 m and 1e-999999999999 m",
        // Powers that parse, at the ends of the type the power is read into.
        "1.5e-2147483647 m and 100e2147483647 m and 1e-2147483648 m",
        "0.000001e2147483647 and 1,000,000e-2147483647",
        // At the cap on the power, and one past it each way.
        "1e400 m, 1e-400 m, 1e401 m, 1e-401 m, 0e400 and 1.25e400 K",
        "İ 5.25 m above İİİİİİİİİİİİİİİİİİİİ",
        // Letters whose lower case is longer or shorter, and curly apostrophes, before a
        // figure whose clause is searched.
        "İİİ’s log’s mean apogee error is −8.83%; İ’s is −7.25% below the logs’ İ.",
        "ẞ’ẞ’ẞ’ the drag coefficient’s 0.5573 İ; and −1.25% above OpenRocket’s.",
    ] {
        let _ = tally_with(text, "");
    }
}

#[test]
fn a_zero_of_a_kind_known_to_a_share_of_its_value_is_counted_apart() {
    // A simulated apogee is known to a share of itself, which holds no digits of a zero: the
    // zero is neither held nor of a kind with no sourced uncertainty.
    let page = "# Page\n\nHPR Sim predicts an apogee of 0 m for a motor that never lights.\n";
    let tally = checked(page, "").unwrap();
    assert!(tally.problems.is_empty(), "{:?}", tally.problems);
    assert_eq!(tally.zeros[APOGEE_SIMULATED.name], 1, "{:?}", tally.zeros);
    let lines = tally.lines();
    assert!(
        lines[0].contains(
            "0 held to their kind's digits, 0 of a kind with no sourced uncertainty yet, 1 zeros"
        ),
        "{}",
        lines[0]
    );
    assert!(
        lines.iter().any(
            |line| line.starts_with("  not held: 1 of the kind \"a simulated apogee")
                && line.ends_with("(zeros, which a share of the value holds to no digits)")
        ),
        "{lines:?}"
    );
}

#[test]
fn a_mach_number_after_a_figure_does_not_make_it_chosen() {
    // The page's text before the check rounded it: the drag coefficient its sentence names,
    // taken at a Mach number, past the three decimals its kind allows.
    let text = "The drag coefficient for this design is 0.5566 at Mach 0.3.";
    assert_eq!(place_of(text, "0.5566"), Placed::Kind(&DRAG_COEFFICIENT));
    assert_eq!(place_of(text, "0.3"), Placed::Left(Left::Chosen));
    let found = problems(&format!("# Page\n\n{text}\n"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("`0.5566` has more digits"),
        "{}",
        found[0]
    );
}

#[test]
fn a_limit_elsewhere_in_the_paragraph_sets_nothing_about_a_figure() {
    // `target` in another sentence of the paragraph: the figure is still not placed.
    let text = "# Page\n\nThe 5% target is met. It came to 0.437.\n";
    let found = problems(text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("`0.437`: the digits check can't tell"),
        "{}",
        found[0]
    );
    // In the figure's own sentence the word still sets it.
    assert_eq!(
        place_of("The target is 0.437.", "0.437"),
        Placed::Left(Left::Chosen)
    );
}

#[test]
fn a_small_length_is_a_part_s_size_only_where_a_part_is_named() {
    let found = problems("# Page\n\nIt came to 412.37 mm.\n");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("`412.37 mm`: the digits check can't tell"),
        "{}",
        found[0]
    );
    assert_eq!(
        place_of("The fins are 3.175 mm thick.", "3.175 mm"),
        Placed::Left(Left::Chosen)
    );
    assert_eq!(
        place_of("Loki's 38 mm motors fit it.", "38 mm"),
        Placed::Left(Left::Chosen)
    );
}
