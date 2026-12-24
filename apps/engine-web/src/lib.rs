//! The app's engine as WebAssembly: the same crate the desktop shell calls, for a page with no
//! server (ADR-456 decision 3).
//!
//! It runs in a worker (`apps/ui/src/engine/worker.ts`), so a flight never holds the page still.
//! Every answer is JSON text the interface parses once, in the types `apps/ui` generates from
//! `app-engine`'s own.

use app_engine::{Design, Launch, Problem, RangeRun};
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// An open design.
#[wasm_bindgen]
#[derive(Debug)]
pub struct WebDesign(Design);

#[wasm_bindgen]
impl WebDesign {
    /// Opens the file `file_name`, whose contents are `bytes`. Throws a problem as JSON text.
    #[wasm_bindgen(constructor)]
    pub fn new(file_name: &str, bytes: &[u8]) -> Result<Self, JsValue> {
        Design::open(file_name, bytes)
            .map(Self)
            .map_err(|problem| thrown(&problem))
    }

    /// What the file holds.
    pub fn opened(&self) -> Result<String, JsValue> {
        json(self.0.opened())
    }

    /// The design to draw in a configuration, or without its motors for none.
    pub fn drawing(&self, configuration: Option<String>) -> Result<String, JsValue> {
        self.0
            .drawing(configuration.as_deref())
            .map_err(|problem| thrown(&problem))
            .and_then(|drawing| json(&drawing))
    }

    /// Flies a configuration from `launch`, as JSON text.
    pub fn fly(&self, configuration: &str, launch: &str) -> Result<String, JsValue> {
        self.0
            .fly(configuration, read(launch)?)
            .map_err(|problem| thrown(&problem))
            .and_then(|flown| json(&flown))
    }

    /// The same flight with its inputs scattered, for the ranges beside the apogee.
    #[wasm_bindgen(js_name = "rangeRun")]
    pub fn range_run(&self, configuration: &str, launch: &str) -> Result<WebRangeRun, JsValue> {
        self.0
            .range_run(configuration, read(launch)?)
            .map(|run| WebRangeRun {
                run,
                apogees_m: Vec::new(),
            })
            .map_err(|problem| thrown(&problem))
    }
}

/// The scattered flights, flown a few at a time so the worker can answer in between.
#[wasm_bindgen]
#[derive(Debug)]
pub struct WebRangeRun {
    run: RangeRun,
    apogees_m: Vec<Option<f64>>,
}

#[wasm_bindgen]
impl WebRangeRun {
    /// How many flights there are.
    #[wasm_bindgen(getter)]
    pub fn flights(&self) -> f64 {
        // A thousand: exact.
        RangeRun::FLIGHTS as f64
    }

    /// Flies up to `count` more and returns how many are done.
    pub fn step(&mut self, count: u32) -> f64 {
        for _ in 0..count {
            let index = self.apogees_m.len() as u64;
            if index >= RangeRun::FLIGHTS {
                break;
            }
            self.apogees_m.push(self.run.apogee_m(index));
        }
        self.apogees_m.len() as f64
    }

    /// The ranges, once every flight is done. Throws before then: a range over part of the
    /// flights would be a different claim.
    pub fn ranges(&self) -> Result<String, JsValue> {
        if self.apogees_m.len() as u64 != RangeRun::FLIGHTS {
            return Err(thrown(&Problem::new(
                "No range yet",
                "Its flights aren’t all done",
                "Wait for them to finish.",
            )));
        }
        json(&RangeRun::ranges(&self.apogees_m))
    }
}

/// The launch a page starts with: `hpr sim`'s own.
#[wasm_bindgen(js_name = "defaultLaunch")]
pub fn default_launch() -> Result<String, JsValue> {
    json(&Launch::default())
}

/// The version of FusionSpace HPR this is.
#[wasm_bindgen]
#[must_use]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

fn json(value: &impl Serialize) -> Result<String, JsValue> {
    serde_json::to_string(value).map_err(|error| JsValue::from_str(&error.to_string()))
}

fn read(launch: &str) -> Result<Launch, JsValue> {
    serde_json::from_str(launch).map_err(|error| JsValue::from_str(&error.to_string()))
}

/// A problem as JSON text, which the worker turns back into one.
fn thrown(problem: &Problem) -> JsValue {
    json(problem).map_or_else(|error| error, |text| JsValue::from_str(&text))
}
