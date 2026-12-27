# Hindu Handbook — இந்து கையேடு

A calm, offline-first Tamil Hindu daily devotional PWA built with Rust, Leptos (CSR), WebAssembly, and Trunk.

## Features

- **Step 4 — Prayers (`Prayers`, `108 Japa`, `Bhajan Player`)**:
  - Offline **Mantras & Slokas** (`assets/data/prayers.json`): Gayatri Mantra, Lingashtakam Stotram, Hanuman Chalisa, Ganesha Pancharatnam, Vinayagar Agaval, Kanda Sashti Kavacham, and Thiruppavai with Tamil script and toggleable IAST / Simple English-letter transliteration.
  - Persistent **108 Japa Counter** with preset & custom mantra selection, mala progress ring turning turmeric on completion at 108, optional soft WebAudio chime + vibration, and completed-round tracking.
  - **Bhajan Player** (`assets/data/bhajans.json`): Direct Wikimedia Commons open-licensed audio stream (`Gayatri Mantra`) + official `youtube-nocookie.com` embeds for M.S. Subbulakshmi, S.P. Balasubrahmanyam, and Soolamangalam Sisters (audio never downloaded).
- **Step 1 — Shell & Design**:
  - Centered liquid-glass **Hindu Handbook** / **இந்து கையேடு** intro, personalized handwriting welcome, offline city autofill (`assets/data/cities.json`), 2-tap Home profile bar, Signature Day Band, Settings drawer, and centralized Tamil/English UI (`src/i18n.rs`).
- **Step 2 — Tamil Calendar & Lagnam**:
  - **Month & Day View (2026–2029)**: Tamil calendar months (`Chithirai`–`Panguni`), 60-year Samvatsara, Sunrise/Sunset, Tithi, Nakshatra, Rahu Kalam, Yamagandam, Kuligai, Nalla Neram, Ekadasi, Pradosham, Amavasai, Pournami, major Tamil festivals, and **Open in Drik Panchang** link.
  - **Lagnam Support**: Direct jathagam picker OR **Calculate from birth details** (historical time zones via `chrono-tz` + Lahiri ayanamsa, boundary warning within `1.5°`, never guesses without birth time, stays on device), plus daily **Udaya Lagna rising intervals** in the Day View.
  - **Split Architecture**: `scripts/generate_moments.py` + `.github/workflows/extend-panchang.yml` precompute location-independent UTC tithi, nakshatra, and solar ingress timestamps into `assets/data/panchang/moments_YYYY.json`; Rust computes local sunrise, sunset, Lagna intervals, Tamil dates, and festivals offline on the device.

## Development & Build
```bash
# Regenerate 4 rolling years of astronomical UTC moments
uv run --with pyswisseph python scripts/generate_moments.py

# Build production static bundle in dist/
trunk build --release
```

## Licensing Notes
- **Typography**: Self-hosted `Mukta Malar`, `Gentium Book Plus`, and `Pacifico` under the SIL Open Font License 1.1 (see `SOURCES.md`).
- **Astronomical Data**: Location-independent UTC moments are generated offline using **Swiss Ephemeris** (`pyswisseph`, Lahiri ayanamsa, Drik method). Swiss Ephemeris is dual-licensed under **AGPLv3** and a commercial license by Astrodienst AG; the static web bundle ships only the precomputed JSON moment tables (`assets/data/panchang/`), with the generator script in `scripts/generate_moments.py`.
