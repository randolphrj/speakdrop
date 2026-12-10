pub fn detect_region() -> &'static str {
    let tz = iana_time_zone::get_timezone().unwrap_or_default();
    region_from_timezone(&tz)
}

fn region_from_timezone(tz: &str) -> &'static str {
    if tz.starts_with("America/")
        || tz.starts_with("US/")
        || tz.starts_with("Canada/")
        || tz.starts_with("Mexico/")
    {
        "us-west"
    } else {
        "eu-west"
    }
}

pub const US_WEST: &str = "us-west";
pub const EU_WEST: &str = "eu-west";
/// Region preference value meaning "pick from the time zone, with fallback".
pub const AUTO: &str = "auto";

/// Region to try first for a preference ("auto", "us-west" or "eu-west").
pub fn preferred_region(preference: &str, detected: &'static str) -> &'static str {
    match preference {
        US_WEST => US_WEST,
        EU_WEST => EU_WEST,
        _ => detected,
    }
}

/// The other Gladia live region, used when the first one is unavailable.
pub fn fallback_region(region: &str) -> &'static str {
    if region == US_WEST {
        EU_WEST
    } else {
        US_WEST
    }
}

/// Whether a session error means the region itself is down (HTTP 502/503/504
/// from Gladia when creating the session or opening its WebSocket), as opposed
/// to a problem a retry elsewhere wouldn't fix, such as a bad API key.
pub fn is_region_outage(error: &str) -> bool {
    ["502 Bad Gateway", "503 Service Unavailable", "504 Gateway Timeout"]
        .iter()
        .any(|status| error.contains(status))
}

#[cfg(test)]
mod tests {
    use super::region_from_timezone;
    use super::{fallback_region, is_region_outage, preferred_region};

    #[test]
    fn preference_overrides_detection_and_auto_uses_it() {
        assert_eq!(preferred_region("auto", "us-west"), "us-west");
        assert_eq!(preferred_region("auto", "eu-west"), "eu-west");
        assert_eq!(preferred_region("eu-west", "us-west"), "eu-west");
        assert_eq!(preferred_region("us-west", "eu-west"), "us-west");
        assert_eq!(preferred_region("bogus", "us-west"), "us-west");
    }

    #[test]
    fn fallback_is_the_other_region() {
        assert_eq!(fallback_region("us-west"), "eu-west");
        assert_eq!(fallback_region("eu-west"), "us-west");
    }

    #[test]
    fn recognises_gladia_outage_errors_only() {
        // Exactly what the 2026-12-10 US West outage produced.
        assert!(is_region_outage(
            "WebSocket error: HTTP error: 503 Service Unavailable"
        ));
        assert!(is_region_outage(
            "WebSocket error: Failed to create session: 503 Service Unavailable"
        ));
        assert!(is_region_outage("Failed to create session: 502 Bad Gateway"));
        assert!(!is_region_outage(
            "WebSocket error: Failed to create session: 401 Unauthorized"
        ));
        assert!(!is_region_outage("HTTP error: error sending request"));
    }

    // --- Americas → us-west ---

    #[test]
    fn america_new_york() {
        assert_eq!(region_from_timezone("America/New_York"), "us-west");
    }

    #[test]
    fn america_los_angeles() {
        assert_eq!(region_from_timezone("America/Los_Angeles"), "us-west");
    }

    #[test]
    fn america_chicago() {
        assert_eq!(region_from_timezone("America/Chicago"), "us-west");
    }

    #[test]
    fn america_denver() {
        assert_eq!(region_from_timezone("America/Denver"), "us-west");
    }

    #[test]
    fn america_toronto() {
        assert_eq!(region_from_timezone("America/Toronto"), "us-west");
    }

    #[test]
    fn america_vancouver() {
        assert_eq!(region_from_timezone("America/Vancouver"), "us-west");
    }

