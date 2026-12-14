import { parseSerial, makes } from "./mod.ts";
const ok = (c: boolean, m: string) => { if (!c) { console.error("FAIL", m); process.exit(1); } };
const a = parseSerial("1581C5FKD12345678\0\0");
ok(a.ok && a.manufacturerCode === "1581" && a.makes[0] === "DJI", "dji");
ok(parseSerial("2224ELV502026080001").ok, "range serial");
const b = parseSerial("1581C5FKD123"); ok(!b.ok && b.error === "length-mismatch", "mismatch");
const c = parseSerial("15O1A1234567890"); ok(!c.ok && c.error === "character", "letter O");
ok(makes("ZZZZ").length === 0, "unknown code");
console.log("ok");
