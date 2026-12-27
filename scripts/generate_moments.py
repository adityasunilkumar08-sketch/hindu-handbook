#!/usr/bin/env python3
"""
Generate compact UTC Panchangam moment files using Swiss Ephemeris (Lahiri ayanamsa).

Outputs per-year JSON files in assets/data/panchang/moments_<YEAR>.json containing:
  - solar_ingresses: [[utc_sec, rasi_idx_0_to_11], ...]  (0 = Mesha / Chithirai)
  - tithis:          [[utc_sec, tithi_idx_0_to_29], ...] (0 = Shukla Pratipada .. 14 = Pournami .. 29 = Amavasai)
  - nakshatras:      [[utc_sec, nak_idx_0_to_26], ...]   (0 = Ashwini .. 26 = Revati)

License note: pyswisseph wraps Swiss Ephemeris (dual-licensed AGPLv3 / commercial).
This script runs offline / in CI to produce static UTC timestamp JSON only.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
from pathlib import Path
import swisseph as swe

UNIX_EPOCH_JD = 2440587.5  # 1970-01-01T00:00:00Z
SIDEREAL_FLAGS = swe.FLG_MOSEPH | swe.FLG_SIDEREAL


def unix_to_jd(unix_sec: float) -> float:
    return UNIX_EPOCH_JD + unix_sec / 86400.0


def sidereal_sun_lon(unix_sec: float) -> float:
    res, _ = swe.calc_ut(unix_to_jd(unix_sec), swe.SUN, SIDEREAL_FLAGS)
    return res[0] % 360.0


def sidereal_moon_lon(unix_sec: float) -> float:
    res, _ = swe.calc_ut(unix_to_jd(unix_sec), swe.MOON, SIDEREAL_FLAGS)
    return res[0] % 360.0


def tithi_angle(unix_sec: float) -> float:
    return (sidereal_moon_lon(unix_sec) - sidereal_sun_lon(unix_sec)) % 360.0


def signed_angle_diff(angle: float, target: float) -> float:
    d = (angle - target) % 360.0
    if d >= 180.0:
        d -= 360.0
    return d


def bisect_crossing(fn, target: float, lo: float, hi: float) -> int:
    for _ in range(36):
        mid = 0.5 * (lo + hi)
        if signed_angle_diff(fn(mid), target) < 0.0:
            lo = mid
        else:
            hi = mid
    return int(round(0.5 * (lo + hi)))


def find_transitions(fn, count: int, start_utc: int, end_utc: int, step_sec: int) -> list[list[int]]:
    step_deg = 360.0 / count
    events: list[list[int]] = []

    t = start_utc
    prev_idx = int(fn(t) // step_deg) % count
    while t < end_utc:
        t_next = min(t + step_sec, end_utc)
        next_idx = int(fn(t_next) // step_deg) % count
        if next_idx != prev_idx:
            # Handle fast motion safely even if more than 1 index stepped (rare)
            cur = prev_idx
            while cur != next_idx:
                nxt = (cur + 1) % count
                target = nxt * step_deg
                cross_utc = bisect_crossing(fn, target, float(t), float(t_next))
                events.append([cross_utc, nxt])
                cur = nxt
            prev_idx = next_idx
        t = t_next

    events.sort(key=lambda item: item[0])
    return events


def generate_year(year: int, out_dir: Path) -> dict:
    swe.set_sid_mode(swe.SIDM_LAHIRI, 0.0, 0.0)

    # Include 35 days before Jan 1 so Jan 1 always knows active Tamil solar month & tithi/nakshatra
    start_dt = dt.datetime(year, 1, 1, tzinfo=dt.timezone.utc) - dt.timedelta(days=35)
    end_dt = dt.datetime(year + 1, 1, 3, tzinfo=dt.timezone.utc)
    start_utc = int(start_dt.timestamp())
    end_utc = int(end_dt.timestamp())

    solar_ingresses = find_transitions(sidereal_sun_lon, 12, start_utc, end_utc, step_sec=6 * 3600)
    tithis = find_transitions(tithi_angle, 30, start_utc, end_utc, step_sec=2 * 3600)
    nakshatras = find_transitions(sidereal_moon_lon, 27, start_utc, end_utc, step_sec=2 * 3600)

    payload = {
        "year": year,
        "ayanamsa": "Lahiri",
        "method": "Drik (Swiss Ephemeris Moshier)",
        "solar_ingresses": solar_ingresses,
        "tithis": tithis,
        "nakshatras": nakshatras,
    }

    out_file = out_dir / f"moments_{year}.json"
    out_file.write_text(json.dumps(payload, separators=(",", ":")), encoding="utf-8")
    return {
        "year": year,
        "file": out_file.name,
        "bytes": out_file.stat().st_size,
        "solar": len(solar_ingresses),
        "tithis": len(tithis),
        "nakshatras": len(nakshatras),
    }


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate UTC Panchangam moments JSON.")
    parser.add_argument("--start-year", type=int, default=dt.datetime.now(dt.timezone.utc).year)
    parser.add_argument("--years", type=int, default=4, help="Number of years from start-year inclusive")
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=Path(__file__).resolve().parent.parent / "assets" / "data" / "panchang",
    )
    args = parser.parse_args()
    args.out_dir.mkdir(parents=True, exist_ok=True)

    summaries = []
    for yr in range(args.start_year, args.start_year + args.years):
        summaries.append(generate_year(yr, args.out_dir))

    manifest = {
        "years": [s["year"] for s in summaries],
        "ayanamsa": "Lahiri",
        "generated_utc": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    }
    (args.out_dir / "index.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(json.dumps(summaries, indent=2))


if __name__ == "__main__":
    main()
