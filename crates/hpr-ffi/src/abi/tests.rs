//! The C functions called as C calls them, by pointer: their statuses, what they give back and
//! what they refuse. `examples/calisto.c` is the same from C, on the reference flight.

use std::ffi::{CStr, CString, c_char, c_void};
use std::ptr;

use super::*;

const VALETUDO: &str = include_str!("../../../../validation/designs/rocketpy-valetudo.json");

fn request(rest: &str) -> CString {
    CString::new(format!(
        r#"{{"design": {VALETUDO},
            "site": {{"latitude_deg": 32.99, "longitude_deg": -106.97, "elevation_m": 1400}},
            "rail": {{"length_m": 5, "inclination_deg": 85}},
            "parachutes": [{{"name": "main", "cd_s_m2": 0.8, "trigger": {{"kind": "apogee"}}}}]
            {rest}}}"#
    ))
    .unwrap()
}

/// Takes a string a function gave, and frees it as C would.
fn taken(text: *mut c_char) -> String {
    assert!(!text.is_null());
    let copy = unsafe { CStr::from_ptr(text) }.to_str().unwrap().to_owned();
    unsafe { hpr_string_free(text) };
    copy
}

fn flown(request: &CStr) -> *mut HprFlight {
    let (mut flight, mut error) = (ptr::null_mut(), ptr::null_mut());
    let status = unsafe {
        hpr_fly(
            request.as_ptr(),
            None,
            ptr::null_mut(),
            &mut flight,
            &mut error,
        )
    };
    assert_eq!(status, HPR_OK);
    assert!(error.is_null());
    flight
}

