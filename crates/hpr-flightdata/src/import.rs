//! One entry point for every format HPR Sim reads: give [`read`] a file's bytes, and it
//! recognizes the layout from the content, never the file's name, and reads it into the record
//! every reader fills ([`FlightLog`]).
//!
//! The layouts it recognizes, the raw downloads by their bytes, the GPS logs by their own marks,
//! the rest by the first line that isn't blank:
//!
//! | Format | Recognized by |
//! |---|---|
//! | [Raven `.FIPa`](crate::raven_fipa) | its bytes: they open `#Component=Raven`, and a `#den` line within the first 4,096 is followed by a frame's `:`; told before the file is decoded as text |
//! | [RRC3 `.rff`](crate::rrc3_rff) | its bytes: an MS-NRBF serialization header, version 1.0, and mDACS's `mDACS.AnalysisSupport+FlightRecord` class name within the first 4,096; told before the file is decoded as text |
//! | [ARTS2 `.odf`](crate::arts2_raw) | its bytes: the length 9, then `Ozark.odf`; told before the file is decoded as text |
//! | [RTx `.rtx`](crate::rtx) | its bytes: an MS-NRBF serialization header, version 1.0, then the class record of a `List<Int32>`; told before the file is decoded as text |
//! | [KML](crate::kml) | its root element is `kml`, after any XML declaration and comments |
//! | [GPX](crate::gpx) | its root element is `gpx`, after any XML declaration and comments |
//! | [NMEA 0183](crate::nmea) | at least 3 of its first 50 lines that aren't blank open with a sentence whose checksum checks out, such as `$GPGGA,…*hh` |
//! | [Featherweight GPS CSV](crate::fwgps) | the first line opens `UTCTIME,UNIXTIME,` or `TRACKER,DATE,TIME,` and names the latitude and longitude |
//! | [Featherweight summary CSV](crate::fwsummary) | the first line names `Rocket Name`, and one of the first 200 names `Max Altitude` or `Launch time UTC` |
//! | [PerfectFlite `.pf2`](crate::perfectflite) | names PerfectFlite, such as `PerfectFlite Pnut`, in a file with no `**!!Data:` line (a `.pfa`'s) |
//! | [PerfectFlite `.pfa`](crate::perfectflite::read_pfa) | names PerfectFlite, such as `PerfectFlite Alt15K/WD`, and has a `**!!Data:` line |
//! | [PerfectFlite CSV and text](crate::perfectflite::read_export) | `Time`, `Altitude` and more of an export's names, by commas or tabs; or, with no header row, four tab-separated numbers, the third a temperature ending in `F` or `C`, in either case |
//! | [AltOS CSV](crate::altos) | starts `#version,`, or opens with `#` comments before a `#version,` or `version,serial,` header; or, a table cut from an export, its first line names `time`, `state` and `state_name` and only AltOS's own columns, and of its first 100 rows one gives a state as AltOS's exports number and name it, and none contradicts them |
//! | [Raven FIP CSV](crate::raven) | opens with a time column and holds the Raven's `Axial Accel (Gs)` channel |
//! | [Blue Raven CSV](crate::blueraven) | opens `Year,Month,Day,Time,Flight_Time_(s),Sync,`, or `Flight_Time_(s),Sync,` in a file with no date |
//! | [RRC3 CSV](crate::rrc3) | `Time`, `Altitude`, `Pressure`, `Velocity`, then any of `Temperature`, `Events`, `Voltages` |
//! | [AltimeterCloud CSV](crate::altimetercloud) | a header within the first 65 lines whose first name is `Time(ms)`, in any case, and which also names `acceleration_total(mG)` and `tilt` |
//! | [Entacore AIM CSV](crate::entacore) | the first line starts with a `time` column, names at least two, and names one of the AIM's own channels, such as `Pressure AGL` |
//! | [AltOS `.eeprom`](crate::altos_eeprom) | a JSON object naming `log_format` and `product`; or, within the first 1,000 lines, a `Config version:` line and a `manufacturer altusmetrum.org` line |
//! | [Blue Raven USB download](crate::blueraven_usb) | one of the first 1,000 lines opens `@ LOG_HIR` or `@ LOG_LOW` and closes with a CRC that checks |
//! | [Teensy data logger, tab-separated](crate::teensy) | its first line that isn't blank is a tag, a whole-number clock and values, by tabs, and one of its first 100 is `Alt`, the clock, `P` and a number, `MSL` and a number |
//! | [Radio packets](crate::packets) | its first line that isn't blank is a `255:…:254` packet, a whole number or `Gain[…]`, and a packet is one of its first 100 |
//! | [Radio packets in RTF](crate::packets::read_rtf) | an RTF document, one of whose first 100 lines, its markup taken off, is a `255,…,254` packet |
//! | [Teensy data logger, named fields](crate::teensy::read_named) | its first line that isn't blank states a tag's units, `ICM data in us, …`, and one of its first 100 is a tag, `t`, a clock and name–value pairs, by commas |
//! | [MARSA download](crate::marsa) | its first line that isn't blank is a `<NAME> value` setting, such as `<BARO_ZERO 0> 790`, and one of its first 200 is `<MARSA VERSION>` and a value |
//! | [Console capture](crate::capture) | a start marker, such as `----++++//[[( data start )]]\\++++----`, on a line of its own within the first 1,000; refused, naming its blocks, as its records need the caller's layout ([`capture::read`]) |
//! | [AltOS telemetry](crate::altos_telem) | the first line that isn't blank is `TELEM`, a space, and an even number of hexadecimal digits |
//! | [AltOS telemetry CSV](crate::altos_telem_csv) | the first line that isn't blank opens `serial,tick,ptype,` |
//! | [R-DAS text](crate::rdas) | the first line that isn't blank is `*** Configuration ***`, and a `*** Raw data ***` line comes within the first 200 |
//! | [ARTS2 CSV](crate::arts2) | a first line of `#` and the names `MET Acc Vel iAlt pAlt`, by spaces, tabs or commas, in any case; tried before AltOS's `#` comments |
//! | [ARTS2 raw CSV](crate::arts2_raw::read_csv) | the first line that isn't blank is `MET,Acc(HI),Acc/Baro(LO),Baro(HI),State`, the names as written |
//! | [RTx CSV and text](crate::rtx::read_export) | the first line that isn't blank is `UTC Time,Latitude,Longitude,Altitude,Velocity,VDOP,NavStatus,Sats,SOG,COG`, or its tab-separated text file's `UTC`, `Lat`, an empty name, `Lon`, an empty name, `Alt`, `Vel`, `VDOP`, `Nav`, `Sats`, `SOG`, `COG`, the names as written |
//! | [SillyGoose text](crate::sillygoose) | the first line, or the one after a `CONFIG` line, starts with `timestampMs` and names `pressurePa` and `altitudeM` |
//! | [Silicdyne Fluctus CSV](crate::fluctus) | a `sep=` line, or none, then a header starting `time` that names `deltaTime` and `baro-altitude` |
//! | [Eggtimer text](crate::eggtimer::read_text) | an `Eggtimer … Flight Settings` title before an Eggtimer CSV header, within the first 200 lines that aren't blank |
//! | [Eggtimer CSV](crate::eggtimer) | `T,Alt,` and more of Eggtimer's column names |
//! | [A table read by its header](crate::generic) | tried last: a header row within the first 64 lines, past blank lines, `#` comments and a `sep=` line, that names a clock with a unit of time, such as `Time (s)` or `timestamp__ms`, followed by a row with a number in the clock's cell |
//!
//! Text is read as UTF-8, or as UTF-16 after its byte-order mark ([`decode`]), with any byte-order
//! mark dropped; a byte that isn't UTF-8 becomes U+FFFD, as a `.pf2`'s comments may be in another
//! encoding and no reader uses them.
//!
//! ```
//! use hpr_flightdata::{import, log::LogFormat};
//!
//! let text = "Time,Altitude,Velocity\n0.00,0,0\n0.05,1,8\n0.10,3,30\n";
//! assert_eq!(import::detect(text.as_bytes()), Some(LogFormat::PerfectFliteCsv));
//! let log = import::read(text.as_bytes())?;
//! assert_eq!(log.channels.len(), 2); // the altitude and the velocity; the time is their clock
//! # Ok::<(), hpr_flightdata::error::LogError>(())
//! ```

