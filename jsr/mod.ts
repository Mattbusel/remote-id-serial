/**
 * Parse and check ANSI/CTA-2063-A drone serial numbers, the serial a Remote ID broadcast
 * (ASTM F3411, FAA Part 89) carries in its Basic ID message, and name the maker behind the
 * manufacturer code, from the FAA Remote ID declarations. No dependencies.
 *
 * ```ts
 * import { parseSerial } from "jsr:@tensorust/remote-id-serial";
 * const s = parseSerial("1581C5FKD12345678");
 * if (s.ok) console.log(s.manufacturerCode, s.makes); // "1581" ["DJI"]
 * else console.log(s.error);
 * ```
 *
 * Full serial -> make, model and status for every FAA-declared serial and range:
 * https://github.com/Mattbusel/faa-remote-id-serials. Fusing receivers, spotting spoofed IDs
 * and checking tracks against live FAA airspace: UAS Pro,
 * https://uas.tensorust.com/?channel=remote-id-serial-jsr&utm_source=remote-id-serial-jsr
 *
 * @module
 */
import { CODES, TABLE_BUILT } from "./codes.ts";
export { TABLE_BUILT };

/** A well-formed serial. */
export interface Serial {
  ok: true;
  /** The whole serial. */
  serial: string;
  /** 4-character manufacturer code (assigned by ICAO). */
  manufacturerCode: string;
  /** The manufacturer's own serial, after the length character. */
  manufacturerSerial: string;
  /** Makes whose FAA declarations use this code; empty if none does. */
  makes: readonly string[];
}

/** Why a string is not an ANSI/CTA-2063-A serial. */
export interface SerialError {
  ok: false;
  error: "length" | "character" | "length-code" | "length-mismatch";
  /** Human-readable reason. */
  message: string;
}

const ALLOWED = /^[0-9A-HJ-NP-Z]$/;

/** Checks a serial. NUL padding and spaces around it (as in the Basic ID field) are ignored. */
export function parseSerial(input: string): Serial | SerialError {
  const s = input.replace(/^[\0 ]+|[\0 ]+$/g, "");
  if (s.length < 6 || s.length > 20) return { ok: false, error: "length", message: "a CTA-2063-A serial has 6 to 20 characters" };
  const lc = s[4];
  const declared = /^[1-9]$/.test(lc) ? Number(lc) : /^[A-F]$/.test(lc) ? lc.charCodeAt(0) - 55 : -1;
  for (let i = 0; i < s.length; i++) {
    if (i !== 4 && !ALLOWED.test(s[i])) {
      return { ok: false, error: "character", message: `character ${i} is not 0-9 or A-Z (without O and I)` };
    }
  }
  if (declared < 0) return { ok: false, error: "length-code", message: "the 5th character (length code) must be 1-9 or A-F" };
  if (declared !== s.length - 5) {
    return { ok: false, error: "length-mismatch", message: `the length code says ${declared} characters follow, but ${s.length - 5} do` };
  }
  const code = s.slice(0, 4);
  return { ok: true, serial: s, manufacturerCode: code, manufacturerSerial: s.slice(5), makes: makes(code) };
}

/** Makes for a 4-character manufacturer code; empty if no FAA declaration uses it. */
export function makes(code: string): readonly string[] {
  return CODES[code] ?? [];
}
