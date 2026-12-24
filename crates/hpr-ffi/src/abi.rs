//! The C interface's functions, types and codes. `cargo xtask bindings` writes `include/hpr.h` from
//! this file: every public item here is in the header, with its documentation.

use std::ffi::{CStr, CString, c_char, c_void};
use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::sync::OnceLock;

use hpr::request::{FlightRequest, Flown, Recording, RequestError};

/// It worked.
pub const HPR_OK: i32 = 0;
/// An argument can't be used: a null pointer, or text that isn't UTF-8.
pub const HPR_ERROR_ARGUMENT: i32 = 1;
/// The request can't be flown as it is written: not JSON, a key missing or unknown, or something
/// this version doesn't fly.
pub const HPR_ERROR_REQUEST: i32 = 2;
/// The library refused one of the request's values, or the flight failed on the way.
pub const HPR_ERROR_FLIGHT: i32 = 3;
/// The function watching the flight stopped it.
pub const HPR_STOPPED: i32 = 4;
/// The report holds nothing of that kind at that place.
pub const HPR_NOT_FOUND: i32 = 5;
/// A fault in the library itself. Please report it, with the request.
pub const HPR_ERROR_INTERNAL: i32 = 6;

/// The version of this interface: it goes up when a function, a status or a rule here changes in a
/// way that an already built program would notice.
pub const HPR_ABI_VERSION: u32 = 1;

/// Watches a flight, one row of its recording at a time.
///
/// `row` holds `count` values, in the order of `hpr_column_name`, and is only valid during the
/// call. `user_data` is what `hpr_fly` was given. Return 0 to go on, or anything else to stop the
/// flight. It must return normally: no C++ exception and no `longjmp` may leave it.
pub type HprRowCallback =
    Option<unsafe extern "C" fn(row: *const f64, count: usize, user_data: *mut c_void) -> i32>;

/// A flown flight. Made by `hpr_fly`, freed by `hpr_flight_free`.
#[derive(Debug)]
pub struct HprFlight {
    /// The report as JSON, for `hpr_flight_number` and `hpr_flight_text`.
    report: serde_json::Value,
    /// The same report as text, as it is handed out.
    report_text: String,
    recording: Recording,
}

/// The library's version, such as `0.2.0`. Not to be freed.
#[unsafe(no_mangle)]
pub extern "C" fn hpr_version() -> *const c_char {
    const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
    VERSION.as_ptr().cast()
}

/// The library's `HPR_ABI_VERSION`, for a program to compare with its header's.
#[unsafe(no_mangle)]
pub extern "C" fn hpr_abi_version() -> u32 {
    HPR_ABI_VERSION
}

/// Flies the request in `request_json` and gives its report as JSON text.
///
/// `request_json` follows `flight-request.schema.json`, and the report `flight-report.schema.json`.
/// The report carries the flight's recording when the request has a `record`.
///
/// On `HPR_OK`, `*report_json` is the report, to be freed with `hpr_string_free`. On any other
/// status it is null, and `*error` says why, to be freed the same way. `error` may be null.
///
/// # Safety
///
/// `request_json` must be null or a string ending in a zero byte. `report_json` and `error` must
/// each be null or point to a `char *` that can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hpr_simulate_json(
    request_json: *const c_char,
    report_json: *mut *mut c_char,
    error: *mut *mut c_char,
) -> i32 {
    // SAFETY: the caller's promise about both pointers.
    unsafe {
        put(error, ptr::null_mut());
        put(report_json, ptr::null_mut());
    }
    let made = guarded(|| {
        if report_json.is_null() {
            return Err(Failure::argument("report_json is null"));
        }
        // SAFETY: the caller's promise about `request_json`.
        let request = unsafe { text(request_json, "request_json") }?;
        c_string(hpr::request::fly_json(request)?)
    });
    // SAFETY: as above; `report_json` isn't null when `made` is a report.
    unsafe { answer(made, report_json, error) }
}