use std::borrow::Cow;

use crate::error::LogError;
use crate::log::{FlightLog, LogFormat};
use crate::{
    aerospacenu_fcb, aerospacenu_gs, altimax, altimax_als, altimetercloud, altos, altos_eeprom,
    altos_telem, altos_telem_csv, archive, arts2, arts2_raw, blueraven, blueraven_usb, capture,
    eggtimer, entacore, entacore_raw, fluctus, fwgps, fwsummary, generic, gpx, kml, marsa, nmea,
    packets, perfectflite, phone_launch, raven, raven_fipa, rdas, rrc3, rrc3_rff, rtx, sillygoose,
    table, teensy, workbook, xls,
};

/// The formats [`read`] recognizes, in the order it tries them.
pub const FORMATS: &[LogFormat] = &[
    LogFormat::RavenFipa,
    LogFormat::Rrc3Rff,
    LogFormat::Arts2Odf,
    LogFormat::RtxRaw,
    LogFormat::AltimaxAls,
    LogFormat::EntacoreXtra,
    LogFormat::EntacoreDump,
    LogFormat::RadioPacketRtf,
    LogFormat::EggtimerRtf,
    LogFormat::AerospaceNuGroundStationText,
    LogFormat::BlueRavenUsb,
    LogFormat::TeensyTabs,
    LogFormat::TeensyNamed,
    LogFormat::RadioPacketText,
    LogFormat::AltimaxXls,
    LogFormat::Marsa,
    LogFormat::ConsoleCapture,
    LogFormat::Kml,
    LogFormat::Gpx,
    LogFormat::Nmea0183,
    LogFormat::FeatherweightGpsCsv,
    LogFormat::FeatherweightSummaryCsv,
    LogFormat::RdasText,
    LogFormat::AltosEeprom,
    LogFormat::AltosTelemetry,
    LogFormat::AltosTelemetryCsv,
    LogFormat::Arts2Csv,
    LogFormat::Arts2RawCsv,
    LogFormat::RtxCsv,
    LogFormat::RtxText,
    LogFormat::PerfectFlitePf2,
    LogFormat::PerfectFlitePfa,
    LogFormat::AltosCsv,
    LogFormat::RavenFipCsv,
    LogFormat::BlueRavenCsv,
    LogFormat::Rrc3Csv,
    LogFormat::AltimeterCloudCsv,
    LogFormat::EntacoreAimCsv,
    LogFormat::SillyGooseText,
    LogFormat::FluctusCsv,
    LogFormat::AerospaceNuFcbCsv,
    LogFormat::PhoneLaunchCsv,
    LogFormat::EggtimerText,
    LogFormat::EggtimerCsv,
    LogFormat::PerfectFliteCsv,
    LogFormat::PerfectFliteText,
    LogFormat::GenericTable,
];

