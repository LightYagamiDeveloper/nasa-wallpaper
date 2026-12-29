use crate::WallpaperResult;
use colored::Colorize;
use jiff::civil::Date;
use std::fmt;

/// Width (in pixels) requested from the image CDN when `--low` is used.
pub(crate) const LOW_RES_WIDTH: u32 = 1024;
/// APOD Basic JSON endpoint
pub(crate) const APOD_API_URL: &str = "https://science.nasa.gov/wp-json/wp/v2/apod-basic";

#[derive(Debug, Deserialize)]
pub(crate) struct Apod {
    pub(crate) date: String,
    pub(crate) title: String,
    pub(crate) media_type: String,
    /// May contain HTML markup.
    #[serde(default)]
    pub(crate) explanation: String,
    /// May contain HTML markup.
    #[serde(default)]
    pub(crate) copyright: Option<String>,
    /// URL of the APOD post page (not an image).
    pub(crate) url: String,
    /// Full-size image URL, when available.
    #[serde(default)]
    pub(crate) hdurl: Option<String>,
}

impl Apod {
    /// Returns the image URL to use as wallpaper, if the APOD has one.
    ///
    /// When `low` is `true`, a reduced-size version is requested (see [`low_res_url`]).
    pub(crate) fn image_url(&self, low: bool) -> Option<String> {
        let hdurl = self.hdurl.as_deref().filter(|u| !u.is_empty())?;
        if low {
            Some(low_res_url(hdurl))
        } else {
            Some(hdurl.to_owned())
        }
    }
}

impl fmt::Display for Apod {
    /// Formats an [`Apod`] instance for terminal output.
    ///
    /// This is the text shown by `println!("{apod}")`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Title: {}\nDate: {}\nExplanation: {}\nCopyright: {}\nLink: {}",
            html_to_text(&self.title).bold().italic(),
            self.date.italic(),
            html_to_text(&self.explanation),
            html_to_text(self.copyright.as_deref().unwrap_or("")),
            self.url
        )
    }
}

/// Parses a user-supplied APOD date in `YYYY-MM-DD` format.
///
/// Month and day may be written without zero padding (e.g. `2026-9-3`).
pub(crate) fn parse_apod_date(date: &str) -> Result<Date, String> {
    let s = date.trim();
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 {
        return Err(format!("invalid date format: {s}"));
    }
    let y: i16 = parts[0].parse().map_err(|_| format!("invalid year: {s}"))?;
    let m: i8 = parts[1]
        .parse()
        .map_err(|_| format!("invalid month: {s}"))?;
    let d: i8 = parts[2].parse().map_err(|_| format!("invalid day: {s}"))?;
    Date::new(y, m, d).map_err(|e| e.to_string())
}

/// Returns the legacy APOD date code (`YYMMDD`) used by the APOD API routes.
pub(crate) fn apod_date_code(date: Date) -> String {
    format!(
        "{:02}{:02}{:02}",
        date.year() % 100,
        date.month(),
        date.day()
    )
}

/// Converts an HTML fragment from the APOD API into plain terminal text.
///
/// Removes a leading `Explanation:` label, turns `<br>` into line breaks,
/// strips every other tag and decodes common HTML entities.
pub(crate) fn html_to_text(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        text.push_str(&rest[..start]);
        match rest[start..].find('>') {
            Some(end) => {
                let tag = rest[start + 1..start + end].trim().to_ascii_lowercase();
                let name = tag.trim_start_matches('/').split([' ', '/']).next();
                if name == Some("br") {
                    text.push('\n');
                }
                rest = &rest[start + end + 1..];
            }
            None => {
                text.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    text.push_str(rest);

    let text = decode_html_entities(&text);
    let text = text.trim();
    text.strip_prefix("Explanation:")
        .unwrap_or(text)
        .trim()
        .to_owned()
}

/// Decodes named entities commonly found in APOD texts and numeric entities.
pub(crate) fn decode_html_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let decoded = after.find(';').filter(|&end| end <= 10).and_then(|end| {
            let entity = &after[..end];
            let c = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                _ => entity
                    .strip_prefix("#x")
                    .or_else(|| entity.strip_prefix("#X"))
                    .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                    .or_else(|| entity.strip_prefix('#').and_then(|dec| dec.parse().ok()))
                    .and_then(char::from_u32),
            };
            c.map(|c| (c, end))
        });
        match decoded {
            Some((c, end)) => {
                out.push(c);
                rest = &after[end + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Returns a reduced-size version of an APOD image URL.
///
/// Only URLs served by NASA's resizing CDN (`/dynamicimage/`) can be resized;
/// any other URL is returned unchanged.
pub(crate) fn low_res_url(url: &str) -> String {
    if !url.contains("/dynamicimage/") {
        return url.to_owned();
    }
    let base = url.split(['?', '#']).next().unwrap_or(url);
    format!("{base}?w={LOW_RES_WIDTH}&fit=clip")
}

/// Fetches NASA's Astronomy Picture of the Day (APOD) metadata.
///
/// # Arguments
/// - `base_url`: URL of the APOD API (normally [`APOD_API_URL`]).
/// - `date`: Day of the APOD to fetch.
///
/// # Returns
/// An [`Apod`] struct populated from the API response.
///
/// # Errors
/// Returns an error if the request fails, the API answers with a non-2xx
/// status (the API's error message is included when available) or the
/// response body cannot be deserialized.
pub(crate) fn get_apod(base_url: &str, date: Date) -> WallpaperResult<Apod> {
    let request_url = format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        apod_date_code(date)
    );

    let response = reqwest::blocking::get(&request_url)?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().unwrap_or_default();
        // Error bodies look like `{"code": "apod_basic_not_found", "message": "APOD not found."}`.
        let message = match serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|err| {
                err.get("message").and_then(|m| m.as_str()).map(|m| {
                    format!(
                        "{} [{}]",
                        m,
                        err.get("code").and_then(|c| c.as_str()).unwrap_or("")
                    )
                })
            }) {
            Some(detail) => format!("APOD API error ({}): {}", status.as_u16(), detail),
            None => format!("APOD API error ({})", status),
        };
        return Err(message.into());
    }

    Ok(response.json::<Apod>()?)
}

/// Sets the system wallpaper to the APOD image.
///
/// # Arguments
/// - `apod`: APOD metadata previously fetched from the API.
/// - `low`: When `true`, use a reduced-size image (see [`Apod::image_url`]).
///
/// # Errors
/// Returns an error if the APOD has no image URL, or if the underlying
/// wallpaper backend fails to download or set the image.
pub(crate) fn set_wallpaper(apod: &Apod, low: bool) -> WallpaperResult<()> {
    let url = apod
        .image_url(low)
        .ok_or("The APOD for this date has no image URL")?;
    wallpaper::set_from_url(&url)?;
    Ok(())
}