/// Flies the request in `request_json` and keeps the flight, its report and its recording.
///
/// `on_row`, unless it is null, is called with each row of the recording as the flight goes, and
/// is handed `user_data` untouched. The recording has a row at every step of the integrator, or
/// at the interval the request's `record` gives.
///
/// On `HPR_OK`, `*flight` is the flight, to be freed with `hpr_flight_free`. On any other status it
/// is null, and `*error` says why, to be freed with `hpr_string_free`. `error` may be null.
///
/// # Safety
///
/// `request_json` must be null or a string ending in a zero byte. `flight` and `error` must each be
/// null or point to a pointer that can be written. `on_row` must be safe to call with
/// `user_data` until this returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hpr_fly(
    request_json: *const c_char,
    on_row: HprRowCallback,
    user_data: *mut c_void,
    flight: *mut *mut HprFlight,
    error: *mut *mut c_char,
) -> i32 {
    // SAFETY: the caller's promise about both pointers.
    unsafe {
        put(error, ptr::null_mut());
        put(flight, ptr::null_mut());
    }
    let made = guarded(|| {
        if flight.is_null() {
            return Err(Failure::argument("flight is null"));
        }
        // SAFETY: the caller's promise about `request_json`.
        let request = FlightRequest::from_json(unsafe { text(request_json, "request_json") }?)?;
        let flown = request.fly_watching(&mut |row| match on_row {
            // SAFETY: `row` is a live slice of its own length, and the caller promises `on_row`
            // may be called with `user_data`.
            Some(on_row) if unsafe { on_row(row.as_ptr(), row.len(), user_data) } != 0 => {
                ControlFlow::Break(())
            }
            _ => ControlFlow::Continue(()),
        })?;
        Ok(Box::into_raw(Box::new(HprFlight::of(flown)?)))
    });
    // SAFETY: as above; `flight` isn't null when `made` is a flight.
    unsafe { answer(made, flight, error) }
}

/// The flight's report as JSON text, without the recording. It lives as long as the flight, and is
/// not to be freed. Its length in bytes, without the zero byte, is written to `*length` unless
/// `length` is null. Null for a null flight.
///
/// # Safety
///
/// `flight` must be null or a flight `hpr_fly` made that isn't freed yet, and `length` null or a
/// `size_t` that can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hpr_flight_report(
    flight: *const HprFlight,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller's promise about `flight`.
    let Some(flight) = (unsafe { flight.as_ref() }) else {
        // SAFETY: the caller's promise about `length`.
        unsafe { put(length, 0) };
        return ptr::null();
    };
    // SAFETY: the caller's promise about `length`.
    unsafe { put(length, flight.report_text.len() - 1) };
    flight.report_text.as_ptr().cast()
}

/// Reads one number of the flight's report, by its JSON Pointer (RFC 6901), so a C program needs no
/// JSON reader: `/summary/apogee/height_above_ground_m`, or `/events/0/time_s`.
///
/// `HPR_OK` with the number in `*value`; `HPR_NOT_FOUND` when the report has no number there, such
/// as the apogee of a flight that has none, and `*value` isn't touched.
///
/// # Safety
///
/// `flight` must be null or a flight `hpr_fly` made that isn't freed yet, `pointer` null or a
/// string ending in a zero byte, and `value` null or a `double` that can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hpr_flight_number(
    flight: *const HprFlight,
    pointer: *const c_char,
    value: *mut f64,
) -> i32 {
    status(guarded(|| {
        // SAFETY: the caller's promises about `flight` and `pointer`.
        let found = unsafe { at(flight, pointer) }?;
        if value.is_null() {
            return Err(Failure::argument("value is null"));
        }
        let number = found
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(Failure::not_found)?;
        // SAFETY: the caller's promise about `value`, which isn't null.
        unsafe { value.write(number) };
        Ok(())
    }))
}