/// A file's bytes as text: UTF-8, or UTF-16 if the file opens with UTF-16's byte-order mark, as
/// some mDACS exports of an RRC3's flight are; any byte-order mark dropped, and a byte, or a pair
/// of them, that isn't a character replaced by U+FFFD. One such export, among the project's sample
/// files, opens after its UTF-16 mark with a UTF-8 mark's three bytes, each written as a UTF-16
/// character (`ï»¿`): they are dropped too, as the mark they are.
pub fn decode(bytes: &[u8]) -> Cow<'_, str> {
    let utf16 = |bytes: &[u8], unit: fn([u8; 2]) -> u16| {
        let (pairs, odd) = bytes.as_chunks::<2>();
        // An odd byte at the end is half a character.
        let odd = (!odd.is_empty()).then_some(char::REPLACEMENT_CHARACTER);
        let text: String = char::decode_utf16(pairs.iter().map(|pair| unit(*pair)))
            .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
            .chain(odd)
            .collect();
        Cow::Owned(match text.strip_prefix("\u{ef}\u{bb}\u{bf}") {
            Some(rest) => rest.to_owned(),
            None => text,
        })
    };
    if let Some(rest) = bytes.strip_prefix(b"\xff\xfe") {
        utf16(rest, u16::from_le_bytes)
    } else if let Some(rest) = bytes.strip_prefix(b"\xfe\xff") {
        utf16(rest, u16::from_be_bytes)
    } else {
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        String::from_utf8_lossy(bytes)
    }
}

/// The format of a log, recognized from its first line that isn't blank; `None` for a layout HPR
/// Sim doesn't read.
pub fn detect(bytes: &[u8]) -> Option<LogFormat> {
    detect_binary(bytes).or_else(|| detect_text(&decode(bytes)))
}

/// The binary formats, told by their bytes: their text would be mojibake.
fn detect_binary(bytes: &[u8]) -> Option<LogFormat> {
    if raven_fipa::recognizes(bytes) {
        Some(LogFormat::RavenFipa)
    } else if rrc3_rff::recognizes(bytes) {
        Some(LogFormat::Rrc3Rff)
    } else if arts2_raw::recognizes_odf(bytes) {
        Some(LogFormat::Arts2Odf)
    } else if rtx::recognizes_raw(bytes) {
        Some(LogFormat::RtxRaw)
    } else if altimax_als::recognizes(bytes) {
        Some(LogFormat::AltimaxAls)
    } else if entacore_raw::recognizes_xtra(bytes) {
        Some(LogFormat::EntacoreXtra)
    } else if entacore_raw::recognizes_dump(bytes) {
        Some(LogFormat::EntacoreDump)
    } else {
        None
    }
}