    #[test]
    fn america_mexico_city() {
        assert_eq!(region_from_timezone("America/Mexico_City"), "us-west");
    }

    #[test]
    fn america_sao_paulo() {
        assert_eq!(region_from_timezone("America/Sao_Paulo"), "us-west");
    }

    #[test]
    fn america_bogota() {
        assert_eq!(region_from_timezone("America/Bogota"), "us-west");
    }

    #[test]
    fn us_pacific() {
        assert_eq!(region_from_timezone("US/Pacific"), "us-west");
    }

    #[test]
    fn us_eastern() {
        assert_eq!(region_from_timezone("US/Eastern"), "us-west");
    }

    #[test]
    fn us_central() {
        assert_eq!(region_from_timezone("US/Central"), "us-west");
    }

    #[test]
    fn canada_eastern() {
        assert_eq!(region_from_timezone("Canada/Eastern"), "us-west");
    }

    #[test]
    fn canada_pacific() {
        assert_eq!(region_from_timezone("Canada/Pacific"), "us-west");
    }

    #[test]
    fn mexico_general() {
        assert_eq!(region_from_timezone("Mexico/General"), "us-west");
    }

    // --- Europe → eu-west ---

    #[test]
    fn europe_paris() {
        assert_eq!(region_from_timezone("Europe/Paris"), "eu-west");
    }

    #[test]
    fn europe_london() {
        assert_eq!(region_from_timezone("Europe/London"), "eu-west");
    }

    #[test]
    fn europe_berlin() {
        assert_eq!(region_from_timezone("Europe/Berlin"), "eu-west");
    }

    #[test]
    fn europe_amsterdam() {
        assert_eq!(region_from_timezone("Europe/Amsterdam"), "eu-west");
    }

    #[test]
    fn europe_warsaw() {
        assert_eq!(region_from_timezone("Europe/Warsaw"), "eu-west");
    }

    #[test]
    fn europe_kiev() {
        assert_eq!(region_from_timezone("Europe/Kiev"), "eu-west");
    }

    // --- Asia → eu-west ---

    #[test]
    fn asia_tokyo() {
        assert_eq!(region_from_timezone("Asia/Tokyo"), "eu-west");
    }

    #[test]
    fn asia_kolkata() {
        assert_eq!(region_from_timezone("Asia/Kolkata"), "eu-west");
    }

    #[test]
    fn asia_dubai() {
        assert_eq!(region_from_timezone("Asia/Dubai"), "eu-west");
    }

    #[test]
    fn asia_singapore() {
        assert_eq!(region_from_timezone("Asia/Singapore"), "eu-west");
    }

    // --- Africa → eu-west ---

    #[test]
    fn africa_lagos() {
        assert_eq!(region_from_timezone("Africa/Lagos"), "eu-west");
    }

    #[test]
    fn africa_johannesburg() {
        assert_eq!(region_from_timezone("Africa/Johannesburg"), "eu-west");
    }

    // --- Pacific → eu-west ---

    #[test]
    fn pacific_auckland() {
        assert_eq!(region_from_timezone("Pacific/Auckland"), "eu-west");
    }

    #[test]
    fn pacific_sydney() {
        assert_eq!(region_from_timezone("Australia/Sydney"), "eu-west");
    }

    // --- Edge cases ---

    #[test]
    fn empty_string_defaults_to_eu_west() {
        assert_eq!(region_from_timezone(""), "eu-west");
    }

    #[test]
    fn unknown_timezone_defaults_to_eu_west() {
        assert_eq!(region_from_timezone("Unknown/Timezone"), "eu-west");
    }

    #[test]
    fn utc_defaults_to_eu_west() {
        assert_eq!(region_from_timezone("UTC"), "eu-west");
    }

    #[test]
    fn prefix_only_no_slash_is_not_matched() {
        // "America" without a trailing "/" must not match "America/"
        assert_eq!(region_from_timezone("America"), "eu-west");
    }
}
