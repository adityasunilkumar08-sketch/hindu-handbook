use crate::i18n::{Lang, NAKSHATRAS, RAASIS};
use crate::storage::CityInfo;
use chrono::{DateTime, Datelike, Duration, LocalResult, NaiveDate, NaiveTime, TimeZone, Timelike, Utc, Weekday};
use chrono_tz::Tz;
use serde::Deserialize;
use std::collections::HashMap;

const UNIX_EPOCH_JD: f64 = 2440587.5;
const DEG_TO_RAD: f64 = std::f64::consts::PI / 180.0;
const RAD_TO_DEG: f64 = 180.0 / std::f64::consts::PI;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct YearMoments {
    pub year: i32,
    pub solar_ingresses: Vec<[i64; 2]>,
    pub tithis: Vec<[i64; 2]>,
    pub nakshatras: Vec<[i64; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TamilDateInfo {
    pub month_idx: usize, // 0 = Chithirai .. 11 = Panguni
    pub day: u32,
    pub year_idx: usize,  // 0..60 Samvatsara index
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimingSpan {
    pub start_utc: i64,
    pub end_utc: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LagnaSpan {
    pub lagnam_idx: usize,
    pub start_utc: i64,
    pub end_utc: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BirthLagnamResult {
    pub lagnam_idx: usize,
    pub deg_in_sign: f64,
    pub near_boundary: bool,
    pub dst_ambiguous: bool,
    pub asc_sidereal_deg: f64,
    pub utc_sec: i64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavagrahaLongitudes {
    pub sun_deg: f64,
    pub moon_deg: f64,
    pub mars_deg: f64,
    pub mercury_deg: f64,
    pub jupiter_deg: f64,
    pub venus_deg: f64,
    pub saturn_deg: f64,
    pub rahu_deg: f64,
    pub ketu_deg: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FullJathagamResult {
    pub lagnam: BirthLagnamResult,
    pub raasi_idx: usize,
    pub moon_deg_in_sign: f64,
    pub nakshatra_idx: usize,
    pub pada: u8,
    pub sun_rasi_idx: usize,
    pub sun_deg_in_sign: f64,
    pub tithi_idx: usize,
    pub moon_sidereal_deg: f64,
    pub sun_sidereal_deg: f64,
    pub planets: NavagrahaLongitudes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DayPanchang {
    pub date: NaiveDate,
    pub tamil: TamilDateInfo,
    pub sunrise_utc: i64,
    pub sunset_utc: i64,
    pub tithi_idx: usize,
    pub tithi_end_utc: Option<i64>,
    pub next_tithi_idx: Option<usize>,
    pub nakshatra_idx: usize,
    pub nakshatra_end_utc: Option<i64>,
    pub next_nakshatra_idx: Option<usize>,
    pub rahu: TimingSpan,
    pub yama: TimingSpan,
    pub kuligai: TimingSpan,
    pub nalla_neram: Vec<TimingSpan>,
    pub lagnas: Vec<LagnaSpan>,
    pub tags: Vec<DayTag>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayTag {
    Ekadasi,
    Pradosham,
    Amavasai,
    Pournami,
    SankataharaChaturthi,
    Karthigai,
    MasikShivaratri,
    ThaiPongal,
    MattuPongal,
    KaanumPongal,
    ThaiPoosam,
    MahaShivaratri,
    PanguniUthiram,
    TamilPuthandu,
    ChitraPournami,
    AkshayaTritiya,
    VaikasiVisakam,
    AadiPerukku,
    AadiAmavasai,
    AavaniAvittam,
    Gokulashtami,
    VinayakaChaturthi,
    MahalayaAmavasai,
    AyudhaPuja,
    Vijayadashami,
    Deepavali,
    SkandaSashti,
    KarthigaiDeepam,
    VaikuntaEkadasi,
    ArudraDarisanam,
    HanumathJayanthi,
}

impl DayTag {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (DayTag::Ekadasi, Lang::En) => "Ekadasi",
            (DayTag::Ekadasi, Lang::Ta) => "ஏகாதசி",
            (DayTag::Pradosham, Lang::En) => "Pradosham",
            (DayTag::Pradosham, Lang::Ta) => "பிரதோஷம்",
            (DayTag::Amavasai, Lang::En) => "Amavasai",
            (DayTag::Amavasai, Lang::Ta) => "அமாவாசை",
            (DayTag::Pournami, Lang::En) => "Pournami",
            (DayTag::Pournami, Lang::Ta) => "பௌர்ணமி",
            (DayTag::SankataharaChaturthi, Lang::En) => "Sankatahara Chaturthi",
            (DayTag::SankataharaChaturthi, Lang::Ta) => "சங்கடஹர சதுர்த்தி",
            (DayTag::Karthigai, Lang::En) => "Karthigai",
            (DayTag::Karthigai, Lang::Ta) => "கார்த்திகை",
            (DayTag::MasikShivaratri, Lang::En) => "Masik Shivaratri",
            (DayTag::MasikShivaratri, Lang::Ta) => "மாத சிவராத்திரி",
            (DayTag::ThaiPongal, Lang::En) => "Thai Pongal",
            (DayTag::ThaiPongal, Lang::Ta) => "தைப் பொங்கல்",
            (DayTag::MattuPongal, Lang::En) => "Mattu Pongal",
            (DayTag::MattuPongal, Lang::Ta) => "மாட்டுப் பொங்கல்",
            (DayTag::KaanumPongal, Lang::En) => "Kaanum Pongal",
            (DayTag::KaanumPongal, Lang::Ta) => "காணும் பொங்கல்",
            (DayTag::ThaiPoosam, Lang::En) => "Thai Poosam",
            (DayTag::ThaiPoosam, Lang::Ta) => "தைப்பூசம்",
            (DayTag::MahaShivaratri, Lang::En) => "Maha Shivaratri",
            (DayTag::MahaShivaratri, Lang::Ta) => "மகா சிவராத்திரி",
            (DayTag::PanguniUthiram, Lang::En) => "Panguni Uthiram",
            (DayTag::PanguniUthiram, Lang::Ta) => "பங்குனி உத்திரம்",
            (DayTag::TamilPuthandu, Lang::En) => "Tamil Puthandu",
            (DayTag::TamilPuthandu, Lang::Ta) => "தமிழ் புத்தாண்டு",
            (DayTag::ChitraPournami, Lang::En) => "Chitra Pournami",
            (DayTag::ChitraPournami, Lang::Ta) => "சித்ரா பௌர்ணமி",
            (DayTag::AkshayaTritiya, Lang::En) => "Akshaya Tritiya",
            (DayTag::AkshayaTritiya, Lang::Ta) => "அட்சய திருதியை",
            (DayTag::VaikasiVisakam, Lang::En) => "Vaikasi Visakam",
            (DayTag::VaikasiVisakam, Lang::Ta) => "வைகாசி விசாகம்",
            (DayTag::AadiPerukku, Lang::En) => "Aadi Perukku",
            (DayTag::AadiPerukku, Lang::Ta) => "ஆடிப் பெருக்கு",
            (DayTag::AadiAmavasai, Lang::En) => "Aadi Amavasai",
            (DayTag::AadiAmavasai, Lang::Ta) => "ஆடி அமாவாசை",
            (DayTag::AavaniAvittam, Lang::En) => "Aavani Avittam",
            (DayTag::AavaniAvittam, Lang::Ta) => "ஆவணி அவிட்டம்",
            (DayTag::Gokulashtami, Lang::En) => "Gokulashtami",
            (DayTag::Gokulashtami, Lang::Ta) => "கோகுலாஷ்டமி",
            (DayTag::VinayakaChaturthi, Lang::En) => "Vinayaka Chaturthi",
            (DayTag::VinayakaChaturthi, Lang::Ta) => "விநாயகர் சதுர்த்தி",
            (DayTag::MahalayaAmavasai, Lang::En) => "Mahalaya Amavasai",
            (DayTag::MahalayaAmavasai, Lang::Ta) => "மகாளய அமாவாசை",
            (DayTag::AyudhaPuja, Lang::En) => "Ayudha Puja / Saraswati Puja",
            (DayTag::AyudhaPuja, Lang::Ta) => "ஆயுத பூஜை",
            (DayTag::Vijayadashami, Lang::En) => "Vijayadashami",
            (DayTag::Vijayadashami, Lang::Ta) => "விஜயதசமி",
            (DayTag::Deepavali, Lang::En) => "Deepavali",
            (DayTag::Deepavali, Lang::Ta) => "தீபாவளி",
            (DayTag::SkandaSashti, Lang::En) => "Skanda Sashti",
            (DayTag::SkandaSashti, Lang::Ta) => "கந்த சஷ்டி",
            (DayTag::KarthigaiDeepam, Lang::En) => "Karthigai Deepam",
            (DayTag::KarthigaiDeepam, Lang::Ta) => "கார்த்திகை தீபம்",
            (DayTag::VaikuntaEkadasi, Lang::En) => "Vaikunta Ekadasi",
            (DayTag::VaikuntaEkadasi, Lang::Ta) => "வைகுண்ட ஏகாதசி",
            (DayTag::ArudraDarisanam, Lang::En) => "Arudra Darisanam",
            (DayTag::ArudraDarisanam, Lang::Ta) => "ஆருத்ரா தரிசனம்",
            (DayTag::HanumathJayanthi, Lang::En) => "Hanumath Jayanthi",
            (DayTag::HanumathJayanthi, Lang::Ta) => "அனுமன் ஜெயந்தி",
        }
    }

    pub fn is_major(self) -> bool {
        matches!(
            self,
            DayTag::Ekadasi
                | DayTag::Pradosham
                | DayTag::Amavasai
                | DayTag::Pournami
                | DayTag::ThaiPongal
                | DayTag::ThaiPoosam
                | DayTag::MahaShivaratri
                | DayTag::TamilPuthandu
                | DayTag::Gokulashtami
                | DayTag::VinayakaChaturthi
                | DayTag::Deepavali
                | DayTag::KarthigaiDeepam
                | DayTag::VaikuntaEkadasi
        )
    }
}

pub const TAMIL_MONTHS: [(&str, &str); 12] = [
    ("Chithirai", "சித்திரை"),
    ("Vaigasi", "வைகாசி"),
    ("Aani", "ஆனி"),
    ("Aadi", "ஆடி"),
    ("Aavani", "ஆவணி"),
    ("Purattasi", "புரட்டாசி"),
    ("Aippasi", "ஐப்பசி"),
    ("Karthigai", "கார்த்திகை"),
    ("Margazhi", "மார்கழி"),
    ("Thai", "தை"),
    ("Maasi", "மாசி"),
    ("Panguni", "பங்குனி"),
];

pub const SAMVATSARAS: [(&str, &str); 60] = [
    ("Prabhava", "பிரபவ"),
    ("Vibhava", "விபவ"),
    ("Shukla", "சுக்ல"),
    ("Pramoda", "பிரமோதூத"),
    ("Prajapati", "பிரஜோத்பத்தி"),
    ("Angirasa", "ஆங்கீரச"),
    ("Shrimukha", "ஸ்ரீமுக"),
    ("Bhava", "பவ"),
    ("Yuva", "யுவ"),
    ("Dhatri", "தாது"),
    ("Ishvara", "ஈஸ்வர"),
    ("Bahudhanya", "வெகுதான்ய"),
    ("Pramathi", "பிரமாதி"),
    ("Vikrama", "விக்ரம"),
    ("Vrisha", "விஷு"),
    ("Chitrabhanu", "சித்ரபானு"),
    ("Subhanu", "சுபானு"),
    ("Tarana", "தாரண"),
    ("Parthiva", "பார்த்திப"),
    ("Vyaya", "விய"),
    ("Sarvajit", "சர்வஜித்"),
    ("Sarvadhari", "சர்வதாரி"),
    ("Virodhi", "விரோதி"),
    ("Vikriti", "விக்ருதி"),
    ("Khara", "கர"),
    ("Nandana", "நந்தன"),
    ("Vijaya", "விஜய"),
    ("Jaya", "ஜய"),
    ("Manmatha", "மன்மத"),
    ("Durmukhi", "துன்முகி"),
    ("Hevilambi", "ஹேவிளம்பி"),
    ("Vilambi", "விளம்பி"),
    ("Vikari", "விகாரி"),
    ("Sharvari", "சார்வரி"),
    ("Plava", "பிலவ"),
    ("Shubhakrit", "சுபகிருது"),
    ("Shobhakrit", "சோபகிருது"),
    ("Krodhi", "குரோதி"),
    ("Vishvavasu", "விசுவாவசு"),
    ("Parabhava", "பராபவ"),
    ("Plavanga", "பிலவங்க"),
    ("Kilaka", "கீலக"),
    ("Saumya", "சௌமிய"),
    ("Sadharana", "சாதாரண"),
    ("Virodhikrit", "விரோதிகிருது"),
    ("Paridhabi", "பரிதாபி"),
    ("Pramadicha", "பிரமாதீச"),
    ("Ananda", "ஆனந்த"),
    ("Rakshasa", "ராக்ஷச"),
    ("Nala", "நள"),
    ("Pingala", "பிங்கள"),
    ("Kalayukti", "காளயுக்தி"),
    ("Siddharthi", "சித்தார்த்தி"),
    ("Raudri", "ரௌத்ரி"),
    ("Durmati", "துர்மதி"),
    ("Dundubhi", "துந்துபி"),
    ("Rudhirodgari", "ருத்ரோத்காரி"),
    ("Raktakshi", "ரக்தாக்ஷி"),
    ("Krodhana", "குரோதன"),
    ("Akshaya", "அக்ஷய"),
];

pub fn tamil_month_name(idx: usize, lang: Lang) -> &'static str {
    let pair = TAMIL_MONTHS[idx % 12];
    match lang {
        Lang::En => pair.0,
        Lang::Ta => pair.1,
    }
}

pub fn samvatsara_name(idx: usize, lang: Lang) -> &'static str {
    let pair = SAMVATSARAS[idx % 60];
    match lang {
        Lang::En => pair.0,
        Lang::Ta => pair.1,
    }
}

pub fn tithi_name(idx: usize, lang: Lang) -> String {
    const NAMES_EN: [&str; 15] = [
        "Pratipada", "Dwitiya", "Tritiya", "Chaturthi", "Panchami",
        "Sashti", "Saptami", "Ashtami", "Navami", "Dashami",
        "Ekadasi", "Dwadasi", "Trayodasi", "Chaturdasi", "Pournami",
    ];
    const NAMES_TA: [&str; 15] = [
        "பிரதமை", "துவிதியை", "திருதியை", "சதுர்த்தி", "பஞ்சமி",
        "சஷ்டி", "சப்தமி", "அஷ்டமி", "நவமி", "தசமி",
        "ஏகாதசி", "துவாதசி", "திரயோதசி", "சதுர்தசி", "பௌர்ணமி",
    ];

    if idx == 29 {
        return match lang {
            Lang::En => "Amavasai".to_string(),
            Lang::Ta => "அமாவாசை".to_string(),
        };
    }
    if idx == 14 {
        return match lang {
            Lang::En => "Pournami".to_string(),
            Lang::Ta => "பௌர்ணமி".to_string(),
        };
    }

    let is_shukla = idx < 15;
    let step = idx % 15;
    match lang {
        Lang::En => format!("{} {}", if is_shukla { "Sukla" } else { "Krishna" }, NAMES_EN[step]),
        Lang::Ta => format!("{} {}", if is_shukla { "சுக்ல" } else { "கிருஷ்ண" }, NAMES_TA[step]),
    }
}

pub fn nakshatra_name(idx: usize, lang: Lang) -> &'static str {
    let item = NAKSHATRAS[idx % 27];
    match lang {
        Lang::En => item.en,
        Lang::Ta => item.ta,
    }
}

pub fn raasi_short_name(idx: usize, lang: Lang) -> &'static str {
    RAASIS[idx % 12].short_label(lang)
}

pub fn default_city_chennai() -> CityInfo {
    CityInfo {
        name: "Chennai".to_string(),
        region: "Tamil Nadu".to_string(),
        country: "India".to_string(),
        lat: 13.0827,
        lon: 80.2707,
        tz: "Asia/Kolkata".to_string(),
    }
}

pub fn parse_tz(tz_name: &str) -> Tz {
    tz_name.parse::<Tz>().unwrap_or(chrono_tz::Asia::Kolkata)
}

pub fn today_in_tz(tz: Tz) -> NaiveDate {
    Utc::now().with_timezone(&tz).date_naive()
}

pub fn now_utc_sec() -> i64 {
    Utc::now().timestamp()
}

#[allow(dead_code)]
pub fn format_time_local(utc_sec: i64, tz: Tz) -> String {
    format_time_12h(utc_sec, tz)
}

pub fn format_time_12h(utc_sec: i64, tz: Tz) -> String {
    let dt = DateTime::<Utc>::from_timestamp(utc_sec, 0)
        .unwrap_or_else(Utc::now)
        .with_timezone(&tz);
    let h = dt.hour();
    let m = dt.minute();
    let (h12, suffix) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    format!("{}:{:02} {}", h12, m, suffix)
}

fn norm360(deg: f64) -> f64 {
    let r = deg % 360.0;
    if r < 0.0 { r + 360.0 } else { r }
}

fn unix_to_jd(utc_sec: f64) -> f64 {
    UNIX_EPOCH_JD + utc_sec / 86400.0
}

/// Approximate Delta-T (TT - UT1) in seconds for 1900..2100.
fn delta_t_sec(jd_ut: f64) -> f64 {
    let year = 2000.0 + (jd_ut - 2451545.0) / 365.25;
    if year < 2005.0 {
        let t = year - 2000.0;
        63.86 + 0.3345 * t - 0.060374 * t * t + 0.0017275 * t.powi(3)
    } else {
        let t = year - 2000.0;
        62.92 + 0.32217 * t + 0.005589 * t * t
    }
}

/// Nutation in longitude (delta_psi) and obliquity (delta_eps) in degrees, plus true obliquity.
fn nutation_and_obliquity(jd_tt: f64) -> (f64, f64, f64) {
    let t = (jd_tt - 2451545.0) / 36525.0;
    let omega = norm360(125.04452 - 1934.136261 * t) * DEG_TO_RAD;
    let l_sun = norm360(280.4665 + 36000.7698 * t) * DEG_TO_RAD;
    let l_moon = norm360(218.3165 + 481267.8813 * t) * DEG_TO_RAD;

    let dpsi_arcsec = -17.20 * omega.sin() - 1.32 * (2.0 * l_sun).sin()
        - 0.23 * (2.0 * l_moon).sin() + 0.21 * (2.0 * omega).sin();
    let deps_arcsec = 9.20 * omega.cos() + 0.57 * (2.0 * l_sun).cos()
        + 0.10 * (2.0 * l_moon).cos() - 0.09 * (2.0 * omega).cos();

    let eps0_arcsec = 84381.448 - 46.8150 * t - 0.00059 * t * t + 0.001813 * t * t * t;
    let true_eps = (eps0_arcsec + deps_arcsec) / 3600.0;
    (dpsi_arcsec / 3600.0, deps_arcsec / 3600.0, true_eps)
}

/// Lahiri (Chitra Paksha) true ayanamsa matching Swiss Ephemeris SIDM_LAHIRI within ~1 arcsecond.
pub fn lahiri_ayanamsa_deg(jd_ut: f64) -> f64 {
    let jd_tt = jd_ut + delta_t_sec(jd_ut) / 86400.0;
    let t = (jd_tt - 2451545.0) / 36525.0;
    // Swiss Ephemeris SIDM_LAHIRI mean value at J2000 (23.8570923 deg) + IAU 1976 general precession
    let mean_ayan = 23.8570923 + (5029.0966 * t + 1.11113 * t * t - 0.000006 * t * t * t) / 3600.0;
    let (dpsi, _, _) = nutation_and_obliquity(jd_tt);
    mean_ayan + dpsi
}

/// Apparent sidereal ascendant (Lagnam) in degrees [0, 360) for UTC unix seconds, lat, lon.
pub fn sidereal_ascendant_deg(utc_sec: i64, lat_deg: f64, lon_deg: f64) -> f64 {
    let jd_ut = unix_to_jd(utc_sec as f64);
    let jd_tt = jd_ut + delta_t_sec(jd_ut) / 86400.0;
    let t_ut = (jd_ut - 2451545.0) / 36525.0;

    let gmst = norm360(
        280.46061837
            + 360.98564736629 * (jd_ut - 2451545.0)
            + 0.000387933 * t_ut * t_ut
            - t_ut * t_ut * t_ut / 38710000.0,
    );
    let (dpsi, _, eps_deg) = nutation_and_obliquity(jd_tt);
    let gast = norm360(gmst + dpsi * (eps_deg * DEG_TO_RAD).cos());
    let ramc = norm360(gast + lon_deg) * DEG_TO_RAD;
    let eps = eps_deg * DEG_TO_RAD;
    let phi = lat_deg * DEG_TO_RAD;

    let y = ramc.cos();
    let x = -(eps.sin() * phi.tan() + eps.cos() * ramc.sin());
    let trop_asc = norm360(y.atan2(x) * RAD_TO_DEG);
    norm360(trop_asc - lahiri_ayanamsa_deg(jd_ut))
}

fn solar_ra_dec_eqtime(jd_tt: f64) -> (f64, f64, f64) {
    let t = (jd_tt - 2451545.0) / 36525.0;
    let l0 = norm360(280.46646 + 36000.76983 * t + 0.0003032 * t * t);
    let m = norm360(357.52911 + 35999.05029 * t - 0.0001537 * t * t) * DEG_TO_RAD;
    let e = 0.016708634 - 0.000042037 * t - 0.0000001267 * t * t;
    let c = (1.914602 - 0.004817 * t - 0.000014 * t * t) * m.sin()
        + (0.019993 - 0.000101 * t) * (2.0 * m).sin()
        + 0.000289 * (3.0 * m).sin();
    let true_lon = l0 + c;
    let omega = norm360(125.04 - 1934.136 * t) * DEG_TO_RAD;
    let app_lon = (true_lon - 0.00569 - 0.00478 * omega.sin()) * DEG_TO_RAD;
    let (_, _, eps_deg) = nutation_and_obliquity(jd_tt);
    let eps = eps_deg * DEG_TO_RAD;

    let sin_dec = eps.sin() * app_lon.sin();
    let dec = sin_dec.asin();
    let y = (eps / 2.0).tan().powi(2);
    let l0_rad = l0 * DEG_TO_RAD;
    let eq_time_min = 4.0
        * RAD_TO_DEG
        * (y * (2.0 * l0_rad).sin()
            - 2.0 * e * m.sin()
            + 4.0 * e * y * m.sin() * (2.0 * l0_rad).cos()
            - 0.5 * y * y * (4.0 * l0_rad).sin()
            - 1.25 * e * e * (2.0 * m).sin());

    (app_lon, dec, eq_time_min)
}

/// Compute exact sunrise and sunset UTC unix seconds for the given civil date in `tz`.
pub fn calc_sunrise_sunset_utc(date: NaiveDate, lat_deg: f64, lon_deg: f64, tz: Tz) -> (i64, i64) {
    let noon_local = date.and_hms_opt(12, 0, 0).unwrap();
    let noon_utc_approx = match tz.from_local_datetime(&noon_local) {
        LocalResult::Single(dt) => dt.with_timezone(&Utc).timestamp(),
        LocalResult::Ambiguous(dt, _) => dt.with_timezone(&Utc).timestamp(),
        LocalResult::None => (date.and_hms_opt(12, 0, 0).unwrap().and_utc().timestamp())
            - (lon_deg / 15.0 * 3600.0).round() as i64,
    };

    // Approximate solar noon UTC for this calendar day near local longitude
    let approx_solar_noon_utc = {
        let local_mid = date.and_hms_opt(0, 0, 0).unwrap();
        let day_start_utc = match tz.from_local_datetime(&local_mid) {
            LocalResult::Single(dt) => dt.with_timezone(&Utc).timestamp(),
            LocalResult::Ambiguous(dt, _) => dt.with_timezone(&Utc).timestamp(),
            LocalResult::None => noon_utc_approx - 43200,
        };
        let mut candidate = day_start_utc + (43200.0 - lon_deg * 240.0).round() as i64;
        // Keep solar noon close to local civil noon
        while candidate - noon_utc_approx > 43200 {
            candidate -= 86400;
        }
        while noon_utc_approx - candidate > 43200 {
            candidate += 86400;
        }
        candidate as f64
    };

    let solve = |is_rise: bool| -> i64 {
        let mut t = approx_solar_noon_utc + if is_rise { -21600.0 } else { 21600.0 };
        for _ in 0..4 {
            let jd = unix_to_jd(t);
            let (_, dec, eq_time_min) = solar_ra_dec_eqtime(jd + delta_t_sec(jd) / 86400.0);
            let zen = 90.833333 * DEG_TO_RAD; // upper limb + atmospheric refraction
            let phi = lat_deg * DEG_TO_RAD;
            let cos_ha = (zen.cos() / (phi.cos() * dec.cos())) - phi.tan() * dec.tan();
            let ha_deg = cos_ha.clamp(-1.0, 1.0).acos() * RAD_TO_DEG;
            let offset_min = if is_rise {
                720.0 - 4.0 * (lon_deg + ha_deg) - eq_time_min
            } else {
                720.0 - 4.0 * (lon_deg - ha_deg) - eq_time_min
            };
            // Solar day zero UTC
            let base_day_utc = ((approx_solar_noon_utc / 86400.0).floor()) * 86400.0;
            let mut next_t = base_day_utc + offset_min * 60.0;
            while next_t - approx_solar_noon_utc > 43200.0 {
                next_t -= 86400.0;
            }
            while approx_solar_noon_utc - next_t > 43200.0 {
                next_t += 86400.0;
            }
            t = next_t;
        }
        t.round() as i64
    };

    (solve(true), solve(false))
}

fn find_state_at(events: &[[i64; 2]], utc_sec: i64, modulus: usize) -> Option<(usize, Option<i64>, Option<usize>)> {
    if events.is_empty() {
        return None;
    }
    let idx = events.partition_point(|e| e[0] <= utc_sec);
    if idx == 0 {
        let first = events[0];
        let prev_val = (first[1] as usize + modulus - 1) % modulus;
        return Some((prev_val, Some(first[0]), Some(first[1] as usize)));
    }
    let current = events[idx - 1];
    let next_ev = events.get(idx).copied();
    Some((
        current[1] as usize,
        next_ev.map(|n| n[0]),
        next_ev.map(|n| n[1] as usize),
    ))
}

fn local_date_of(utc_sec: i64, tz: Tz) -> NaiveDate {
    DateTime::<Utc>::from_timestamp(utc_sec, 0)
        .unwrap_or_else(Utc::now)
        .with_timezone(&tz)
        .date_naive()
}

fn build_month_starts(city: &CityInfo, tz: Tz, moments: &YearMoments) -> Vec<(NaiveDate, usize)> {
    let mut month_starts: Vec<(NaiveDate, usize)> = Vec::with_capacity(moments.solar_ingresses.len());
    for &[ing_utc, rasi] in &moments.solar_ingresses {
        let ing_date = local_date_of(ing_utc, tz);
        let (_, sunset) = calc_sunrise_sunset_utc(ing_date, city.lat, city.lon, tz);
        let start_date = if ing_utc <= sunset {
            ing_date
        } else {
            ing_date + Duration::days(1)
        };
        month_starts.push((start_date, rasi as usize));
    }
    month_starts.sort_by_key(|m| m.0);
    month_starts
}

fn compute_tamil_date_with_starts(
    date: NaiveDate,
    month_starts: &[(NaiveDate, usize)],
) -> TamilDateInfo {
    let active_idx = month_starts.partition_point(|m| m.0 <= date);
    let (start_date, month_idx) = if active_idx > 0 {
        month_starts[active_idx - 1]
    } else if !month_starts.is_empty() {
        let first = month_starts[0];
        let prev_m = (first.1 + 11) % 12;
        (first.0 - Duration::days(30), prev_m)
    } else {
        (date, 0)
    };

    let day = (date - start_date).num_days().max(0) as u32 + 1;

    // Tamil 60-year Samvatsara cycles on Chithirai 1 (month_idx == 0)
    // 1987-88 = Prabhava (0), 2026-27 = Parabhava (39)
    let mut tamil_greg_year = date.year();
    if month_idx >= 9 && date.month() <= 4 {
        // Thai, Maasi, Panguni belong to the Tamil year that began the prior April
        tamil_greg_year -= 1;
    } else if date.month() == 4 && month_idx == 11 {
        tamil_greg_year -= 1;
    }
    let year_idx = ((tamil_greg_year - 1987).rem_euclid(60)) as usize;

    TamilDateInfo {
        month_idx,
        day,
        year_idx,
    }
}

/// Tamil solar date using Drik Sankranti sunset rule:
/// if Sun enters rasi before local sunset, Day 1 begins on that civil date; else next day.
#[allow(dead_code)]
pub fn compute_tamil_date(
    date: NaiveDate,
    city: &CityInfo,
    tz: Tz,
    moments: &YearMoments,
) -> TamilDateInfo {
    let month_starts = build_month_starts(city, tz, moments);
    compute_tamil_date_with_starts(date, &month_starts)
}

/// Compute all Lagnam rising spans overlapping the chosen civil date in `tz`.
pub fn calc_daily_lagnas(date: NaiveDate, lat: f64, lon: f64, tz: Tz) -> Vec<LagnaSpan> {
    let day_start = match tz.from_local_datetime(&date.and_hms_opt(0, 0, 0).unwrap()) {
        LocalResult::Single(dt) => dt.with_timezone(&Utc).timestamp(),
        LocalResult::Ambiguous(dt, _) => dt.with_timezone(&Utc).timestamp(),
        LocalResult::None => (date.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp())
            - (lon / 15.0 * 3600.0).round() as i64,
    };
    let day_end = match tz.from_local_datetime(&(date + Duration::days(1)).and_hms_opt(0, 0, 0).unwrap()) {
        LocalResult::Single(dt) => dt.with_timezone(&Utc).timestamp(),
        LocalResult::Ambiguous(_, dt) => dt.with_timezone(&Utc).timestamp(),
        LocalResult::None => day_start + 86400,
    };

    let sign_of = |t: i64| -> usize { (sidereal_ascendant_deg(t, lat, lon) / 30.0).floor() as usize % 12 };

    let mut crossings: Vec<(i64, usize)> = Vec::new();
    let step = 600_i64; // 10 min
    let mut t = day_start;
    let mut prev = sign_of(t);
    while t < day_end {
        let t_next = (t + step).min(day_end);
        let next = sign_of(t_next);
        if next != prev {
            // Bisect transition
            let mut lo = t;
            let mut hi = t_next;
            while hi - lo > 2 {
                let mid = (lo + hi) / 2;
                if sign_of(mid) == prev {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            crossings.push((hi, next));
            prev = next;
        }
        t = t_next;
    }

    let mut spans = Vec::new();
    let mut cur_start = day_start;
    let mut cur_sign = sign_of(day_start);
    for (cross_t, next_sign) in crossings {
        spans.push(LagnaSpan {
            lagnam_idx: cur_sign,
            start_utc: cur_start,
            end_utc: cross_t,
        });
        cur_start = cross_t;
        cur_sign = next_sign;
    }
    spans.push(LagnaSpan {
        lagnam_idx: cur_sign,
        start_utc: cur_start,
        end_utc: day_end,
    });
    spans
}

fn part_span(sunrise: i64, sunset: i64, part_1_to_8: i64) -> TimingSpan {
    let dur = (sunset - sunrise) as f64 / 8.0;
    let start_utc = sunrise + ((part_1_to_8 - 1) as f64 * dur).round() as i64;
    let end_utc = sunrise + (part_1_to_8 as f64 * dur).round() as i64;
    TimingSpan { start_utc, end_utc }
}

/// Traditional Tamil Nalla Neram windows anchored within [sunrise, sunset].
fn calc_nalla_neram(date: NaiveDate, sunrise: i64, sunset: i64, tz: Tz) -> Vec<TimingSpan> {
    // Morning and afternoon offsets (minutes after sunrise) matching Tamil calendar conventions
    let (m_off, e_off): (i64, i64) = match date.weekday() {
        Weekday::Sun => (90, 525),
        Weekday::Mon => (15, 600),
        Weekday::Tue => (90, 600),
        Weekday::Wed => (180, 600),
        Weekday::Thu => (270, 525),
        Weekday::Fri => (180, 600),
        Weekday::Sat => (90, 600),
    };

    let _ = tz;
    let dur = 3600_i64; // 60 minutes
    let mut out = Vec::new();
    for off_min in [m_off, e_off] {
        let s = (sunrise + off_min * 60).max(sunrise);
        let e = (s + dur).min(sunset);
        if e - s >= 1200 {
            out.push(TimingSpan { start_utc: s, end_utc: e });
        }
    }
    out
}

fn compute_day_tags(
    tamil: TamilDateInfo,
    tithi_sunrise: usize,
    tithi_sunset: usize,
    tithi_nishita: usize,
    tithi_arunodaya: usize,
    next_tithi_arunodaya: usize,
    nak_sunrise: usize,
    tithi_spans_day: &[usize],
    nak_spans_day: &[usize],
) -> Vec<DayTag> {
    let mut tags = Vec::new();

    if tithi_sunrise == 10 || tithi_sunrise == 25 {
        if tamil.month_idx == 8 && tithi_sunrise == 10 {
            tags.push(DayTag::VaikuntaEkadasi);
        } else {
            tags.push(DayTag::Ekadasi);
        }
    }
    if tithi_sunset == 12 || tithi_sunset == 27 {
        tags.push(DayTag::Pradosham);
    }
    if tithi_sunrise == 29 {
        match tamil.month_idx {
            3 => tags.push(DayTag::AadiAmavasai),
            5 => tags.push(DayTag::MahalayaAmavasai),
            _ => tags.push(DayTag::Amavasai),
        }
    }
    if tithi_sunrise == 14 || tithi_sunset == 14 {
        if tamil.month_idx != 0
            && !(tamil.month_idx == 7 && nak_spans_day.contains(&2))
            && !(tamil.month_idx == 9 && nak_spans_day.contains(&7))
            && !(tamil.month_idx == 11 && nak_spans_day.contains(&11))
        {
            tags.push(DayTag::Pournami);
        }
    }
    if tithi_sunset == 18 {
        tags.push(DayTag::SankataharaChaturthi);
    }
    if nak_sunrise == 2 && tamil.month_idx != 7 {
        tags.push(DayTag::Karthigai);
    }
    if tithi_nishita == 28 {
        if tamil.month_idx == 10 {
            tags.push(DayTag::MahaShivaratri);
        } else {
            tags.push(DayTag::MasikShivaratri);
        }
    }

    // Tamil month + solar/lunar festivals
    match tamil.month_idx {
        0 => {
            if tamil.day == 1 {
                tags.push(DayTag::TamilPuthandu);
            }
            if tithi_sunrise == 2 {
                tags.push(DayTag::AkshayaTritiya);
            }
            if tithi_sunrise == 14 || tithi_sunset == 14 {
                tags.push(DayTag::ChitraPournami);
            }
        }
        1 => {
            if nak_sunrise == 15 && (tithi_sunrise == 14 || tithi_sunset == 14 || tithi_sunrise == 13) {
                tags.push(DayTag::VaikasiVisakam);
            }
        }
        3 => {
            if tamil.day == 18 {
                tags.push(DayTag::AadiPerukku);
            }
        }
        4 => {
            if (tithi_sunrise == 14 || tithi_sunset == 14) && nak_spans_day.contains(&21) {
                tags.push(DayTag::AavaniAvittam);
            }
            if (tithi_nishita == 22 || tithi_sunrise == 22) && nak_spans_day.contains(&3) {
                tags.push(DayTag::Gokulashtami);
            }
            if tithi_sunrise == 3 || tithi_spans_day.contains(&3) && tithi_sunset == 3 {
                tags.push(DayTag::VinayakaChaturthi);
            }
        }
        5 => {
            if tithi_sunrise == 3 && !tags.contains(&DayTag::VinayakaChaturthi) && tamil.day <= 10 {
                tags.push(DayTag::VinayakaChaturthi);
            }
            if tithi_sunrise == 8 || tithi_sunset == 8 && tamil.day >= 15 {
                tags.push(DayTag::AyudhaPuja);
            }
            if tithi_sunrise == 9 && tamil.day >= 16 {
                tags.push(DayTag::Vijayadashami);
            }
        }
        6 => {
            if tithi_sunrise == 8 && tamil.day <= 12 && !tags.contains(&DayTag::AyudhaPuja) {
                tags.push(DayTag::AyudhaPuja);
            }
            if tithi_sunrise == 9 && tamil.day <= 13 && !tags.contains(&DayTag::Vijayadashami) {
                tags.push(DayTag::Vijayadashami);
            }
            if tithi_arunodaya == 28 || (tithi_spans_day.contains(&28) && next_tithi_arunodaya != 28) {
                tags.push(DayTag::Deepavali);
            }
            if tithi_sunrise == 5 || tithi_sunset == 5 {
                if tamil.day >= 12 {
                    tags.push(DayTag::SkandaSashti);
                }
            }
        }
        7 => {
            if (tithi_sunset == 14 || tithi_sunrise == 14) && nak_spans_day.contains(&2) {
                tags.push(DayTag::KarthigaiDeepam);
            }
        }
        8 => {
            if (tithi_sunrise == 14 || tithi_sunset == 14) && nak_spans_day.contains(&5) {
                tags.push(DayTag::ArudraDarisanam);
            }
            if (tithi_sunrise == 29 || tithi_sunset == 29) && nak_spans_day.contains(&18) {
                tags.push(DayTag::HanumathJayanthi);
            }
        }
        9 => {
            if tamil.day == 1 {
                tags.push(DayTag::ThaiPongal);
            } else if tamil.day == 2 {
                tags.push(DayTag::MattuPongal);
            } else if tamil.day == 3 {
                tags.push(DayTag::KaanumPongal);
            }
            if (tithi_sunrise == 14 || tithi_sunset == 14) && nak_spans_day.contains(&7) {
                tags.push(DayTag::ThaiPoosam);
            }
        }
        11 => {
            if (tithi_sunrise == 14 || tithi_sunset == 14) && nak_spans_day.contains(&11) {
                tags.push(DayTag::PanguniUthiram);
            }
        }
        _ => {}
    }

    tags
}

fn compute_day_core(
    date: NaiveDate,
    city: &CityInfo,
    tz: Tz,
    moments: &YearMoments,
    month_starts: &[(NaiveDate, usize)],
    include_lagnas: bool,
) -> DayPanchang {
    let (sunrise_utc, sunset_utc) = calc_sunrise_sunset_utc(date, city.lat, city.lon, tz);
    let tamil = compute_tamil_date_with_starts(date, month_starts);

    let (tithi_idx, tithi_end_utc, next_tithi_idx) =
        find_state_at(&moments.tithis, sunrise_utc, 30).unwrap_or((0, None, None));
    let (nakshatra_idx, nakshatra_end_utc, next_nakshatra_idx) =
        find_state_at(&moments.nakshatras, sunrise_utc, 27).unwrap_or((0, None, None));

    let tithi_sunset = find_state_at(&moments.tithis, sunset_utc, 30).map(|x| x.0).unwrap_or(tithi_idx);
    let (next_sunrise, _) = calc_sunrise_sunset_utc(date + Duration::days(1), city.lat, city.lon, tz);
    let nishita_utc = (sunset_utc + next_sunrise) / 2;
    let arunodaya_utc = sunrise_utc - 96 * 60;

    let tithi_nishita = find_state_at(&moments.tithis, nishita_utc, 30).map(|x| x.0).unwrap_or(tithi_idx);
    let tithi_arunodaya = find_state_at(&moments.tithis, arunodaya_utc, 30).map(|x| x.0).unwrap_or(tithi_idx);
    let next_arunodaya_utc = next_sunrise - 96 * 60;
    let next_tithi_arunodaya = find_state_at(&moments.tithis, next_arunodaya_utc, 30).map(|x| x.0).unwrap_or(tithi_idx);

    let mut tithi_spans_day = vec![tithi_idx];
    if let Some(nt) = next_tithi_idx {
        if tithi_end_utc.map(|e| e < next_sunrise).unwrap_or(false) {
            tithi_spans_day.push(nt);
        }
    }
    let mut nak_spans_day = vec![nakshatra_idx];
    if let Some(nn) = next_nakshatra_idx {
        if nakshatra_end_utc.map(|e| e < next_sunrise).unwrap_or(false) {
            nak_spans_day.push(nn);
        }
    }

    let (rahu_p, yama_p, kuli_p) = match date.weekday() {
        Weekday::Sun => (8, 5, 7),
        Weekday::Mon => (2, 4, 6),
        Weekday::Tue => (7, 3, 5),
        Weekday::Wed => (5, 2, 4),
        Weekday::Thu => (6, 1, 3),
        Weekday::Fri => (4, 7, 2),
        Weekday::Sat => (3, 6, 1),
    };

    let rahu = part_span(sunrise_utc, sunset_utc, rahu_p);
    let yama = part_span(sunrise_utc, sunset_utc, yama_p);
    let kuligai = part_span(sunrise_utc, sunset_utc, kuli_p);
    let nalla_neram = calc_nalla_neram(date, sunrise_utc, sunset_utc, tz);
    let lagnas = if include_lagnas {
        calc_daily_lagnas(date, city.lat, city.lon, tz)
    } else {
        Vec::new()
    };
    let tags = compute_day_tags(
        tamil,
        tithi_idx,
        tithi_sunset,
        tithi_nishita,
        tithi_arunodaya,
        next_tithi_arunodaya,
        nakshatra_idx,
        &tithi_spans_day,
        &nak_spans_day,
    );

    DayPanchang {
        date,
        tamil,
        sunrise_utc,
        sunset_utc,
        tithi_idx,
        tithi_end_utc,
        next_tithi_idx,
        nakshatra_idx,
        nakshatra_end_utc,
        next_nakshatra_idx,
        rahu,
        yama,
        kuligai,
        nalla_neram,
        lagnas,
        tags,
    }
}

pub fn compute_day_panchang(date: NaiveDate, city: &CityInfo, moments: &YearMoments) -> DayPanchang {
    let tz = parse_tz(&city.tz);
    let month_starts = build_month_starts(city, tz, moments);
    compute_day_core(date, city, tz, moments, &month_starts, true)
}

/// Fast single-day summary without Lagna interval root-finding (used for Home milestone scans).
pub fn compute_day_summary(date: NaiveDate, city: &CityInfo, moments: &YearMoments) -> DayPanchang {
    let tz = parse_tz(&city.tz);
    let month_starts = build_month_starts(city, tz, moments);
    compute_day_core(date, city, tz, moments, &month_starts, false)
}

/// Fast month batch for Calendar Month View: computes solar ingresses once and omits heavy 24h Lagna intervals.
pub fn compute_month_days(year: i32, month: u32, city: &CityInfo, moments: &YearMoments) -> Vec<DayPanchang> {
    let tz = parse_tz(&city.tz);
    let month_starts = build_month_starts(city, tz, moments);
    (1..=31)
        .filter_map(|d| NaiveDate::from_ymd_opt(year, month, d))
        .map(|d| compute_day_core(d, city, tz, moments, &month_starts, false))
        .collect()
}

/// Calculate Lagnam (Ascendant) from exact birth date, time, and city using historical TZ rules.
/// Returns Err("missing_time" | "invalid_dst_time") if time is missing or nonexistent in DST gap.
pub fn calculate_birth_lagnam(
    date: NaiveDate,
    time_opt: Option<NaiveTime>,
    city: &CityInfo,
) -> Result<BirthLagnamResult, &'static str> {
    let time = time_opt.ok_or("missing_time")?;
    let tz = parse_tz(&city.tz);
    let local_dt = date.and_time(time);

    let (utc_sec, dst_ambiguous) = match tz.from_local_datetime(&local_dt) {
        LocalResult::Single(dt) => (dt.with_timezone(&Utc).timestamp(), false),
        LocalResult::Ambiguous(early, _late) => (early.with_timezone(&Utc).timestamp(), true),
        LocalResult::None => return Err("invalid_dst_time"),
    };

    let asc = sidereal_ascendant_deg(utc_sec, city.lat, city.lon);
    let lagnam_idx = (asc / 30.0).floor() as usize % 12;
    let deg_in_sign = asc % 30.0;
    let near_boundary = deg_in_sign < 1.5 || deg_in_sign > 28.5;

    Ok(BirthLagnamResult {
        lagnam_idx,
        deg_in_sign,
        near_boundary,
        dst_ambiguous,
        asc_sidereal_deg: asc,
        utc_sec,
    })
}

/// Apparent sidereal Sun longitude (Lahiri) in degrees [0, 360).
pub fn sidereal_sun_deg(utc_sec: i64) -> f64 {
    let jd_ut = unix_to_jd(utc_sec as f64);
    let jd_tt = jd_ut + delta_t_sec(jd_ut) / 86400.0;
    let (app_lon_rad, _, _) = solar_ra_dec_eqtime(jd_tt);
    norm360(app_lon_rad * RAD_TO_DEG - lahiri_ayanamsa_deg(jd_ut))
}

/// Apparent sidereal Moon longitude (Lahiri) in degrees [0, 360) using Meeus Ch. 47 periodic terms.
pub fn sidereal_moon_deg(utc_sec: i64) -> f64 {
    let jd_ut = unix_to_jd(utc_sec as f64);
    let jd_tt = jd_ut + delta_t_sec(jd_ut) / 86400.0;
    let t = (jd_tt - 2451545.0) / 36525.0;
    let t2 = t * t;
    let t3 = t2 * t;
    let t4 = t3 * t;

    let lp = norm360(218.3164477 + 481267.88123421 * t - 0.0015786 * t2 + t3 / 538841.0 - t4 / 65194000.0);
    let d = norm360(297.8501921 + 445267.1114034 * t - 0.0018819 * t2 + t3 / 545868.0 - t4 / 113065000.0) * DEG_TO_RAD;
    let m = norm360(357.5291092 + 35999.0502909 * t - 0.0001536 * t2 + t3 / 24490000.0) * DEG_TO_RAD;
    let mp = norm360(134.9633964 + 477198.8675055 * t + 0.0087414 * t2 + t3 / 69699.0 - t4 / 14712000.0) * DEG_TO_RAD;
    let f = norm360(93.2720950 + 483202.0175233 * t - 0.0036539 * t2 - t3 / 3526000.0 + t4 / 863310000.0) * DEG_TO_RAD;
    let a1 = norm360(119.75 + 131.849 * t) * DEG_TO_RAD;
    let a2 = norm360(53.09 + 479264.290 * t) * DEG_TO_RAD;
    let e = 1.0 - 0.002516 * t - 0.0000074 * t2;
    let e2 = e * e;

    let terms: [(f64, f64, f64, f64, i32); 30] = [
        (0.0, 0.0, 1.0, 0.0, 6288774),
        (2.0, 0.0, -1.0, 0.0, 1274027),
        (2.0, 0.0, 0.0, 0.0, 658314),
        (0.0, 0.0, 2.0, 0.0, 213618),
        (0.0, 1.0, 0.0, 0.0, -185116),
        (0.0, 0.0, 0.0, 2.0, -114332),
        (2.0, 0.0, -2.0, 0.0, 58793),
        (2.0, -1.0, -1.0, 0.0, 57066),
        (2.0, 0.0, 1.0, 0.0, 53322),
        (2.0, -1.0, 0.0, 0.0, 45758),
        (0.0, 1.0, -1.0, 0.0, -40923),
        (1.0, 0.0, 0.0, 0.0, -34720),
        (0.0, 1.0, 1.0, 0.0, -30383),
        (2.0, 0.0, 0.0, -2.0, 15327),
        (0.0, 0.0, 1.0, 2.0, -12528),
        (0.0, 0.0, 1.0, -2.0, 10980),
        (4.0, 0.0, -1.0, 0.0, 10675),
        (0.0, 0.0, 3.0, 0.0, 10034),
        (4.0, 0.0, -2.0, 0.0, 8548),
        (2.0, 1.0, -1.0, 0.0, -7888),
        (2.0, 1.0, 0.0, 0.0, -6766),
        (1.0, 0.0, -1.0, 0.0, -5163),
        (1.0, 1.0, 0.0, 0.0, 4987),
        (2.0, -1.0, 1.0, 0.0, 4036),
        (2.0, 0.0, 2.0, 0.0, 3994),
        (4.0, 0.0, 0.0, 0.0, 3861),
        (2.0, 0.0, -3.0, 0.0, 3665),
        (0.0, 1.0, -2.0, 0.0, -2689),
        (2.0, 0.0, -1.0, 2.0, -2602),
        (2.0, -1.0, -2.0, 0.0, 2390),
    ];

    let mut sum_l = 0.0_f64;
    for (cd, cm, cmp, cf, coeff) in terms {
        let mut amp = coeff as f64;
        let abs_m = cm.abs() as i32;
        if abs_m == 1 {
            amp *= e;
        } else if abs_m == 2 {
            amp *= e2;
        }
        sum_l += amp * (cd * d + cm * m + cmp * mp + cf * f).sin();
    }
    sum_l += 3958.0 * a1.sin() + 1962.0 * ((lp * DEG_TO_RAD) - f).sin() + 318.0 * a2.sin();

    let (dpsi, _, _) = nutation_and_obliquity(jd_tt);
    let moon_trop = norm360(lp + sum_l / 1_000_000.0 + dpsi);
    norm360(moon_trop - lahiri_ayanamsa_deg(jd_ut))
}

/// NASA JPL Standish (1800–2050 AD) Table 1 J2000 ecliptic Keplerian elements.
fn jpl_helio_xyz(elems: [f64; 12], t_centuries: f64) -> (f64, f64, f64) {
    let a = elems[0] + elems[1] * t_centuries;
    let e = elems[2] + elems[3] * t_centuries;
    let inc = (elems[4] + elems[5] * t_centuries) * DEG_TO_RAD;
    let lon_l = norm360(elems[6] + elems[7] * t_centuries);
    let w_bar = norm360(elems[8] + elems[9] * t_centuries);
    let node_deg = norm360(elems[10] + elems[11] * t_centuries);
    let omega = (w_bar - node_deg) * DEG_TO_RAD;
    let node = node_deg * DEG_TO_RAD;

    let mut mean_anom = (lon_l - w_bar) % 360.0;
    if mean_anom > 180.0 {
        mean_anom -= 360.0;
    } else if mean_anom < -180.0 {
        mean_anom += 360.0;
    }
    let m_rad = mean_anom * DEG_TO_RAD;
    let mut e_anom = m_rad;
    for _ in 0..8 {
        let delta_m = m_rad - (e_anom - e * e_anom.sin());
        e_anom += delta_m / (1.0 - e * e_anom.cos());
    }

    let x_orb = a * (e_anom.cos() - e);
    let y_orb = a * (1.0 - e * e).sqrt() * e_anom.sin();

    let (sw, cw) = omega.sin_cos();
    let (so, co) = node.sin_cos();
    let (si, ci) = inc.sin_cos();

    let x = (cw * co - sw * so * ci) * x_orb + (-sw * co - cw * so * ci) * y_orb;
    let y = (cw * so + sw * co * ci) * x_orb + (-sw * so + cw * co * ci) * y_orb;
    let z = (sw * si) * x_orb + (cw * si) * y_orb;
    (x, y, z)
}

/// Apparent Lahiri sidereal longitudes [0, 360) for all 9 Navagrahas at `utc_sec`.
pub fn planets_sidereal_deg(utc_sec: i64) -> NavagrahaLongitudes {
    const LAHIRI_J2000: f64 = 23.8570923;
    const MERC: [f64; 12] = [0.38709927, 0.00000037, 0.20563593, 0.00001906, 7.00497902, -0.00594749, 252.25032350, 149472.67411175, 77.45779628, 0.16047689, 48.33076593, -0.12534081];
    const VEN: [f64; 12]  = [0.72333566, 0.00000390, 0.00677672, -0.00004107, 3.39467605, -0.00078890, 181.97909950, 58517.81538729, 131.60246718, 0.00268329, 76.67984255, -0.27769418];
    const EAR: [f64; 12]  = [1.00000261, 0.00000562, 0.01671123, -0.00004392, -0.00001531, -0.01294668, 100.46457166, 35999.37244981, 102.93768193, 0.32327364, 0.0, 0.0];
    const MARS: [f64; 12] = [1.52371034, 0.00001847, 0.09339410, 0.00007882, 1.84969142, -0.00813131, -4.55343205, 19140.30268499, -23.94362959, 0.44441088, 49.55953891, -0.29257343];
    const JUP: [f64; 12]  = [5.20288700, -0.00011607, 0.04838624, -0.00013253, 1.30439695, -0.00183714, 34.39644051, 3034.74612775, 14.72847983, 0.21252668, 100.47390909, 0.20469106];
    const SAT: [f64; 12]  = [9.53667594, -0.00125060, 0.05386179, -0.00050991, 2.48599187, 0.00193609, 49.95424423, 1222.49362201, 92.59887831, -0.41897216, 113.66242448, -0.28867794];

    let jd_ut = unix_to_jd(utc_sec as f64);
    let jd_tt = jd_ut + delta_t_sec(jd_ut) / 86400.0;
    let t_ut = (jd_ut - 2451545.0) / 36525.0;
    let t_tt = (jd_tt - 2451545.0) / 36525.0;

    let (xe, ye, _) = jpl_helio_xyz(EAR, t_tt);
    let geocentric_sid = |elems: [f64; 12]| -> f64 {
        let (xp, yp, _) = jpl_helio_xyz(elems, t_tt);
        let lon_j2000 = (yp - ye).atan2(xp - xe) * RAD_TO_DEG;
        norm360(lon_j2000 - LAHIRI_J2000)
    };

    // Mean Lunar Node (Rahu) minus mean Lahiri ayanamsa (same reference as Swiss Ephemeris MEAN_NODE + SIDM_LAHIRI)
    let rahu_trop = 125.0445550 - 1934.1361849 * t_ut + 0.0020762 * t_ut * t_ut;
    let ayan_mean = LAHIRI_J2000 + (5029.0966 * t_ut + 1.11113 * t_ut * t_ut) / 3600.0;
    let rahu_deg = norm360(rahu_trop - ayan_mean);
    let ketu_deg = norm360(rahu_deg + 180.0);

    NavagrahaLongitudes {
        sun_deg: sidereal_sun_deg(utc_sec),
        moon_deg: sidereal_moon_deg(utc_sec),
        mars_deg: geocentric_sid(MARS),
        mercury_deg: geocentric_sid(MERC),
        jupiter_deg: geocentric_sid(JUP),
        venus_deg: geocentric_sid(VEN),
        saturn_deg: geocentric_sid(SAT),
        rahu_deg,
        ketu_deg,
    }
}

/// Calculate full Vedic Jathagam coordinates (Lagnam, Janma Raasi, Nakshatra + Pada, Sun Rasi, Tithi, Navagrahas) on device.
pub fn calculate_full_jathagam(
    date: NaiveDate,
    time_opt: Option<NaiveTime>,
    city: &CityInfo,
) -> Result<FullJathagamResult, &'static str> {
    let lagnam = calculate_birth_lagnam(date, time_opt, city)?;
    let planets = planets_sidereal_deg(lagnam.utc_sec);
    let moon_sid = planets.moon_deg;
    let sun_sid = planets.sun_deg;

    let raasi_idx = (moon_sid / 30.0).floor() as usize % 12;
    let moon_deg_in_sign = moon_sid % 30.0;
    let nak_span = 360.0 / 27.0;
    let nakshatra_idx = (moon_sid / nak_span).floor() as usize % 27;
    let pada = (((moon_sid % nak_span) / (nak_span / 4.0)).floor() as u8).min(3) + 1;

    let sun_rasi_idx = (sun_sid / 30.0).floor() as usize % 12;
    let sun_deg_in_sign = sun_sid % 30.0;
    let tithi_idx = (norm360(moon_sid - sun_sid) / 12.0).floor() as usize % 30;

    Ok(FullJathagamResult {
        lagnam,
        raasi_idx,
        moon_deg_in_sign,
        nakshatra_idx,
        pada,
        sun_rasi_idx,
        sun_deg_in_sign,
        tithi_idx,
        moon_sidereal_deg: moon_sid,
        sun_sidereal_deg: sun_sid,
        planets,
    })
}

pub fn drik_panchang_url(date: NaiveDate) -> String {
    format!(
        "https://www.drikpanchang.com/tamil/tamil-calendar.html?date={:02}/{:02}/{}",
        date.day(),
        date.month(),
        date.year()
    )
}

/// Lazy-load a year's UTC moments JSON over HTTP (served from cache offline once fetched).
pub async fn fetch_year_moments(year: i32) -> Result<YearMoments, String> {
    let url = format!("./assets/data/panchang/moments_{}.json", year);
    let resp = gloo_net::http::Request::get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP {} for {}", resp.status(), url));
    }
    resp.json::<YearMoments>().await.map_err(|e| e.to_string())
}

pub type MomentsCache = HashMap<i32, YearMoments>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_lahiri_ascendant_matches_swiss_ephemeris() {
        let cases = [
            // (utc_sec, lat, lon, swe_asc_deg, swe_ayan_deg)
            (516416400_i64, 13.0827, 80.2707, 40.1902, 23.66662),
            (467793000_i64, 37.5407, -77.4360, 129.3740, 23.64510),
            (1798246740_i64, 13.0827, 80.2707, 249.2528, 24.23404),
            (1805037600_i64, 37.5407, -77.4360, 50.2593, 24.23704),
            (1825585200_i64, 50.1109, 8.6821, 254.3178, 24.24614),
        ];
        for (utc, lat, lon, swe_asc, swe_ayan) in cases {
            let ayan = lahiri_ayanamsa_deg(unix_to_jd(utc as f64));
            let asc = sidereal_ascendant_deg(utc, lat, lon);
            assert!(
                (ayan - swe_ayan).abs() < 0.01,
                "ayanamsa mismatch at {}: rust={} swe={}",
                utc,
                ayan,
                swe_ayan
            );
            let diff = ((asc - swe_asc + 540.0) % 360.0) - 180.0;
            assert!(
                diff.abs() < 0.05,
                "ascendant mismatch at {}: rust={} swe={} diff={}",
                utc,
                asc,
                swe_asc,
                diff
            );
        }
    }

    #[test]
    fn rust_sunrise_sunset_matches_swiss_ephemeris_including_dst() {
        // Chennai 2026-12-26
        let (r1, s1) = calc_sunrise_sunset_utc(
            NaiveDate::from_ymd_opt(2026, 12, 26).unwrap(),
            13.0827,
            80.2707,
            chrono_tz::Asia::Kolkata,
        );
        assert!((r1 - 1798246699).abs() < 90, "Chennai rise diff {}s", r1 - 1798246699);
        assert!((s1 - 1798287623).abs() < 90, "Chennai set diff {}s", s1 - 1798287623);

        // Richmond 2027-03-14 (US DST Spring Forward)
        let (r2, s2) = calc_sunrise_sunset_utc(
            NaiveDate::from_ymd_opt(2027, 3, 14).unwrap(),
            37.5407,
            -77.4360,
            chrono_tz::America::New_York,
        );
        assert!((r2 - 1805023339).abs() < 90, "Richmond rise diff {}s", r2 - 1805023339);
        assert!((s2 - 1805066169).abs() < 90, "Richmond set diff {}s", s2 - 1805066169);

        // Frankfurt 2027-11-07
        let (r3, s3) = calc_sunrise_sunset_utc(
            NaiveDate::from_ymd_opt(2027, 11, 7).unwrap(),
            50.1109,
            8.6821,
            chrono_tz::Europe::Berlin,
        );
        assert!((r3 - 1825568661).abs() < 90, "Frankfurt rise diff {}s", r3 - 1825568661);
        assert!((s3 - 1825602773).abs() < 90, "Frankfurt set diff {}s", s3 - 1825602773);
    }

    #[test]
    fn birth_lagnam_never_guesses_without_time_and_detects_boundary() {
        let city = default_city_chennai();
        let d = NaiveDate::from_ymd_opt(1986, 5, 14).unwrap();
        assert_eq!(calculate_birth_lagnam(d, None, &city), Err("missing_time"));

        let res = calculate_birth_lagnam(d, NaiveTime::from_hms_opt(6, 30, 0), &city).unwrap();
        assert_eq!(res.lagnam_idx, 1); // Rishabam (40.19 deg)
        assert!(!res.near_boundary);

        // DST skipped hour in New York (2027-03-14 02:30 local does not exist)
        let richmond = CityInfo {
            name: "Richmond".into(),
            region: "Virginia".into(),
            country: "USA".into(),
            lat: 37.5407,
            lon: -77.4360,
            tz: "America/New_York".into(),
        };
        let dst_gap = calculate_birth_lagnam(
            NaiveDate::from_ymd_opt(2027, 3, 14).unwrap(),
            NaiveTime::from_hms_opt(2, 30, 0),
            &richmond,
        );
        assert_eq!(dst_gap, Err("invalid_dst_time"));
    }

    #[test]
    fn daily_lagnas_cover_full_24h_cycle() {
        let spans = calc_daily_lagnas(
            NaiveDate::from_ymd_opt(2026, 12, 26).unwrap(),
            13.0827,
            80.2707,
            chrono_tz::Asia::Kolkata,
        );
        assert!(spans.len() >= 12 && spans.len() <= 14);
        assert_eq!(spans.last().unwrap().end_utc - spans.first().unwrap().start_utc, 86400);
    }

    #[test]
    fn generate_22_date_verification_report() {
        let m2026: YearMoments = serde_json::from_str(include_str!("../assets/data/panchang/moments_2026.json")).unwrap();
        let m2027: YearMoments = serde_json::from_str(include_str!("../assets/data/panchang/moments_2027.json")).unwrap();
        let m2028: YearMoments = serde_json::from_str(include_str!("../assets/data/panchang/moments_2028.json")).unwrap();

        let chennai = default_city_chennai();
        let richmond = CityInfo {
            name: "Richmond".into(),
            region: "Virginia".into(),
            country: "USA".into(),
            lat: 37.5407,
            lon: -77.4360,
            tz: "America/New_York".into(),
        };
        let frankfurt = CityInfo {
            name: "Frankfurt".into(),
            region: "Hesse".into(),
            country: "Germany".into(),
            lat: 50.1109,
            lon: 8.6821,
            tz: "Europe/Berlin".into(),
        };

        let sample_dates = [
            // 2026
            (2026, 1, 14, &chennai, "Thai Pongal / Makara Sankranti"),
            (2026, 2, 15, &chennai, "Maha Shivaratri"),
            (2026, 3, 8, &richmond, "US DST Spring Forward"),
            (2026, 4, 14, &chennai, "Tamil Puthandu"),
            (2026, 5, 1, &chennai, "Chitra Pournami"),
            (2026, 8, 26, &chennai, "Aavani / Pradosham/Onam check"),
            (2026, 9, 4, &chennai, "Gokulashtami check"),
            (2026, 9, 14, &chennai, "Vinayaka Chaturthi"),
            (2026, 10, 20, &chennai, "Vijayadashami"),
            (2026, 11, 1, &richmond, "US DST Fall Back"),
            (2026, 11, 7, &richmond, "Tamil Deepavali (US EDT)"),
            (2026, 11, 8, &chennai, "Deepavali (Chennai)"),
            (2026, 11, 8, &richmond, "Amavasai (Richmond)"),
            (2026, 11, 24, &chennai, "Karthigai Deepam"),
            (2026, 12, 20, &chennai, "Vaikunta Ekadasi"),
            (2026, 12, 26, &chennai, "Current Date (Chennai)"),
            (2026, 12, 26, &richmond, "Current Date (Richmond)"),
            // 2027
            (2027, 1, 15, &chennai, "Thai Pongal 2027"),
            (2027, 3, 14, &richmond, "US DST Spring Forward 2027"),
            (2027, 3, 28, &frankfurt, "EU DST Spring Forward 2027"),
            (2027, 4, 14, &chennai, "Tamil Puthandu 2027"),
            (2027, 10, 28, &chennai, "Tamil Deepavali 2027"),
            (2027, 10, 29, &chennai, "Amavasai / North Deepavali 2027"),
            // 2028
            (2028, 1, 15, &chennai, "Thai Pongal 2028"),
        ];

        for (y, m, d, city, note) in sample_dates {
            let date = NaiveDate::from_ymd_opt(y, m, d).unwrap();
            let mom = match y {
                2026 => &m2026,
                2027 => &m2027,
                _ => &m2028,
            };
            let dp = compute_day_panchang(date, city, mom);
            let tz = parse_tz(&city.tz);
            let tags_str = dp
                .tags
                .iter()
                .map(|t| t.label(Lang::En))
                .collect::<Vec<_>>()
                .join(", ");
            let sunrise_lagna = dp
                .lagnas
                .iter()
                .find(|l| dp.sunrise_utc >= l.start_utc && dp.sunrise_utc < l.end_utc)
                .map(|l| {
                    format!(
                        "{} ({}–{})",
                        raasi_short_name(l.lagnam_idx, Lang::En),
                        format_time_12h(l.start_utc, tz),
                        format_time_12h(l.end_utc, tz)
                    )
                })
                .unwrap_or_default();
            println!(
                "VERIFY | {} | {} ({}) | Tamil: {} {} ({}) | Rise: {} Set: {} | Tithi: {} | Nak: {} | SunriseLagna: {} | Tags: [{}]",
                date,
                city.name,
                note,
                tamil_month_name(dp.tamil.month_idx, Lang::En),
                dp.tamil.day,
                samvatsara_name(dp.tamil.year_idx, Lang::En),
                format_time_12h(dp.sunrise_utc, tz),
                format_time_12h(dp.sunset_utc, tz),
                tithi_name(dp.tithi_idx, Lang::En),
                nakshatra_name(dp.nakshatra_idx, Lang::En),
                sunrise_lagna,
                tags_str
            );
            if y == 2026 && m == 12 && d == 26 {
                let lag_list = dp
                    .lagnas
                    .iter()
                    .map(|l| format!("{}: {}–{}", raasi_short_name(l.lagnam_idx, Lang::En), format_time_12h(l.start_utc, tz), format_time_12h(l.end_utc, tz)))
                    .collect::<Vec<_>>()
                    .join(" | ");
                println!("LAGNAS {} | {}", city.name, lag_list);
            }
        }
    }

    #[test]
    fn fast_month_batch_matches_single_day_panchang() {
        let m2026: YearMoments = serde_json::from_str(include_str!("../assets/data/panchang/moments_2026.json")).unwrap();
        let chennai = default_city_chennai();
        let batch = compute_month_days(2026, 12, &chennai, &m2026);
        assert_eq!(batch.len(), 31);
        for d in [1, 16, 20, 26, 31] {
            let item = &batch[d - 1];
            let full = compute_day_panchang(item.date, &chennai, &m2026);
            assert_eq!(item.tamil, full.tamil);
            assert_eq!(item.tithi_idx, full.tithi_idx);
            assert_eq!(item.nakshatra_idx, full.nakshatra_idx);
            assert_eq!(item.tags, full.tags);
            assert!(item.lagnas.is_empty());
        }
    }

    #[test]
    fn time_formatting_uses_12h_standard_not_military() {
        let tz = parse_tz("America/New_York");
        let mid_utc = NaiveDate::from_ymd_opt(2026, 12, 26)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let midnight = tz.from_local_datetime(&mid_utc).unwrap().with_timezone(&Utc).timestamp();
        let noon = midnight + 12 * 3600;
        let evening = midnight + 17 * 3600 + 45 * 60;
        assert_eq!(format_time_12h(midnight, tz), "12:00 AM");
        assert_eq!(format_time_12h(noon, tz), "12:00 PM");
        assert_eq!(format_time_12h(evening, tz), "5:45 PM");
        assert_eq!(format_time_local(evening, tz), "5:45 PM");
    }

    #[test]
    fn sidereal_moon_and_sun_match_swiss_ephemeris_moments() {
        let m2026: YearMoments =
            serde_json::from_str(include_str!("../assets/data/panchang/moments_2026.json")).unwrap();
        // Verify solar ingress moment (Chithirai 0° Mesha) matches within 0.05 deg
        let &[mesha_utc, mesha_idx] = m2026.solar_ingresses.iter().find(|x| x[1] == 0).unwrap();
        assert_eq!(mesha_idx, 0);
        let sun_at_ing = sidereal_sun_deg(mesha_utc);
        let diff_sun = sun_at_ing.min(360.0 - sun_at_ing);
        assert!(diff_sun < 0.05, "Sun sidereal at Mesha ingress = {sun_at_ing}");

        // Verify lunar nakshatra transition matches within 0.15 deg (~16 min) of 360/27 boundaries
        let &[nak_utc, nak_idx] = &m2026.nakshatras[5];
        let target_deg = nak_idx as f64 * (360.0 / 27.0);
        let moon_deg = sidereal_moon_deg(nak_utc);
        let diff_moon = (moon_deg - target_deg).abs();
        let wrap_diff = diff_moon.min(360.0 - diff_moon);
        assert!(wrap_diff < 0.15, "Moon={moon_deg}, target={target_deg}");

        // Verify calculate_full_jathagam requires birth time and returns complete values when provided
        let chennai = default_city_chennai();
        let d = NaiveDate::from_ymd_opt(2026, 4, 14).unwrap();
        assert_eq!(calculate_full_jathagam(d, None, &chennai), Err("missing_time"));
        let res = calculate_full_jathagam(d, Some(NaiveTime::from_hms_opt(10, 30, 0).unwrap()), &chennai).unwrap();
        assert_eq!(res.sun_rasi_idx, 0); // Mesha
        assert!((1..=4).contains(&res.pada));
    }

    #[test]
    fn navagraha_signs_and_degrees_match_swiss_ephemeris() {
        // Reference Lahiri sidereal longitudes computed directly via pyswisseph 2.10.03
        let cases: [(i32, u32, u32, u32, u32, [f64; 9]); 5] = [
            // (Y, M, D, H, Min, [Sun, Moon, Mars, Merc, Jup, Ven, Sat, Rahu, Ketu])
            (1985, 6, 15, 4, 30, [60.3718, 23.2623, 70.1725, 69.5360, 293.1458, 14.6462, 209.0756, 22.7506, 202.7506]),
            (1992, 3, 21, 8, 15, [337.2168, 191.3708, 301.0219, 346.3423, 133.2794, 315.3160, 291.2130, 251.7990, 71.7990]),
            (2000, 1, 1, 12, 0, [256.5157, 199.4706, 304.1101, 248.0361, 1.3998, 217.7126, 16.5424, 101.1874, 281.1874]),
            (2010, 11, 5, 21, 30, [199.3477, 195.2272, 222.1962, 211.3166, 329.7641, 187.0132, 168.0163, 251.2651, 71.2651]),
            (2026, 12, 27, 18, 0, [251.7526, 123.2505, 135.0502, 248.8954, 122.4354, 205.0748, 343.9503, 298.8320, 118.8320]),
        ];

        for (y, m, d, hh, mm, expected) in cases {
            let utc_sec = chrono::TimeZone::from_utc_datetime(
                &Utc,
                &NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(hh, mm, 0).unwrap(),
            )
            .timestamp();
            let got = planets_sidereal_deg(utc_sec);
            let actual = [
                got.sun_deg,
                got.moon_deg,
                got.mars_deg,
                got.mercury_deg,
                got.jupiter_deg,
                got.venus_deg,
                got.saturn_deg,
                got.rahu_deg,
                got.ketu_deg,
            ];
            for (idx, (&a, &e)) in actual.iter().zip(expected.iter()).enumerate() {
                let diff = (a - e).abs().min(360.0 - (a - e).abs());
                assert!(diff < 0.35, "Date {y}-{m}-{d} planet #{idx}: got {a}, expected {e}, diff {diff}");
                assert_eq!((a / 30.0).floor() as usize, (e / 30.0).floor() as usize, "Sign mismatch on planet #{idx}");
            }
        }
    }
}