fn detect_text(text: &str) -> Option<LogFormat> {
    // Lines end in CR, LF or both, as the readers take them.
    let mut lines = text
        .split(['\r', '\n'])
        .map(str::trim)
        .filter(|line| !line.is_empty());
    let first = lines.next()?;
    // An RTF document is told by its opening group: radio packets by a packet in its first lines,
    // and otherwise an Eggtimer's download.
    if packets::recognizes_rtf(text) {
        return Some(LogFormat::RadioPacketRtf);
    }
    if eggtimer::recognizes_rtf(text) {
        return Some(LogFormat::EggtimerRtf);
    }
    if aerospacenu_gs::recognizes(text) {
        return Some(LogFormat::AerospaceNuGroundStationText);
    }
    // A Blue Raven's USB download is told by a record whose CRC checks.
    if blueraven_usb::recognizes(text) {
        return Some(LogFormat::BlueRavenUsb);
    }
    // A Teensy data logger's file by its `Alt` line, or by its units lines.
    if teensy::recognizes_tabs(text) {
        return Some(LogFormat::TeensyTabs);
    }
    if teensy::recognizes_named(text) {
        return Some(LogFormat::TeensyNamed);
    }
    // Radio packets by a `255:…:254` packet in the first lines.
    if packets::recognizes_text(text) {
        return Some(LogFormat::RadioPacketText);
    }
    // An AltiMAX export by its first five columns.
    if altimax::recognizes(text) {
        return Some(LogFormat::AltimaxXls);
    }
    // A MARSA download by its settings, which open with `<`, before KML's markup.
    if marsa::recognizes(text) {
        return Some(LogFormat::Marsa);
    }
    // A console capture is told by its block markers, past the shell's own lines.
    if capture::recognizes(text) {
        return Some(LogFormat::ConsoleCapture);
    }
    // A GPS log is told by its own marks, which need not be on its first line: an NMEA file may
    // open with the receiver's power-up noise, a KML or GPX file with an XML declaration.
    if kml::recognizes(text) {
        return Some(LogFormat::Kml);
    }
    if gpx::recognizes(text) {
        return Some(LogFormat::Gpx);
    }
    if nmea::recognizes(text) {
        return Some(LogFormat::Nmea0183);
    }
    if fwgps::recognizes(text) {
        return Some(LogFormat::FeatherweightGpsCsv);
    }
    if fwsummary::recognizes(text) {
        return Some(LogFormat::FeatherweightSummaryCsv);
    }
    if rdas::recognizes(text) {
        return Some(LogFormat::RdasText);
    }
    if altos_eeprom::recognizes(text) {
        return Some(LogFormat::AltosEeprom);
    }
    if altos_telem::recognizes(text) {
        return Some(LogFormat::AltosTelemetry);
    }
    if altos_telem_csv::recognizes(text) {
        return Some(LogFormat::AltosTelemetryCsv);
    }
    let altos_header =
        |line: &str| line.starts_with("#version,") || line.starts_with("version,serial,");
    // ARTS2's header opens with `#`, which would otherwise be taken for AltOS's comments.
    if arts2::recognizes(text) {
        return Some(LogFormat::Arts2Csv);
    }
    if arts2_raw::recognizes_csv(text) {
        return Some(LogFormat::Arts2RawCsv);
    }
    if let Some(format) = rtx::export_format(text) {
        return Some(format);
    }
    if first.to_ascii_lowercase().contains("perfectflite") {
        // A `.pfa` names PerfectFlite too, but writes its samples after a `**!!Data:` line, one
        // value a line.
        let pfa = text
            .split(['\r', '\n'])
            .any(|line| line.trim_start().starts_with("**!!"));
        Some(if pfa {
            LogFormat::PerfectFlitePfa
        } else {
            LogFormat::PerfectFlitePf2
        })
    } else if first.starts_with('#') && !altos_header(first) {
        // Only AltOS's CSV opens with `#` comments, such as `# Comments` or `# product TeleMetrum`,
        // before its header.
        std::iter::once(first)
            .chain(lines)
            .find(|line| !line.starts_with('#') || altos_header(line))
            .filter(|line| altos_header(line))
            .map(|_| LogFormat::AltosCsv)
    } else if altos_header(first) || altos::recognizes_table(text) {
        // A table cut from an AltOS export, AltOS's names with no `version` header, is read by
        // its states.
        Some(LogFormat::AltosCsv)
    } else if first.starts_with("Time") && first.contains("Axial Accel (Gs)") {
        // The Raven's export opens with a time column; a Blue Raven's names the same channel
        // further along a header that opens with the date.
        Some(LogFormat::RavenFipCsv)
    } else if blueraven::recognizes(text) {
        Some(LogFormat::BlueRavenCsv)
    } else if rrc3::recognizes(text) {
        Some(LogFormat::Rrc3Csv)
    } else if altimetercloud::recognizes(text) {
        Some(LogFormat::AltimeterCloudCsv)
    } else if entacore::recognizes(text) {
        Some(LogFormat::EntacoreAimCsv)
    } else if sillygoose::recognizes(text) {
        Some(LogFormat::SillyGooseText)
    } else if fluctus::recognizes(text) {
        Some(LogFormat::FluctusCsv)
    } else if aerospacenu_fcb::recognizes(text) {
        Some(LogFormat::AerospaceNuFcbCsv)
    } else if phone_launch::recognizes(text) {
        Some(LogFormat::PhoneLaunchCsv)
    } else if eggtimer::recognizes_text(text) {
        Some(LogFormat::EggtimerText)
    } else if eggtimer::recognizes(text) {
        Some(LogFormat::EggtimerCsv)
    } else if perfectflite::is_headerless_row(first) {
        Some(LogFormat::PerfectFliteText)
    } else {
        match perfectflite::export_separator(first) {
            Some(',') => Some(LogFormat::PerfectFliteCsv),
            Some(_) => Some(LogFormat::PerfectFliteText),
            None => None,
        }
    }
    // A table read by its header is tried after every other layout, so that it never takes a
    // file another reader knows.
    .or_else(|| generic::recognizes(text).then_some(LogFormat::GenericTable))
}

