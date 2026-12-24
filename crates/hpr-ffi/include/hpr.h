/* FusionSpace HPR: the C interface.
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * From https://github.com/nrdptel/fusionspace-eridanus
 * How to use it: https://hpr.fusionspace.co/c-and-the-browser.html
 *
 * Written from crates/hpr-ffi/src/abi.rs by `cargo xtask bindings`. Don't edit by hand:
 * the next run overwrites it, and CI fails while it is stale.
 */
#ifndef HPR_H
#define HPR_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * It worked.
 */
#define HPR_OK 0

/*
 * An argument can't be used: a null pointer, or text that isn't UTF-8.
 */
#define HPR_ERROR_ARGUMENT 1

/*
 * The request can't be flown as it is written: not JSON, a key missing or unknown, or something
 * this version doesn't fly.
 */
#define HPR_ERROR_REQUEST 2

/*
 * The library refused one of the request's values, or the flight failed on the way.
 */
#define HPR_ERROR_FLIGHT 3

/*
 * The function watching the flight stopped it.
 */
#define HPR_STOPPED 4

/*
 * The report holds nothing of that kind at that place.
 */
#define HPR_NOT_FOUND 5

/*
 * A fault in the library itself. Please report it, with the request.
 */
#define HPR_ERROR_INTERNAL 6

/*
 * The version of this interface: it goes up when a function, a status or a rule here changes in a
 * way that an already built program would notice.
 */
#define HPR_ABI_VERSION 1

/*
 * Watches a flight, one row of its recording at a time.
 *
 * `row` holds `count` values, in the order of `hpr_column_name`, and is only valid during the
 * call. `user_data` is what `hpr_fly` was given. Return 0 to go on, or anything else to stop the
 * flight. It must return normally: no C++ exception and no `longjmp` may leave it.
 */
typedef int32_t (*hpr_row_callback)(const double *row, size_t count, void *user_data);

/*
 * A flown flight. Made by `hpr_fly`, freed by `hpr_flight_free`.
 */
typedef struct hpr_flight hpr_flight;

/*
 * The library's version, such as `0.2.0`. Not to be freed.
 */
const char *hpr_version(void);

/*
 * The library's `HPR_ABI_VERSION`, for a program to compare with its header's.
 */
uint32_t hpr_abi_version(void);

/*
 * Flies the request in `request_json` and gives its report as JSON text.
 *
 * `request_json` follows `flight-request.schema.json`, and the report `flight-report.schema.json`.
 * The report carries the flight's recording when the request has a `record`.
 *
 * On `HPR_OK`, `*report_json` is the report, to be freed with `hpr_string_free`. On any other
 * status it is null, and `*error` says why, to be freed the same way. `error` may be null.
 *
 * The caller's part:
 *
 * `request_json` must be null or a string ending in a zero byte. `report_json` and `error` must
 * each be null or point to a `char *` that can be written.
 */
int32_t hpr_simulate_json(const char *request_json, char **report_json, char **error);

/*
 * Flies the request in `request_json` and keeps the flight, its report and its recording.
 *
 * `on_row`, unless it is null, is called with each row of the recording as the flight goes, and
 * is handed `user_data` untouched. The recording has a row at every step of the integrator, or
 * at the interval the request's `record` gives.
 *
 * On `HPR_OK`, `*flight` is the flight, to be freed with `hpr_flight_free`. On any other status it
 * is null, and `*error` says why, to be freed with `hpr_string_free`. `error` may be null.
 *
 * The caller's part:
 *
 * `request_json` must be null or a string ending in a zero byte. `flight` and `error` must each be
 * null or point to a pointer that can be written. `on_row` must be safe to call with
 * `user_data` until this returns.
 */
int32_t hpr_fly(
    const char *request_json,
    hpr_row_callback on_row,
    void *user_data,
    hpr_flight **flight,
    char **error);

/*
 * The flight's report as JSON text, without the recording. It lives as long as the flight, and is
 * not to be freed. Its length in bytes, without the zero byte, is written to `*length` unless
 * `length` is null. Null for a null flight.
 *
 * The caller's part:
 *
 * `flight` must be null or a flight `hpr_fly` made that isn't freed yet, and `length` null or a
 * `size_t` that can be written.
 */
const char *hpr_flight_report(const hpr_flight *flight, size_t *length);

/*
 * Reads one number of the flight's report, by its JSON Pointer (RFC 6901), so a C program needs no
 * JSON reader: `/summary/apogee/height_above_ground_m`, or `/events/0/time_s`.
 *
 * `HPR_OK` with the number in `*value`; `HPR_NOT_FOUND` when the report has no number there, such
 * as the apogee of a flight that has none, and `*value` isn't touched.
 *
 * The caller's part:
 *
 * `flight` must be null or a flight `hpr_fly` made that isn't freed yet, `pointer` null or a
 * string ending in a zero byte, and `value` null or a `double` that can be written.
 */
int32_t hpr_flight_number(const hpr_flight *flight, const char *pointer, double *value);

/*
 * Reads one piece of text of the flight's report, by its JSON Pointer (RFC 6901): `/trust`, or
 * `/warnings/0/message`.
 *
 * `HPR_OK` with the text in `*value`, to be freed with `hpr_string_free`; `HPR_NOT_FOUND` when the
 * report has no text there, with `*value` null.
 *
 * The caller's part:
 *
 * `flight` must be null or a flight `hpr_fly` made that isn't freed yet, `pointer` null or a
 * string ending in a zero byte, and `value` null or a `char *` that can be written.
 */
int32_t hpr_flight_text(const hpr_flight *flight, const char *pointer, char **value);

/*
 * How many rows the flight's recording has. 0 for a null flight.
 *
 * The caller's part:
 *
 * `flight` must be null or a flight `hpr_fly` made that isn't freed yet.
 */
size_t hpr_flight_row_count(const hpr_flight *flight);

/*
 * One column of the flight's recording, by its name, such as `height_above_ground_m`: an array of
 * `hpr_flight_row_count` values. It lives as long as the flight, and is not to be freed. Null for
 * a name no column has.
 *
 * The caller's part:
 *
 * `flight` must be null or a flight `hpr_fly` made that isn't freed yet, and `name` null or a
 * string ending in a zero byte.
 */
const double *hpr_flight_column(const hpr_flight *flight, const char *name);

/*
 * Frees a flight. Null is fine. The flight's report and columns go with it.
 *
 * The caller's part:
 *
 * `flight` must be null or a flight `hpr_fly` made that isn't freed yet, and nothing may use it,
 * its report or its columns afterwards.
 */
void hpr_flight_free(hpr_flight *flight);

/*
 * How many columns every recording has, which is how many values `on_row` is handed.
 */
size_t hpr_column_count(void);

/*
 * The name of the column at `index`, from 0, each with its unit: `time_s`,
 * `height_above_ground_m`. It is never to be freed. Null past the last.
 */
const char *hpr_column_name(size_t index);

/*
 * Frees text one of these functions returned through a `char **`. Null is fine.
 *
 * The caller's part:
 *
 * `text` must be null or such a string that isn't freed yet.
 */
void hpr_string_free(char *text);

#ifdef __cplusplus
}
#endif

#endif /* HPR_H */