/// Reads one piece of text of the flight's report, by its JSON Pointer (RFC 6901): `/trust`, or
/// `/warnings/0/message`.
///
/// `HPR_OK` with the text in `*value`, to be freed with `hpr_string_free`; `HPR_NOT_FOUND` when the
/// report has no text there, with `*value` null.
///
/// # Safety
///
/// `flight` must be null or a flight `hpr_fly` made that isn't freed yet, `pointer` null or a
/// string ending in a zero byte, and `value` null or a `char *` that can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hpr_flight_text(
    flight: *const HprFlight,
    pointer: *const c_char,
    value: *mut *mut c_char,
) -> i32 {
    // SAFETY: the caller's promise about `value`.
    unsafe { put(value, ptr::null_mut()) };
    let made = guarded(|| {
        // SAFETY: the caller's promises about `flight` and `pointer`.
        let found = unsafe { at(flight, pointer) }?;
        if value.is_null() {
            return Err(Failure::argument("value is null"));
        }
        let text = found
            .and_then(serde_json::Value::as_str)
            .ok_or_else(Failure::not_found)?;
        c_string(text.to_owned())
    });
    // SAFETY: as above; `value` isn't null when `made` is text.
    unsafe { answer(made, value, ptr::null_mut()) }
}

/// How many rows the flight's recording has. 0 for a null flight.
///
/// # Safety
///
/// `flight` must be null or a flight `hpr_fly` made that isn't freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hpr_flight_row_count(flight: *const HprFlight) -> usize {
    // SAFETY: the caller's promise.
    unsafe { flight.as_ref() }.map_or(0, |flight| flight.recording.rows())
}

/// One column of the flight's recording, by its name, such as `height_above_ground_m`: an array of
/// `hpr_flight_row_count` values. It lives as long as the flight, and is not to be freed. Null for
/// a name no column has.
///
/// # Safety
///
/// `flight` must be null or a flight `hpr_fly` made that isn't freed yet, and `name` null or a
/// string ending in a zero byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hpr_flight_column(
    flight: *const HprFlight,
    name: *const c_char,
) -> *const f64 {
    // SAFETY: the caller's promises.
    let (flight, name) = unsafe { (flight.as_ref(), text(name, "name")) };
    match (flight, name) {
        (Some(flight), Ok(name)) => flight
            .recording
            .column(name)
            .map_or(ptr::null(), <[f64]>::as_ptr),
        _ => ptr::null(),
    }
}

/// Frees a flight. Null is fine. The flight's report and columns go with it.
///
/// # Safety
///
/// `flight` must be null or a flight `hpr_fly` made that isn't freed yet, and nothing may use it,
/// its report or its columns afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hpr_flight_free(flight: *mut HprFlight) {
    if !flight.is_null() {
        // SAFETY: `hpr_fly` made it with `Box::into_raw`, and the caller frees it once.
        drop(unsafe { Box::from_raw(flight) });
    }
}

/// How many columns every recording has, which is how many values `on_row` is handed.
#[unsafe(no_mangle)]
pub extern "C" fn hpr_column_count() -> usize {
    columns().len()
}

/// The name of the column at `index`, from 0, each with its unit: `time_s`,
/// `height_above_ground_m`. It is never to be freed. Null past the last.
#[unsafe(no_mangle)]
pub extern "C" fn hpr_column_name(index: usize) -> *const c_char {
    columns()
        .get(index)
        .map_or(ptr::null(), |name| name.as_ptr())
}

/// Frees text one of these functions returned through a `char **`. Null is fine.
///
/// # Safety
///
/// `text` must be null or such a string that isn't freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hpr_string_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: `c_string` made it with `CString::into_raw`, and the caller frees it once.
        drop(unsafe { CString::from_raw(text) });
    }
}

/// The columns' names as C strings, made once.
fn columns() -> &'static [CString] {
    static COLUMNS: OnceLock<Vec<CString>> = OnceLock::new();
    COLUMNS.get_or_init(|| {
        Recording::column_names()
            .into_iter()
            .map(|name| CString::new(name).unwrap_or_default())
            .collect()
    })
}

impl HprFlight {
    fn of(flown: Flown) -> Result<Self, Failure> {
        let mut report_text = flown.report_json(false)?;
        let report = serde_json::from_str(&report_text)
            .map_err(|error| Failure::internal(&error.to_string()))?;
        // JSON text holds no zero byte: serde_json writes one in a string as `\u0000`.
        report_text.push('\0');
        Ok(Self {
            report,
            report_text,
            recording: flown.recording,
        })
    }
}

