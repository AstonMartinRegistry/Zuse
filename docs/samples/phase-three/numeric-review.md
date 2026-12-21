# Numeric and record processing

The screening records often credit a specialized loop or a different library than the one under review. Keep each operation's input guarantees and output bytes with its result. Only [decimal lines](decimal/) were reimplemented and retimed in this group.

## Integer output

- [itoa 1.0.19](https://docs.rs/crate/itoa/1.0.19/source/src/lib.rs) around lines 219 and 263 divides into groups of four and looks up decimal pairs while filling a buffer from the end. [encoder-itoa 1.0.10](https://docs.rs/crate/encoder-itoa/1.0.10/source/src/lib.rs) lines 147–192 give another backwards buffer control.
- [itoap 1.0.1](https://docs.rs/crate/itoap/1.0.1/source/src/lib.rs) exposes direct append through write_to_string. [lexical-write-integer 1.0.6](https://docs.rs/crate/lexical-write-integer/1.0.6/source/src/jeaiii.rs) specializes arithmetic by magnitude. Compare both with identical delimiters and reuse. Our independent implementation generates its own triple table, includes LF in the final block and uses constant copy widths. Pair lookups in the earlier hex and signed-delta studies inspired the layout. Binary vu64 output has a different wire format.
- A pilot using variable-length slices lost to itoap. Small integers benefited when the delimiter and digits could be copied at once. Large values require multiple operations and still lose.

## CSV

- [csv 1.4.0](https://docs.rs/crate/csv/1.4.0/source/src/writer.rs) line 960 specializes existing ByteRecord output. Account for constructing those records if the application holds native integers.
- [csv-async 1.3.1](https://docs.rs/crate/csv-async/1.3.1/source/src/async_readers/mod.rs) lines 873–896 feed reusable record storage to the core reader. [csv-core 0.1.13](https://docs.rs/crate/csv-core/0.1.13/source/src/reader.rs) line 622 tracks input, packed bytes and field ends separately. The async screen on resident buffers does not establish an I/O advantage.
- [csveee 0.2.1](https://docs.rs/crate/csveee/0.2.1/source/src/scheduler/resolve.rs) line 248 selects the parser automatically. Its parser/dfa/table.rs line 115 groups structural bytes for word scans. [csv_lib 1.0.7](https://docs.rs/crate/csv_lib/1.0.7/source/src/csv/csv_reader.rs) line 66 uses a three-byte search or platform-specific scan. Test automatic selection before replacing it. CSV quoting, multiline fields, CRLF and empty records require independent checks. Earlier CSV output remains archived.

## Dates

- [chrono 0.4.46](https://docs.rs/crate/chrono/0.4.46/source/src/format/parse.rs) line 585 uses relaxed RFC 3339 parsing with a suffix check for FixedOffset. Its lead on valid offset timestamps does not establish strict validation. [rfc3339-fast 0.3.1](https://docs.rs/crate/rfc3339-fast/0.3.1/source/src/lib.rs) near line 909 uses checked digit classification and negative accumulation. A known-valid fixed-width shortcut cannot accept arbitrary user dates.
- [httpdate 1.0.4](https://docs.rs/crate/httpdate/1.0.4/source/src/date.rs) line 180 selects fixed weekday spellings. Reusing an entire formatted second can avoid the work on grouped requests. Test unique, repeated and out-of-order timestamps before adding a cache.

## Floating point

- [fast-float 0.2.0](https://docs.rs/crate/fast-float/0.2.0/source/src/number.rs) line 122 parses the sign and numeric components. [minimal-lexical 0.2.1](https://docs.rs/crate/minimal-lexical/0.2.1/source/src/number.rs) line 46 documents precision requirements for fast arithmetic. A fixed-scale integer parser needs explicit overflow handling and rounding checks.
- [zmij 1.0.23](https://docs.rs/crate/zmij/1.0.23/source/src/lib.rs) lines 170–208 use high products and exponent estimation. It led the earlier finite telemetry screen. Compare exact spelling with [ryu 1.0.23](https://docs.rs/crate/ryu/1.0.23/source/src/buffer/mod.rs) line 72 and [ryu-js 1.0.4](https://docs.rs/crate/ryu-js/1.0.4/source/src/buffer/mod.rs) line 80. Both expose finite-only formatting. Test rounding ties, signed zero, exponents and nonfinite policy before changing formatters.
