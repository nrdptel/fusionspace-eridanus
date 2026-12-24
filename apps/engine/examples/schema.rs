//! Prints the JSON Schema of everything the engine hands the interface, for `apps/ui`'s
//! `npm run types`, which writes TypeScript from it. CI runs it again and fails on a difference.

use app_engine::{Drawing, Flown, Launch, Opened, Problem};
use hpr::ranges::ApogeeRanges;
use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, Schema};
use serde_json::{Map, Value};

/// `T`'s schema as it is written: a field left out when it is empty is optional, one never left out
/// is not.
fn of<T: JsonSchema>() -> Value {
    let schema: Schema = SchemaSettings::draft2020_12()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<T>();
    schema.to_value()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let all: Map<String, Value> = [
        ("ApogeeRanges", of::<ApogeeRanges>()),
        ("Drawing", of::<Drawing>()),
        ("Flown", of::<Flown>()),
        ("Launch", of::<Launch>()),
        ("Opened", of::<Opened>()),
        ("Problem", of::<Problem>()),
    ]
    .into_iter()
    .map(|(name, schema)| (name.to_owned(), schema))
    .collect();
    #[allow(clippy::print_stdout, reason = "the schema is what it is for")]
    {
        println!("{}", serde_json::to_string_pretty(&all)?);
    }
    Ok(())
}