/// Why a call failed: its status, and its message.
#[derive(Debug)]
struct Failure {
    status: i32,
    message: String,
}

impl Failure {
    fn argument(message: &str) -> Self {
        Self {
            status: HPR_ERROR_ARGUMENT,
            message: message.to_owned(),
        }
    }

    fn internal(message: &str) -> Self {
        Self {
            status: HPR_ERROR_INTERNAL,
            message: format!("a fault in FusionSpace HPR, please report it: {message}"),
        }
    }

    fn not_found() -> Self {
        Self {
            status: HPR_NOT_FOUND,
            message: "the report holds nothing of that kind there".to_owned(),
        }
    }
}

impl From<RequestError> for Failure {
    fn from(error: RequestError) -> Self {
        let status = match &error {
            RequestError::Json(_) | RequestError::Refused(_) => HPR_ERROR_REQUEST,
            RequestError::Stopped => HPR_STOPPED,
            // `RequestError` can gain members; each is a flight that didn't fly.
            _ => HPR_ERROR_FLIGHT,
        };
        Self {
            status,
            message: error.to_string(),
        }
    }
}

/// Runs `call`, a panic in it caught: one that crossed into C would be undefined behavior.
fn guarded<T>(call: impl FnOnce() -> Result<T, Failure>) -> Result<T, Failure> {
    catch_unwind(AssertUnwindSafe(call)).unwrap_or_else(|panic| {
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("no message");
        Err(Failure::internal(message))
    })
}

/// The status of a call that returns nothing else.
fn status(made: Result<(), Failure>) -> i32 {
    made.map_or_else(|failure| failure.status, |()| HPR_OK)
}

/// Hands `made` back: the value through `out`, or the message through `error`.
///
/// # Safety
///
/// `error` must be null or writable, and `out` writable when `made` is a value.
unsafe fn answer<T>(
    made: Result<*mut T, Failure>,
    out: *mut *mut T,
    error: *mut *mut c_char,
) -> i32 {
    match made {
        Ok(value) => {
            // SAFETY: the caller's promise about `out`.
            unsafe { put(out, value) };
            HPR_OK
        }
        Err(failure) => {
            if !error.is_null() {
                let message = c_string(failure.message).unwrap_or(ptr::null_mut());
                // SAFETY: the caller's promise about `error`.
                unsafe { put(error, message) };
            }
            failure.status
        }
    }
}

/// Writes `value` to `out`, unless `out` is null.
///
/// # Safety
///
/// `out` must be null or writable.
unsafe fn put<T>(out: *mut T, value: T) {
    if !out.is_null() {
        // SAFETY: the caller's promise.
        unsafe { out.write(value) };
    }
}

/// The text at `text`, called `what` in an error.
///
/// # Safety
///
/// `text` must be null or a string ending in a zero byte, which outlives the result.
unsafe fn text<'a>(text: *const c_char, what: &str) -> Result<&'a str, Failure> {
    if text.is_null() {
        return Err(Failure::argument(&format!("{what} is null")));
    }
    // SAFETY: the caller's promise.
    unsafe { CStr::from_ptr(text) }
        .to_str()
        .map_err(|_| Failure::argument(&format!("{what} isn't UTF-8 text")))
}

/// What the flight's report holds at `pointer`.
///
/// # Safety
///
/// `flight` must be null or a live flight, which outlives the result, and `pointer` null or a
/// string ending in a zero byte.
unsafe fn at<'a>(
    flight: *const HprFlight,
    pointer: *const c_char,
) -> Result<Option<&'a serde_json::Value>, Failure> {
    // SAFETY: the caller's promises.
    let (flight, pointer) = unsafe { (flight.as_ref(), text(pointer, "pointer")?) };
    let flight = flight.ok_or_else(|| Failure::argument("flight is null"))?;
    Ok(flight.report.pointer(pointer))
}

/// `text` as a C string the caller owns, a zero byte in it as U+FFFD.
fn c_string(text: String) -> Result<*mut c_char, Failure> {
    CString::new(text.replace('\0', "\u{fffd}"))
        .map(CString::into_raw)
        .map_err(|error| Failure::internal(&error.to_string()))
}

#[cfg(test)]
mod tests;