#[test]
fn the_report_is_the_library_s_byte_for_byte() {
    let request = request(r#", "record": {"interval_s": 0.5}"#);
    let library = hpr::request::fly_json(request.to_str().unwrap()).unwrap();
    let (mut report, mut error) = (ptr::null_mut(), ptr::null_mut());
    let status = unsafe { hpr_simulate_json(request.as_ptr(), &mut report, &mut error) };
    assert_eq!(status, HPR_OK);
    assert!(error.is_null());
    assert_eq!(taken(report), library);
}

#[test]
fn a_flight_gives_its_report_its_numbers_and_its_columns() {
    let asked = request("");
    let library = FlightRequest::from_json(asked.to_str().unwrap())
        .unwrap()
        .fly()
        .unwrap();
    let flight = flown(&asked);
    let mut length = 0;
    let text = unsafe { CStr::from_ptr(hpr_flight_report(flight, &mut length)) };
    assert_eq!(text.to_bytes().len(), length);
    assert_eq!(text.to_str().unwrap(), library.report_json(false).unwrap());

    let mut number = 0.0;
    let at = |pointer: &CStr, value: &mut f64| unsafe {
        hpr_flight_number(flight, pointer.as_ptr(), value)
    };
    assert_eq!(
        at(c"/summary/apogee/height_above_ground_m", &mut number),
        HPR_OK
    );
    let apogee_m = library.report.summary.apogee.unwrap().height_above_ground_m;
    assert_eq!(number.to_bits(), apogee_m.to_bits());
    // Text, an object and nothing at all are no number, and leave the value alone.
    for pointer in [c"/trust", c"/summary", c"/summary/nothing"] {
        assert_eq!(at(pointer, &mut number), HPR_NOT_FOUND, "{pointer:?}");
        assert_eq!(number.to_bits(), apogee_m.to_bits());
    }
    let mut text = ptr::null_mut();
    let status = unsafe { hpr_flight_text(flight, c"/trust".as_ptr(), &mut text) };
    assert_eq!(
        (status, taken(text)),
        (HPR_OK, hpr::request::TRUST.to_owned())
    );
    let status = unsafe { hpr_flight_text(flight, c"/events/0/time_s".as_ptr(), &mut text) };
    assert_eq!(status, HPR_NOT_FOUND);
    assert!(text.is_null());

    let rows = unsafe { hpr_flight_row_count(flight) };
    assert_eq!(rows, library.recording.rows());
    assert!(rows > 100);
    for index in 0..hpr_column_count() {
        let name = hpr_column_name(index);
        let values = unsafe { hpr_flight_column(flight, name) };
        assert!(!values.is_null());
        let values = unsafe { std::slice::from_raw_parts(values, rows) };
        assert_eq!(values, library.recording.values[index]);
    }
    assert!(hpr_column_name(hpr_column_count()).is_null());
    assert!(unsafe { hpr_flight_column(flight, c"height".as_ptr()) }.is_null());
    unsafe { hpr_flight_free(flight) };
}

/// Counts its rows in `user_data`, and stops the flight at the third.
unsafe extern "C" fn three(row: *const f64, count: usize, user_data: *mut c_void) -> i32 {
    assert!(!row.is_null());
    assert_eq!(count, hpr_column_count());
    let seen = unsafe { &mut *user_data.cast::<i32>() };
    *seen += 1;
    i32::from(*seen == 3)
}

#[test]
fn the_callback_can_stop_the_flight() {
    let mut seen = 0_i32;
    let (mut flight, mut error) = (ptr::dangling_mut(), ptr::null_mut());
    let status = unsafe {
        hpr_fly(
            request("").as_ptr(),
            Some(three),
            (&raw mut seen).cast(),
            &mut flight,
            &mut error,
        )
    };
    assert_eq!((status, seen), (HPR_STOPPED, 3));
    assert!(flight.is_null());
    assert!(taken(error).contains("stopped"));
}

#[test]
fn a_failure_has_its_status_its_message_and_no_result() {
    let long = request(r#", "wind": {"speed_m_s": -1, "from_deg": 0}"#);
    for (text, wanted, says) in [
        (c"not JSON", HPR_ERROR_REQUEST, "the request"),
        (c"{}", HPR_ERROR_REQUEST, "design"),
        (c"\xff", HPR_ERROR_ARGUMENT, "UTF-8"),
        (long.as_c_str(), HPR_ERROR_FLIGHT, "wind"),
    ] {
        let (mut report, mut error) = (ptr::dangling_mut(), ptr::null_mut());
        let status = unsafe { hpr_simulate_json(text.as_ptr(), &mut report, &mut error) };
        assert_eq!(status, wanted, "{text:?}");
        assert!(report.is_null());
        let why = taken(error);
        assert!(why.contains(says), "{why}");
    }
}

#[test]
fn null_pointers_are_refused_or_harmless() {
    let (mut report, mut flight) = (ptr::null_mut(), ptr::null_mut());
    let null = ptr::null();
    unsafe {
        assert_eq!(
            hpr_simulate_json(null, &mut report, ptr::null_mut()),
            HPR_ERROR_ARGUMENT
        );
        assert_eq!(
            hpr_simulate_json(c"{}".as_ptr(), ptr::null_mut(), ptr::null_mut()),
            HPR_ERROR_ARGUMENT
        );
        assert_eq!(
            hpr_fly(null, None, ptr::null_mut(), &mut flight, ptr::null_mut()),
            HPR_ERROR_ARGUMENT
        );
        assert_eq!(
            hpr_fly(
                c"{}".as_ptr(),
                None,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut()
            ),
            HPR_ERROR_ARGUMENT
        );
        let mut number = 1.0;
        assert_eq!(
            hpr_flight_number(ptr::null(), c"".as_ptr(), &mut number),
            HPR_ERROR_ARGUMENT
        );
        assert_eq!(number, 1.0);
        assert_eq!(
            hpr_flight_text(ptr::null(), c"".as_ptr(), ptr::null_mut()),
            HPR_ERROR_ARGUMENT
        );
        let mut length = 1;
        assert!(hpr_flight_report(ptr::null(), &mut length).is_null());
        assert_eq!(length, 0);
        assert_eq!(hpr_flight_row_count(ptr::null()), 0);
        assert!(hpr_flight_column(ptr::null(), c"mach".as_ptr()).is_null());
        hpr_flight_free(ptr::null_mut());
        hpr_string_free(ptr::null_mut());
    }
}

#[test]
fn a_panic_is_an_internal_error() {
    let caught = guarded::<()>(|| panic!("a test's own"));
    let failure = caught.unwrap_err();
    assert_eq!(failure.status, HPR_ERROR_INTERNAL);
    assert!(
        failure.message.contains("a test's own"),
        "{}",
        failure.message
    );
}

#[test]
fn the_versions_are_the_library_s() {
    let version = unsafe { CStr::from_ptr(hpr_version()) };
    assert_eq!(version.to_str().unwrap(), env!("CARGO_PKG_VERSION"));
    assert_eq!(hpr_abi_version(), HPR_ABI_VERSION);
}
