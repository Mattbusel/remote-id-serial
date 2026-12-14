# @tensorust/remote-id-serial

Parse and check ANSI/CTA-2063-A drone serial numbers (the serial in a Remote ID broadcast) and name the maker behind the 4-character manufacturer code, from the FAA Remote ID declarations. Browsers, Deno, Node and Bun; no dependencies.

```ts
import { parseSerial } from "jsr:@tensorust/remote-id-serial"; // npx jsr add @tensorust/remote-id-serial
const s = parseSerial("1581C5FKD12345678");
if (s.ok) console.log(s.manufacturerCode, s.makes); // "1581" ["DJI"]
else console.log(s.error, s.message);
```

Full serial to make, model and status for every FAA-declared serial and range: [faa-remote-id-serials](https://github.com/Mattbusel/faa-remote-id-serials). Rust: [`remote-id-serial`](https://crates.io/crates/remote-id-serial). Fusing receivers, spotting spoofed IDs and checking tracks against live FAA airspace: [UAS Pro](https://uas.tensorust.com/?channel=remote-id-serial-jsr&utm_source=remote-id-serial-jsr).