/// Reads a flight log in any format HPR Sim reads.
///
/// # Errors
///
/// [`LogError::Archive`] for a zip archive, whose files [`archive::unpack`] takes out;
/// [`LogError::Workbook`] for an `.xls` worksheet's stream, whose sheet [`xls::read`] reads;
/// [`LogError::Unrecognized`] for a layout HPR Sim doesn't read, naming those it does, or for a
/// file that is empty or holds only blank space, saying so; otherwise whatever the format's
/// reader refuses.
pub fn read(bytes: &[u8]) -> Result<FlightLog, LogError> {
    if archive::is_archive(bytes) {
        return Err(LogError::Archive {
            message: "the file is a zip archive, which holds files rather than a log, or a format \
                      built on one, such as a spreadsheet's `.xlsx`. An archive's files are read \
                      one by one once unpacked (`archive::unpack`). A workbook's sheets are read \
                      one by one (`workbook::read`)"
                .to_owned(),
        });
    }
    if xls::recognizes(bytes) {
        return Err(LogError::Workbook {
            message: "the file is an Excel `.xls` worksheet, which holds a sheet of cells rather \
                      than a log. Its sheet is read once written out as text (`xls::read`)"
                .to_owned(),
        });
    }
    // A binary file isn't decoded as text: its bytes are the reader's.
    let binary = detect_binary(bytes);
    let text = if binary.is_some() {
        Cow::Borrowed("")
    } else {
        decode(bytes)
    };
    let format = binary.or_else(|| detect_text(&text));
    let log = match format {
        Some(LogFormat::PerfectFlitePf2) => perfectflite::read(&text),
        Some(LogFormat::PerfectFlitePfa) => perfectflite::read_pfa(&text),
        Some(LogFormat::PerfectFliteCsv | LogFormat::PerfectFliteText) => {
            perfectflite::read_export(&text)
        }
        Some(LogFormat::AltosCsv) => altos::read(&text),
        Some(LogFormat::RavenFipCsv) => raven::read(&text),
        Some(LogFormat::BlueRavenCsv) => blueraven::read(&text),
        Some(LogFormat::BlueRavenUsb) => blueraven_usb::read(&text),
        Some(LogFormat::TeensyTabs) => teensy::read(&text),
        Some(LogFormat::TeensyNamed) => teensy::read_named(&text),
        Some(LogFormat::RadioPacketText) => packets::read(&text),
        Some(LogFormat::RadioPacketRtf) => packets::read_rtf(&text),
        Some(LogFormat::AltimaxXls) => altimax::read(&text),
        Some(LogFormat::Marsa) => marsa::read(&text),
        Some(LogFormat::Rrc3Csv) => rrc3::read(&text),
        Some(LogFormat::EggtimerCsv) => eggtimer::read(&text),
        Some(LogFormat::EggtimerText) => eggtimer::read_text(&text),
        Some(LogFormat::AltimeterCloudCsv) => altimetercloud::read(&text),
        Some(LogFormat::EntacoreAimCsv) => entacore::read(&text),
        Some(LogFormat::SillyGooseText) => sillygoose::read(&text),
        Some(LogFormat::FluctusCsv) => fluctus::read(&text),
        Some(LogFormat::Arts2Csv) => arts2::read(&text),
        Some(LogFormat::Arts2RawCsv) => arts2_raw::read_csv(&text),
        Some(LogFormat::FeatherweightGpsCsv) => fwgps::read(&text),
        Some(LogFormat::Kml) => kml::read(&text),
        Some(LogFormat::Gpx) => gpx::read(&text),
        Some(LogFormat::Nmea0183) => nmea::read(&text),
        Some(LogFormat::AerospaceNuFcbCsv) => aerospacenu_fcb::read(&text),
        Some(LogFormat::AerospaceNuGroundStationText) => aerospacenu_gs::read(&text),
        Some(LogFormat::PhoneLaunchCsv) => phone_launch::read(&text),
        Some(LogFormat::EggtimerRtf) => eggtimer::read_rtf(&text),
        Some(LogFormat::RavenFipa) => raven_fipa::read(bytes),
        Some(LogFormat::Rrc3Rff) => rrc3_rff::read(bytes),
        Some(LogFormat::Arts2Odf) => arts2_raw::read_odf(bytes),
        Some(LogFormat::RtxRaw) => rtx::read_raw(bytes),
        Some(LogFormat::AltimaxAls) => altimax_als::read(bytes),
        Some(LogFormat::EntacoreXtra) => entacore_raw::read_xtra(bytes),
        Some(LogFormat::EntacoreDump) => entacore_raw::read_dump_one(bytes),
        Some(LogFormat::RtxCsv | LogFormat::RtxText) => rtx::read_export(&text),
        Some(LogFormat::FeatherweightSummaryCsv) => fwsummary::read(&text),
        Some(LogFormat::RdasText) => rdas::read(&text),
        Some(LogFormat::AltosTelemetry) => altos_telem::read(&text),
        Some(LogFormat::AltosTelemetryCsv) => altos_telem_csv::read(&text),
        Some(LogFormat::AltosEeprom) => altos_eeprom::read(&text),
        Some(LogFormat::GenericTable) => generic::read(&text),
        // A capture states no layout for its records: the caller's is needed.
        Some(LogFormat::ConsoleCapture) => Err(capture::needs_a_layout(&text)),
        // Never recognized: a file of records has no marks of its own.
        Some(LogFormat::BinaryRecords) => Err(LogError::Layout {
            message: "a file of binary records is read by a layout the caller states \
                      (`records::read`)"
                .to_owned(),
        }),
        // An empty file, or one of blank space only, names no layout, so say that rather than
        // list every layout it isn't.
        None if bytes.iter().all(u8::is_ascii_whitespace) => Err(LogError::Unrecognized {
            message: if bytes.is_empty() {
                "the file is empty".to_owned()
            } else {
                "the file holds only blank space".to_owned()
            },
        }),
        None => {
            let known: Vec<&str> = FORMATS.iter().map(|format| format.name()).collect();
            Err(LogError::Unrecognized {
                message: format!(
                    "the file is in none of the layouts HPR Sim reads so far: {}",
                    known.join(", ")
                ),
            })
        }
    };
    log.map(|mut log| {
        if format.is_some_and(may_end_unfinished) {
            log.notes.extend(table::unfinished(&text));
        }
        log
    })
}

/// Whether a layout's reader takes a last row cut off inside its last number as it takes a whole
/// one, so that the file's end is checked here ([`table::unfinished`]). Some of the others drop
/// such a line, note it or refuse it, by a check of their own. Others do none of these, MARSA's,
/// RRC3's, Entacore's AIM CSV's and AerospaceNU's flight computer's among them: a last row cut
/// inside its last number is taken as whole, with no note.
fn may_end_unfinished(format: LogFormat) -> bool {
    matches!(
        format,
        LogFormat::PerfectFlitePf2
            | LogFormat::PerfectFlitePfa
            | LogFormat::PerfectFliteCsv
            | LogFormat::PerfectFliteText
            | LogFormat::AltosCsv
            | LogFormat::RavenFipCsv
            | LogFormat::BlueRavenCsv
            | LogFormat::EggtimerCsv
            | LogFormat::AltimeterCloudCsv
            | LogFormat::FluctusCsv
            | LogFormat::Arts2Csv
            | LogFormat::FeatherweightGpsCsv
            | LogFormat::PhoneLaunchCsv
            | LogFormat::RtxCsv
            | LogFormat::RtxText
            | LogFormat::RdasText
            | LogFormat::GenericTable
    )
}

