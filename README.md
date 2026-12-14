# remote-id-serial

Parse and check ANSI/CTA-2063-A drone serial numbers, the serial a Remote ID broadcast (ASTM F3411, FAA Part 89) carries in its Basic ID message, and name the maker behind the 4-character manufacturer code. `no_std`, no dependencies, no allocation.

```rust
use remote_id_serial::Serial;

let s = Serial::parse("1581C5FKD12345678")?;     // NUL padding from the Basic ID field is trimmed
assert_eq!(s.manufacturer_code(), "1581");
assert_eq!(s.makes(), &["DJI"]);
assert!(Serial::parse("1581C5FKD123").is_err()); // length code says 12 characters follow, 7 do
```

What `parse` checks: 6 to 20 characters; digits and upper-case letters without O and I; a length character (1-9, A-F) that matches the rest. Errors say which rule broke, which is what a receiver needs to flag a malformed or spoofed ID.

The manufacturer-code table comes from the FAA Remote ID Declaration of Compliance listing: for each code, the makes whose accepted declarations list serials with it. An empty answer means no FAA declaration uses the code. The table is rebuilt daily in [faa-remote-id-serials](https://github.com/Mattbusel/faa-remote-id-serials), which also has every declared serial number and range (make, model, status for a full serial) as one SQLite file.

Decoding the broadcasts: [`remoteid`](https://crates.io/crates/remoteid). Fusing receivers, spotting spoofed IDs and checking tracks against live FAA airspace and TFRs: [UAS Pro](https://uas.tensorust.com/?channel=remote-id-serial-crate&utm_source=remote-id-serial-crate).

Licence: MIT OR Apache-2.0. The manufacturer table is derived from public FAA data.
