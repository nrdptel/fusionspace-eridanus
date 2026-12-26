# Refusals, written by hand

Each `.http` file here is one HTTP answer that refuses a request: its status line, its headers, a
blank line and its body. **None was captured from a live server.** They were written by hand after
the forms the standards give, since no one can ask a live service to refuse on demand:

- the statuses 401, 403, 404, 410 and 503: [RFC 9110 §15](https://www.rfc-editor.org/rfc/rfc9110#section-15);
- 429: [RFC 6585 §4](https://www.rfc-editor.org/rfc/rfc6585#section-4);
- `Retry-After`, as seconds or as a date: [RFC 9110 §10.2.3](https://www.rfc-editor.org/rfc/rfc9110#section-10.2.3).

`503.http` has the status ThrustCurve.org was seen to answer with during its outage on October 24,
2026, noted in [issue #880](https://github.com/nrdptel/fusionspace-eridanus/issues/880). Its headers
and body are made up, as every other file's are. What ThrustCurve.org would send for the other
statuses isn't known.

The files end their lines with LF, as the repository's text files do. The test server
(`../../refusals.rs`, and the one in `crates/hpr-cli/src/motor_fetch.rs`) sends the head's lines with
CRLF, as HTTP asks, and closes the connection after the body.
