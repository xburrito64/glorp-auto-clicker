// Checks season dates, special days and sunset times against known values: npm test
import assert from "node:assert/strict";
import { createServer } from "vite";

const vite = await createServer({ server: { middlewareMode: true, hmr: false }, appType: "custom", logLevel: "error", optimizeDeps: { noDiscovery: true } });
try {
  const cal = await vite.ssrLoadModule("/src/lib/seasons/calendar.ts");
  const sky = await vite.ssrLoadModule("/src/lib/seasons/sky.ts");
  const d = (s) => new Date(`${s}T12:00`);

  // --- seasons, north and south
  for (const [day, north, south] of [
    ["2026-11-30", "autumn", "spring"], ["2026-12-01", "winter", "summer"], ["2027-02-28", "winter", "summer"], ["2027-03-01", "spring", "autumn"],
    ["2027-05-31", "spring", "autumn"], ["2027-06-01", "summer", "winter"], ["2027-08-31", "summer", "winter"], ["2027-09-01", "autumn", "spring"],
  ]) {
    assert.equal(cal.seasonAt(d(day), 47), north, day);
    assert.equal(cal.seasonAt(d(day), -34), south, `${day} south`);
  }
  assert.equal(cal.seasonKey(d("2026-12-22"), 47), "2026-winter");
  assert.equal(cal.seasonKey(d("2027-02-28"), 47), "2026-winter", "still the same winter after New Year");
  assert.equal(cal.seasonKey(d("2027-12-01"), 47), "2027-winter");
  for (const [day, season, y, m] of [["2026-12-22", "spring", 2027, 2], ["2027-01-10", "spring", 2027, 2], ["2027-03-01", "summer", 2027, 5], ["2027-11-30", "winter", 2027, 11]]) {
    const n = cal.nextSeason(d(day), 47);
    assert.deepEqual([n.season, n.from.getFullYear(), n.from.getMonth(), n.from.getDate()], [season, y, m, 1], day);
  }

  // --- special days
  for (const [day, id] of [
    ["2026-12-17", undefined], ["2026-12-18", "christmas"], ["2026-12-26", "christmas"], ["2026-12-27", undefined],
    ["2026-12-31", "newyear"], ["2027-01-01", "newyear"], ["2027-01-02", undefined],
    ["2027-02-14", "valentine"], ["2027-02-15", undefined], ["2027-03-17", "patrick"], ["2027-07-02", "ufo"], ["2027-10-03", "birthday"], ["2027-10-04", undefined],
    ["2027-10-24", undefined], ["2027-10-25", "halloween"], ["2027-10-31", "halloween"], ["2027-11-01", undefined],
    ["2027-03-25", undefined], ["2027-03-26", "easter"], ["2027-03-29", "easter"], ["2027-03-30", undefined], ["2027-04-01", "fools"],
    ["2029-04-01", "easter"], // both on one day: Easter wins
  ]) assert.equal(cal.specialDayAt(d(day))?.id, id, day);
  // Easter Sundays as published
  for (const day of ["2024-03-31", "2025-04-20", "2026-04-05", "2027-03-28", "2028-04-16", "2029-04-01", "2030-04-21", "2038-04-25", "2049-04-18"]) {
    const e = cal.easterSunday(Number(day.slice(0, 4)));
    assert.deepEqual([e.getMonth() + 1, e.getDate()], day.split("-").slice(1).map(Number), day);
  }
  const newYear = cal.SPECIAL_DAYS.find((x) => x.id === "newyear");
  assert.equal(cal.daysUntil(cal.nextDates(newYear, d("2026-12-22"))[0], d("2026-12-22")), 9);

  // --- sunsets (known times in UTC; the sun's edge touches the horizon at -0.83 degrees)
  const sunset = (day, place) => {
    const t0 = Date.parse(`${day}T00:00Z`) + (12 - place.lon / 15) * 3_600_000; // local noon
    for (let m = 0; m < 720; m++) if (sky.sunHeight(new Date(t0 + m * 60_000), place) < -0.833) return new Date(t0 + m * 60_000);
  };
  const near = (got, want, name) => {
    const off = Math.abs(got - Date.parse(want)) / 60_000;
    assert.ok(off <= 12, `${name}: ${got.toISOString()} instead of ${want}`);
    console.log(`  ${name}: ${off.toFixed(0)} min off`);
  };
  const zurich = sky.placeFor("Europe/Zurich", -60);
  near(sunset("2026-12-21", zurich), "2026-12-21T15:38Z", "Zurich, December 16:38");
  near(sunset("2027-06-21", zurich), "2027-06-21T19:26Z", "Zurich, June 21:26");
  near(sunset("2026-12-21", sky.placeFor("Australia/Sydney", -600)), "2026-12-21T09:05Z", "Sydney, December 20:05");
  near(sunset("2026-12-21", sky.placeFor("America/New_York", 300)), "2026-12-21T21:32Z", "New York, December 16:32");

  const at = (iso) => sky.phaseAt(new Date(iso), zurich);
  assert.equal(at("2026-12-22T12:00+01:00"), "day");
  assert.equal(at("2026-12-22T16:40+01:00"), "glow");
  assert.equal(at("2026-12-22T18:00+01:00"), "night");
  assert.equal(at("2027-06-21T20:00+02:00"), "day");
  assert.equal(at("2027-06-21T23:00+02:00"), "night");
  // Far north: never bright in December, never dark in June.
  const svalbard = sky.placeFor("Arctic/Longyearbyen", -60);
  for (let h = 0; h < 24; h++) {
    const hh = String(h).padStart(2, "0");
    assert.equal(sky.phaseAt(new Date(`2026-12-22T${hh}:00Z`), svalbard), "night");
    assert.equal(sky.phaseAt(new Date(`2027-06-21T${hh}:00Z`), svalbard), "day");
  }
  // Every time zone gets a sensible place.
  for (const zone of Intl.supportedValuesOf("timeZone")) {
    const p = sky.placeFor(zone, 0);
    assert.ok(Math.abs(p.lat) <= 90 && Math.abs(p.lon) <= 180, zone);
  }
  assert.ok(sky.placeFor("Antarctica/McMurdo", -720).lat < 0);
  console.log("seasons: all good");
} finally {
  await vite.close();
}
