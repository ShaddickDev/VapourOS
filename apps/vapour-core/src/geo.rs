use serde::{Deserialize, Serialize};
use std::process::Command;

/// Internet-detected regional defaults (locale, XKB layout, console keymap, timezone).
/// Falls back cleanly to a safe default when offline or behind a restrictive firewall.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AutoRegion {
    pub country_code: String,
    pub locale: String,
    pub xkb_layout: String,
    pub keymap: String,
    pub timezone: String,
    pub source: String,
}

impl Default for AutoRegion {
    fn default() -> Self {
        Self {
            country_code: "GB".into(),
            locale: "en_GB.UTF-8".into(),
            xkb_layout: "gb".into(),
            keymap: "uk".into(),
            timezone: "Europe/London".into(),
            source: "fallback".into(),
        }
    }
}

/// Maps an ISO 3166-1 alpha-2 country code to `(POSIX locale, XKB layout, console keymap, IANA tz)`.
pub fn map_country_code(code: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    match code.trim().to_ascii_uppercase().as_str() {
        "GB" | "UK" => ("en_GB.UTF-8", "gb", "uk", "Europe/London"),
        "US" => ("en_US.UTF-8", "us", "us", "America/New_York"),
        "CA" => ("en_CA.UTF-8", "ca", "ca", "America/Toronto"),
        "AU" => ("en_AU.UTF-8", "au", "us", "Australia/Sydney"),
        "NZ" => ("en_NZ.UTF-8", "nz", "us", "Pacific/Auckland"),
        "IE" => ("en_IE.UTF-8", "ie", "ie", "Europe/Dublin"),
        "DE" => ("de_DE.UTF-8", "de", "de-latin1", "Europe/Berlin"),
        "AT" => ("de_AT.UTF-8", "at", "de-latin1", "Europe/Vienna"),
        "CH" => ("de_CH.UTF-8", "ch", "sg", "Europe/Zurich"),
        "FR" => ("fr_FR.UTF-8", "fr", "fr-latin1", "Europe/Paris"),
        "BE" => ("fr_BE.UTF-8", "be", "be-latin1", "Europe/Brussels"),
        "ES" => ("es_ES.UTF-8", "es", "es", "Europe/Madrid"),
        "IT" => ("it_IT.UTF-8", "it", "it", "Europe/Rome"),
        "PT" => ("pt_PT.UTF-8", "pt", "pt-latin1", "Europe/Lisbon"),
        "BR" => ("pt_BR.UTF-8", "br", "br-abnt2", "America/Sao_Paulo"),
        "NL" => ("nl_NL.UTF-8", "nl", "nl", "Europe/Amsterdam"),
        "PL" => ("pl_PL.UTF-8", "pl", "pl", "Europe/Warsaw"),
        "CZ" => ("cs_CZ.UTF-8", "cz", "cz-qwertz", "Europe/Prague"),
        "SE" => ("sv_SE.UTF-8", "se", "sv-latin1", "Europe/Stockholm"),
        "DK" => ("da_DK.UTF-8", "dk", "dk-latin1", "Europe/Copenhagen"),
        "NO" => ("nb_NO.UTF-8", "no", "no-latin1", "Europe/Oslo"),
        "FI" => ("fi_FI.UTF-8", "fi", "fi", "Europe/Helsinki"),
        "HU" => ("hu_HU.UTF-8", "hu", "hu", "Europe/Budapest"),
        "RO" => ("ro_RO.UTF-8", "ro", "ro", "Europe/Bucharest"),
        "GR" => ("el_GR.UTF-8", "gr", "gr", "Europe/Athens"),
        "TR" => ("tr_TR.UTF-8", "tr", "trq", "Europe/Istanbul"),
        "RU" => ("ru_RU.UTF-8", "ru", "ru", "Europe/Moscow"),
        "UA" => ("uk_UA.UTF-8", "ua", "ua", "Europe/Kyiv"),
        "IL" => ("he_IL.UTF-8", "il", "il", "Asia/Jerusalem"),
        "IN" => ("en_IN.UTF-8", "in", "us", "Asia/Kolkata"),
        "JP" => ("ja_JP.UTF-8", "jp", "jp106", "Asia/Tokyo"),
        "KR" => ("ko_KR.UTF-8", "kr", "us", "Asia/Seoul"),
        "CN" => ("zh_CN.UTF-8", "cn", "us", "Asia/Shanghai"),
        "VN" => ("vi_VN.UTF-8", "vn", "us", "Asia/Ho_Chi_Minh"),
        "ID" => ("id_ID.UTF-8", "id", "us", "Asia/Jakarta"),
        "TH" => ("th_TH.UTF-8", "th", "us", "Asia/Bangkok"),
        _ => ("en_GB.UTF-8", "gb", "uk", "UTC"),
    }
}

/// Extracts a flat JSON string field value (e.g. `"country_code": "GB"`) without extra deps.
fn json_str_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let pos = json.find(&needle)?;
    let after_key = &json[pos + needle.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let rest = &after_colon[1..];
    let end = rest.find('"')?;
    let val = rest[..end].trim();
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

pub fn parse_geo_json(json: &str, source: &str) -> Option<AutoRegion> {
    let cc = json_str_field(json, "country_code")
        .or_else(|| json_str_field(json, "country"))
        .map(|s| s.to_ascii_uppercase())?;
    if cc.len() != 2 || !cc.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let (locale, xkb_layout, keymap, default_tz) = map_country_code(&cc);
    let tz = json_str_field(json, "timezone")
        .filter(|t| {
            t.contains('/')
                && !t.contains("..")
                && t.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'-' | b'+'))
        })
        .unwrap_or_else(|| default_tz.to_string());
    Some(AutoRegion {
        country_code: cc,
        locale: locale.into(),
        xkb_layout: xkb_layout.into(),
        keymap: keymap.into(),
        timezone: tz,
        source: source.into(),
    })
}

fn fetch_url(url: &str) -> Option<String> {
    let out = Command::new("curl")
        .args(["-fsSL", "--max-time", "3", url])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

/// Detects region from HTTPS IP geolocation (Arch `curl` TLS), falling back offline safely.
pub fn detect_region_online() -> AutoRegion {
    for (label, url) in [
        ("ipapi.co", "https://ipapi.co/json/"),
        ("ipinfo.io", "https://ipinfo.io/json"),
    ] {
        if let Some(body) = fetch_url(url) {
            if let Some(region) = parse_geo_json(&body, label) {
                return region;
            }
        }
    }
    AutoRegion::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ipapi_and_ipinfo_json() {
        let ipapi = r#"{"country_code": "GB", "timezone": "Europe/London"}"#;
        let r1 = parse_geo_json(ipapi, "ipapi.co").unwrap();
        assert_eq!(r1.country_code, "GB");
        assert_eq!(r1.locale, "en_GB.UTF-8");
        assert_eq!(r1.xkb_layout, "gb");
        assert_eq!(r1.keymap, "uk");
        assert_eq!(r1.timezone, "Europe/London");

        let ipinfo = r#"{"country":"DE","timezone":"Europe/Berlin"}"#;
        let r2 = parse_geo_json(ipinfo, "ipinfo.io").unwrap();
        assert_eq!(r2.locale, "de_DE.UTF-8");
        assert_eq!(r2.keymap, "de-latin1");
    }

    #[test]
    fn maps_major_countries_and_rejects_bad_codes() {
        assert_eq!(map_country_code("JP").0, "ja_JP.UTF-8");
        assert_eq!(map_country_code("US").2, "us");
        assert!(parse_geo_json(r#"{"country": "INVALID"}"#, "test").is_none());
    }
}