/// Reads one record of a file that may hold several: the sheet `sheet` of a spreadsheet's workbook
/// (`.xlsx` by [`workbook::read`], `.xls` by [`xls::read`]), each sheet read as a file of its own,
/// or the recording `recording` of an Entacore AIM raw dump ([`entacore_raw::read_dump`]), each
/// counted from 0. With no choice, a workbook's one sheet, or of several the one that reads as a
/// log, or the dump's one recording. Any other file is read as [`read`] reads it, and takes
/// neither choice.
///
/// ```
/// use hpr_flightdata::import;
///
/// let csv = b"Time (s),Baro Alt AGL (m)\n0,0\n0.05,0.2\n";
/// assert_eq!(import::read_one(csv, None, None)?, import::read(csv)?);
/// assert!(import::read_one(csv, Some(0), None).is_err());
/// # Ok::<(), hpr_flightdata::error::LogError>(())
/// ```
///
/// # Errors
///
/// [`LogError::Choice`] for a choice the file doesn't take or doesn't hold, and for a workbook or
/// a dump read with none that holds no one record: of several sheets, more than one that reads as
/// a log, or none, or several recordings; the chosen sheet's, or the one sheet's, own refusal; a
/// workbook's own refusal, as [`workbook::read`]'s or [`xls::read`]'s; otherwise as [`read`].
pub fn read_one(
    bytes: &[u8],
    sheet: Option<usize>,
    recording: Option<usize>,
) -> Result<FlightLog, LogError> {
    let choice = |message: String| Err(LogError::Choice { message });
    let sheets = if archive::is_archive(bytes) {
        match workbook::read(bytes) {
            Ok(sheets) => Some(sheets),
            // A zip archive that isn't a workbook is refused as an archive; a workbook that
            // fails is refused for its own fault.
            Err(LogError::NotThisFormat { .. }) => return read(bytes),
            Err(error) => return Err(error),
        }
    } else if xls::recognizes(bytes) {
        Some(xls::read(bytes)?)
    } else {
        None
    };
    if let Some(sheets) = sheets {
        if recording.is_some() {
            return choice(
                "the file is a spreadsheet's workbook, which holds sheets, not recordings: \
                 choose a sheet"
                    .to_owned(),
            );
        }
        let count = sheets.len();
        if let Some(index) = sheet {
            return match sheets.into_iter().nth(index) {
                Some(chosen) => chosen.log,
                None => choice(format!(
                    "the workbook has {count} {}, numbered from 0: it has no sheet {index}",
                    if count == 1 { "sheet" } else { "sheets" }
                )),
            };
        }
        // A workbook of one sheet is read as that sheet, its refusal its own.
        if count == 1 {
            return sheets
                .into_iter()
                .next()
                .map_or(Err(LogError::NoData { format: "workbook" }), |one| one.log);
        }
        let mut reading: Vec<(usize, workbook::SheetLog)> = sheets
            .into_iter()
            .enumerate()
            .filter(|(_, sheet)| sheet.log.is_ok())
            .collect();
        return match reading.len() {
            // Invariant: the one sheet's log is the `Ok` the filter kept.
            1 => reading
                .pop()
                .map_or(Err(LogError::NoData { format: "workbook" }), |(_, one)| {
                    one.log
                }),
            0 => choice(format!(
                "none of the workbook's {count} sheets reads as a log: a table on one is read by \
                 a column mapping, with its sheet chosen"
            )),
            _ => {
                let named = workbook::listed(
                    reading
                        .iter()
                        .map(|(index, sheet)| (*index, sheet.name.as_str())),
                    |index, name| format!("{index} ({name})"),
                );
                choice(format!(
                    "{} of the workbook's {count} sheets read as logs, sheets {named}: choose one",
                    reading.len(),
                ))
            }
        };
    }
    if detect(bytes) == Some(LogFormat::EntacoreDump) {
        if sheet.is_some() {
            return choice(
                "the file is an Entacore AIM raw dump, which holds recordings, not sheets: \
                 choose a recording"
                    .to_owned(),
            );
        }
        let mut recordings = entacore_raw::read_dump(bytes)?;
        let count = recordings.len();
        return match recording {
            Some(index) if index < count => Ok(recordings.swap_remove(index)),
            Some(index) => choice(format!(
                "the dump holds {count} recordings, numbered from 0: it has no recording {index}"
            )),
            // Invariant: `read_dump` returns a recording or an error.
            None if count == 1 => recordings.pop().ok_or(LogError::NoData {
                format: "Entacore AIM raw dump",
            }),
            None => choice(format!(
                "the dump holds {count} recordings: choose one, numbered from 0"
            )),
        };
    }
    if sheet.is_some() || recording.is_some() {
        return choice(
            "the file holds one record, not a workbook's sheets or a dump's recordings: choose \
             neither"
                .to_owned(),
        );
    }
    read(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_archive_is_refused_as_one_to_unpack() {
        for bytes in [&b"PK\x03\x04 the rest"[..], b"PK\x05\x06"] {
            match read(bytes) {
                Err(LogError::Archive { message }) => {
                    assert!(message.contains("archive::unpack"), "{message}");
                }
                other => panic!("expected an archive refusal, got {other:?}"),
            }
        }
    }

    #[test]
    fn each_format_is_recognized_by_its_marks() {
        let cases = [
            ("PerfectFlite Pnut\n", Some(LogFormat::PerfectFlitePf2)),
            (
                "\u{feff}\n\n#version,serial,flight,time\n",
                Some(LogFormat::AltosCsv),
            ),
            (
                "# Altus Metrum flight log\n# serial 1\nversion,serial,flight,time\n",
                Some(LogFormat::AltosCsv),
            ),
            ("#Component=Raven\n", None),
            ("# MET Acc Vel iAlt pAlt\n", Some(LogFormat::Arts2Csv)),
            (
                "MET,Acc(HI),Acc/Baro(LO),Baro(HI),State\n",
                Some(LogFormat::Arts2RawCsv),
            ),
            ("MET,Acc,Baro,State\n", None),
            ("\x09\x00\x00\x00Ozark.odf", Some(LogFormat::Arts2Odf)),
            ("\x09\x00\x00\x00Ozark.od", None),
            (
                "UTC Time,Latitude,Longitude,Altitude,Velocity,VDOP,NavStatus,Sats,SOG,COG\r\n",
                Some(LogFormat::RtxCsv),
            ),
            (
                "\u{feff}UTC\tLat\t\tLon\t\tAlt\tVel\tVDOP\tNav\tSats\tSOG\tCOG\r\n",
                Some(LogFormat::RtxText),
            ),
            ("UTC\tLat\tLon\tAlt\tVel\tVDOP\tNav\tSats\tSOG\tCOG\n", None),
            ("UTC Time,Latitude,Longitude,Altitude\n", None),
            (
                "sep=;\ntime (ms);deltaTime (ms);status;baro-altitude (m)\n",
                Some(LogFormat::FluctusCsv),
            ),
            ("T;Alt;Veloc;FAlt\n", Some(LogFormat::EggtimerCsv)),
            ("0.00\t3\t71.5F\t9.2\n", Some(LogFormat::PerfectFliteText)),
            ("0.00\t3\t21.9C\t9.2\n", Some(LogFormat::PerfectFliteText)),
            ("0.00\t3\t71.5\t9.2\n", None),
            ("0.00\t3\t71.5F\t9.2\t1\n", None),
            ("0.00\t3\tF\t9.2\n", None),
            (
                "Time,Altitude,Temp,Voltage\n",
                Some(LogFormat::PerfectFliteCsv),
            ),
            (
                "Flight_Time_(s),Sync,Gyro_X\n",
                Some(LogFormat::BlueRavenCsv),
            ),
            ("Flight_Time_(s),Sync\n", None),
            ("Sync,Flight_Time_(s),Gyro_X\n", None),
            (
                "timestampMs\tpressurePa\ttempK\taltitudeM\n",
                Some(LogFormat::SillyGooseText),
            ),
            (
                "#foo\n#version,serial,flight,time\n",
                Some(LogFormat::AltosCsv),
            ),
            ("# a note\nTime,Altitude,Velocity\n", None),
            (
                "PerfectFlite Alt15K/WD\nApogee: 900\n**!!Data:\n1200\n",
                Some(LogFormat::PerfectFlitePfa),
            ),
            (
                "Year,Month,Day,Time,Flight_Time_(s),Axial Accel (Gs)\n",
                None,
            ),
            (
                "Time,Altitude,Velocity\r0.00,0,0\r0.05,1,8\r",
                Some(LogFormat::PerfectFliteCsv),
            ),
            (
                "Time@Axial Accel (Gs),Axial Accel (Gs),bILBA\n",
                Some(LogFormat::RavenFipCsv),
            ),
            (
                "Time,LiftOff,Axial Accel (Gs),Baro (Atm)\n",
                Some(LogFormat::RavenFipCsv),
            ),
            (
                "Time, Altitude, Velocity\n",
                Some(LogFormat::PerfectFliteCsv),
            ),
            (
                "Time\tAltitude\tTemp.\tVoltage\n",
                Some(LogFormat::PerfectFliteText),
            ),
            // A team's own export in feet: the generic reader's, M7.1c.
            ("time_s,altitude_ft,temperature,voltage\n", None),
            ("Time,Pressure\n", None),
            ("time,altitude\n", None),
            ("Time,Altitude\n", None),
            (
                "Time,Altitude,Pressure,Velocity,Temperature,Events,Voltages\n",
                Some(LogFormat::Rrc3Csv),
            ),
            (
                "T,Alt,Veloc,FAlt,FVeloc,LDA,LowV,Apogee,N-O,Drogue,Main\r\r\n",
                Some(LogFormat::EggtimerCsv),
            ),
            (
                "Year,Month,Day,Time,Flight_Time_(s),Sync,Gyro_X\n",
                Some(LogFormat::BlueRavenCsv),
            ),
            (
                "<?xml version=\"1.0\"?>\n<!-- a track -->\n<kml xmlns=\"http://www.opengis.net/kml/2.2\"></kml>\n",
                Some(LogFormat::Kml),
            ),
            (
                "<?xml version=\"1.0\"?>\n<gpx></gpx>\n",
                Some(LogFormat::Gpx),
            ),
            (
                "\u{fffd}\u{fffd}x\r\n\
                 $GPGGA,120000.00,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*67\r\n\
                 $GPRMC,120001.00,A,4807.038,N,01131.000,E,022.4,084.4,230394,003.1,W*4B\r\n\
                 $GPGSA,A,3,04,05,,09,12,,,24,,,,,2.5,1.3,2.1*39\r\n",
                Some(LogFormat::Nmea0183),
            ),
            // A sentence quoted inside another log's line isn't NMEA.
            (
                "t=1 rx $GPGGA,120000.00,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*67\n",
                None,
            ),
            (
                "UTCTIME,UNIXTIME,ALT,LAT,LON,#SATS,FIX,HORZV,VERTV,HEAD,FLAGS\n",
                Some(LogFormat::FeatherweightGpsCsv),
            ),
            (
                "TRACKER,DATE,TIME,LAT,LON,ALT,FIX,HORZV,VERTV,HEAD,FLAGS,#TOT\r\n",
                Some(LogFormat::FeatherweightGpsCsv),
            ),
            ("TRACKER,DATE,TIME,RSSI\n", None),
            (
                "{\"log_format\": 14, \"product\": \"EasyMini-v2.0\"}\n46 00",
                Some(LogFormat::AltosEeprom),
            ),
            ("{\"product\": \"EasyMini-v2.0\"}\n", None),
            (
                "~\nConfig version: 1.27\nmanufacturer     altusmetrum.org\nA 1 00 00\n",
                Some(LogFormat::AltosEeprom),
            ),
            ("Config version: 1.27\nA 1 00 00\n", None),
            ("", None),
        ];
        for (text, format) in cases {
            assert_eq!(detect(text.as_bytes()), format, "{text:?}");
        }
    }

    #[test]
    fn utf16_is_read_by_its_byte_order_mark() {
        let text = "Time\tAltitude é\n";
        let mut le = vec![0xff, 0xfe];
        let mut be = vec![0xfe, 0xff];
        for unit in text.encode_utf16() {
            le.extend(unit.to_le_bytes());
            be.extend(unit.to_be_bytes());
        }
        assert_eq!(decode(&le), text);
        assert_eq!(decode(&be), text);
        // An odd byte at the end, and half a surrogate pair, are each one replaced character.
        le.push(b'x');
        assert_eq!(decode(&le), format!("{text}\u{fffd}"));
        assert_eq!(decode(&[0xff, 0xfe, 0x3d, 0xd8]), "\u{fffd}");
        assert_eq!(decode(b"\xef\xbb\xbfa\xff"), "a\u{fffd}");

        // A UTF-8 mark's three bytes written as UTF-16 units after the UTF-16 mark are dropped,
        // once, and only at the start.
        let mut inner = vec![0xff, 0xfe];
        for unit in "\u{ef}\u{bb}\u{bf}Time\u{ef}\u{bb}\u{bf}".encode_utf16() {
            inner.extend(unit.to_le_bytes());
        }
        assert_eq!(decode(&inner), "Time\u{ef}\u{bb}\u{bf}");
    }

    /// A last row cut inside its last number is noted, in four of the layouts [`may_end_unfinished`]
    /// lists, and the same row with a line end isn't.
    #[test]
    fn a_cut_last_row_is_noted_in_four_layouts() {
        for (format, cut) in [
            (
                LogFormat::EggtimerCsv,
                "T,Alt,Veloc,LDA\n0,0,0,0\n0.05,810,20,0\n0.1,8",
            ),
            (
                LogFormat::FluctusCsv,
                "sep=;\ntime (ms);deltaTime (ms);baro-altitude (m)\n1000;20;0\n1020;20;810\n\
                 1040;20;8",
            ),
            (
                LogFormat::GenericTable,
                "Time (s),Baro Alt AGL (m)\n0,0\n1,810\n2,8",
            ),
            (
                LogFormat::PerfectFlitePf2,
                "PerfectFlite Pnut\nData: (time, altitude)\n0,0\n1,810\n2,8",
            ),
        ] {
            assert_eq!(detect(cut.as_bytes()), Some(format));
            let notes = |text: &str| {
                let log = read(text.as_bytes()).unwrap();
                let cut = log.notes.iter().filter(|n| n.contains("cut off there"));
                cut.count()
            };
            assert_eq!(notes(cut), 1, "{format:?}");
            assert_eq!(notes(&format!("{cut}\n")), 0, "{format:?}");
        }
    }

    #[test]
    fn a_layout_no_reader_knows_is_refused_naming_those_that_exist() {
        let error = read(b"Time,Pressure\n0,101325\n").unwrap_err();
        let LogError::Unrecognized { message } = &error else {
            panic!("refused for another reason: {error:?}");
        };
        for format in FORMATS {
            assert!(message.contains(format.name()), "{message}");
        }
    }

    #[test]
    fn an_empty_file_is_refused_as_empty_not_as_every_layout() {
        for (bytes, said) in [
            (&b""[..], "the file is empty"),
            (&b"\n \r\n\t\n"[..], "the file holds only blank space"),
        ] {
            let error = read(bytes).unwrap_err();
            let LogError::Unrecognized { message } = &error else {
                panic!("refused for another reason: {error:?}");
            };
            assert_eq!(message, said);
        }
    }
}
