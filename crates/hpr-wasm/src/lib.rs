//! WebAssembly bindings for FusionSpace HPR · Sim: a flight simulated in a web page, or in Node.js,
//! with no server.
//!
//! The guide's [C and the browser][guide-bindings] page shows the package in use, and [Start
//! here][guide-start] says what works today and how far to trust it. `cargo xtask bindings
//! --package` builds the npm package, `@fusionspace/hpr`, into `target/npm/`.
//!
//! [guide-bindings]: https://hpr.fusionspace.co/c-and-the-browser.html
//! [guide-start]: https://hpr.fusionspace.co/start-here.html
//!
//! > **How far to trust it.** The bindings add no physics: [`simulate`] hands its request to
//! > [`hpr::request`], as the C interface does. WebAssembly brings its own `sin`, `exp` and the
//! > rest, so a flight's last digits can differ from the same flight's in the command line. That is
//! > far less than any figure's own uncertainty. A test holds RocketPy's Calisto to the digits a
//! > native build prints. The guide's [Accuracy][guide-accuracy] page says how good the models are.
//!
//! [guide-accuracy]: https://hpr.fusionspace.co/accuracy.html
//!
//! The request and the report are plain JavaScript objects. Their TypeScript types come from the
//! Rust types' own JSON Schema (`src/types.d.ts`, written by `cargo xtask bindings`).

use std::ops::ControlFlow;

use hpr::request::{FlightRequest, Recording, RequestError};
use js_sys::{Error, Float64Array, Function, JSON, Number, Reflect};
use wasm_bindgen::prelude::*;

/// The request's and the report's types, in the package's `hpr.d.ts`.
#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = include_str!("types.d.ts");

/// The error `simulate` throws, for a program that reads its `code`.
#[wasm_bindgen(typescript_custom_section)]
const ERROR: &str = r#"
/** What `simulate` throws for a request it doesn't fly: its `message` says why. */
export interface HprError extends Error {
  name: "HprError";
  /**
   * `"request"`: the request can't be flown as it is written. `"flight"`: the library refused one
   * of its values, or the flight failed on the way. `"stopped"`: `onRow` stopped it.
   */
  code: "request" | "flight" | "stopped";
}
"#;

/// A flown flight: its report, and its recording by column.
///
/// It holds memory of the WebAssembly module's: call `free()` when done with it, or declare it
/// with `using`.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Flight {
    report: JsValue,
    recording: Recording,
}

#[wasm_bindgen]
impl Flight {
    /// What the flight did, and where its figures deserve less trust.
    #[wasm_bindgen(getter, unchecked_return_type = "FlightReport")]
    pub fn report(&self) -> JsValue {
        self.report.clone()
    }

    /// How many rows the recording has.
    #[wasm_bindgen(getter)]
    pub fn rows(&self) -> usize {
        self.recording.rows()
    }

    /// One column of the recording, by its name (`columnNames()` lists them), as a copy.
    /// `undefined` for a name no column has.
    #[must_use]
    pub fn column(&self, name: &str) -> Option<Float64Array> {
        self.recording.column(name).map(Float64Array::from)
    }
}

/// Flies `request`, from the rail to the ground, and returns the flight.
///
/// `onRow`, when given, is called with each row of the recording as the flight goes, its values in
/// the order of `columnNames()`. Return `true` from it to stop the flight.
///
/// Throws an `HprError`, whose `code` is `"request"` for a request that can't be flown as it is
/// written, `"flight"` for a value the library refuses or a flight that fails, or `"stopped"` for
/// one `onRow` stopped. What `onRow` throws stops the flight and is thrown unchanged.
#[wasm_bindgen(unchecked_return_type = "Flight")]
pub fn simulate(
    #[wasm_bindgen(unchecked_param_type = "FlightRequest")] request: &JsValue,
    #[wasm_bindgen(
        js_name = "onRow",
        unchecked_optional_param_type = "((row: Float64Array) => boolean | void) | null"
    )]
    on_row: Option<Function>,
) -> Result<Flight, JsValue> {
    if !request.is_object() {
        return Err(thrown("request", "the request is not an object"));
    }
    // JSON has no NaN and no infinity, and JavaScript writes each as null, which a request reads as
    // a key left out: the flight would fly its default, unseen.
    let mut not_finite = None;
    let text = JSON::stringify_with_replacer_func(
        request,
        &mut |key, value| match number(&value) {
            Some(number) if !number.is_finite() => {
                let why = format!("`{}` is {number}, not a finite number", String::from(key));
                not_finite = Some(why.clone());
                Err(JsError::new(&why))
            }
            _ => Ok(Some(value)),
        },
        None,
    );
    if let Some(why) = not_finite {
        return Err(thrown("request", &why));
    }
    // What JavaScript can't write as JSON: a BigInt, or an object that holds itself.
    let text = text.map_err(|error| {
        let why = Reflect::get(&error, &"message".into())
            .ok()
            .and_then(|message| message.as_string())
            .unwrap_or_default();
        thrown("request", &format!("the request isn't JSON: {why}"))
    })?;
    let text = String::from(text);
    let request = FlightRequest::from_json(&text).map_err(|error| refused(&error))?;
    let mut threw = None;
    let flown = request.fly_watching(&mut |row| {
        let Some(on_row) = &on_row else {
            return ControlFlow::Continue(());
        };
        match on_row.call1(&JsValue::UNDEFINED, &Float64Array::from(row)) {
            Ok(answer) if answer.as_bool() != Some(true) => ControlFlow::Continue(()),
            Ok(_) => ControlFlow::Break(()),
            Err(error) => {
                threw = Some(error);
                ControlFlow::Break(())
            }
        }
    });
    if let Some(error) = threw {
        return Err(error);
    }
    let flown = flown.map_err(|error| refused(&error))?;
    let report = flown.report_json(false).map_err(|error| refused(&error))?;
    Ok(Flight {
        report: JSON::parse(&report)?,
        recording: flown.recording,
    })
}

/// The number `value` is, a `Number` object's too, which JSON writes as the number it holds.
fn number(value: &JsValue) -> Option<f64> {
    value.as_f64().or_else(|| {
        value
            .is_instance_of::<Number>()
            .then(|| value.unchecked_ref::<Number>().value_of())
    })
}

/// The names of a recording's columns, in order, each with its unit: `time_s`,
/// `height_above_ground_m` and the rest.
#[wasm_bindgen(js_name = "columnNames")]
#[must_use]
pub fn column_names() -> Vec<String> {
    Recording::column_names()
}

/// The library's version, such as `0.2.0`.
#[wasm_bindgen]
#[must_use]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// The error a request's failure throws.
fn refused(error: &RequestError) -> JsValue {
    let code = match error {
        RequestError::Json(_) | RequestError::Refused(_) => "request",
        RequestError::Stopped => "stopped",
        // `RequestError` can gain members; each is a flight that didn't fly.
        _ => "flight",
    };
    thrown(code, &error.to_string())
}

/// An `HprError` with `code` and `message`.
fn thrown(code: &str, message: &str) -> JsValue {
    let error = Error::new(message);
    error.set_name("HprError");
    // Setting a new key on a new error can't fail; without it the message still says why.
    let _ = Reflect::set(&error, &"code".into(), &code.into());
    error.into()
}
