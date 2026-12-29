use crate::WallpaperResult;
use colored::Colorize;
use rand::RngExt;
use std::fmt;

/// NASA Image and Video Library search endpoint
pub(crate) const NASA_IMAGE_API_URL: &str = "https://images-api.nasa.gov/search";
/// Maximum number of results per page returned by the NASA Image Library.
pub(crate) const NASA_IMAGE_PAGE_SIZE: usize = 100;
/// Last page the NASA Image Library serves; later ones are rejected.
pub(crate) const NASA_IMAGE_MAX_PAGE: usize = 100;

#[derive(Debug, Deserialize)]
pub(crate) struct NasaImage {
    pub(crate) nasa_id: String,
    pub(crate) title: String,
    pub(crate) center: String,
    pub(crate) description: String,
    pub(crate) date: String,
    pub(crate) url: String,
}

impl fmt::Display for NasaImage {
    /// Formats a [`NasaImage`] instance for terminal output.
    ///
    /// This is the text shown by `println!("{nasa_image}")`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Title: {}\nDate: {}\nExplanation: {}\nCenter: {}\nNASA id: {}",
            self.title.bold().italic(),
            self.date.italic(),
            self.description,
            self.center,
            self.nasa_id
        )
    }
}

/// Returns the last page available for a NASA Image Library search.
///
/// Pages are numbered from 1 (page 0 is always empty).
pub(crate) fn last_nasa_image_page(num_hits: usize) -> usize {
    num_hits
        .div_ceil(NASA_IMAGE_PAGE_SIZE)
        .clamp(1, NASA_IMAGE_MAX_PAGE)
}

/// Fetches a URL of the NASA Image Library and parses its body as JSON.
///
/// # Errors
/// Returns an error if the request fails, the API answers with a non-2xx
/// status (the API's reason is included when available) or the body is not JSON.
pub(crate) fn fetch_nasa_image_json(url: &str) -> WallpaperResult<serde_json::Value> {
    let response = reqwest::blocking::get(url)?;
    let status = response.status();
    let body = response.text()?;
    if !status.is_success() {
        // Error bodies look like `{"reason": "Unacceptable value year_start=abc."}`.
        let reason = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|err| {
                err.get("reason")
                    .and_then(|v| v.as_str())
                    .map(str::to_owned)
            });
        let message = match reason {
            Some(reason) => format!("NASA Image API error ({}): {}", status.as_u16(), reason),
            None => format!("NASA Image API error ({})", status),
        };
        return Err(message.into());
    }
    Ok(serde_json::from_str(&body)?)
}

/// Fetches a random image from the NASA Image and Video Library.
///
/// This performs a search and then chooses a random result from a random page.
///
/// # Arguments
/// - `base_url`: URL of the search API (normally [`NASA_IMAGE_API_URL`]).
/// - `q`: Free text search terms.
/// - `center`: NASA center which published the media.
/// - `location`: Terms to search for in "Location" fields.
/// - `nasa_id`: The media asset's NASA ID.
/// - `photographer`: The primary photographer's name.
/// - `title`: Terms to search for in "Title" fields.
/// - `year_start`: Start year for results (`YYYY`).
/// - `year_end`: End year for results (`YYYY`).
///
/// # Returns
/// A [`NasaImage`] struct containing the selected item's metadata and a direct URL.
///
/// # Errors
/// Returns an error if a request fails, the search yields no results or the
/// response does not have the expected shape.
#[allow(clippy::too_many_arguments)]
pub(crate) fn get_nasa_image(
    base_url: &str,
    q: &str,
    center: &str,
    location: &str,
    nasa_id: &str,
    photographer: &str,
    title: &str,
    year_start: &str,
    year_end: &str,
) -> WallpaperResult<NasaImage> {
    let request_url = format!(
        "{base_url}?media_type=image&q={q}&center={center}&location={location}&nasa_id={nasa_id}&photographer={photographer}&title={title}&year_start={year_start}&year_end={year_end}",
        base_url = base_url,
        q = q,
        center = center,
        location = location,
        nasa_id = nasa_id,
        photographer = photographer,
        title = title,
        year_start = year_start,
        year_end = year_end
    );

    let search = fetch_nasa_image_json(&request_url)?;
    let num_hits = search["collection"]["metadata"]["total_hits"]
        .as_u64()
        .ok_or("Unexpected NASA Image API response: missing total_hits")?
        as usize;

    println!("Number of results: {}, {}", num_hits, request_url);
    if num_hits == 0 {
        return Err("Couldn't find the file you're looking for. Try another tag.".into());
    }

    let mut rng = rand::rng();
    let page = rng.random_range(1..=last_nasa_image_page(num_hits));
    let results = fetch_nasa_image_json(&format!("{request_url}&page={page}"))?;

    // The page may hold fewer items than the page size.
    let items = results["collection"]["items"]
        .as_array()
        .ok_or("Unexpected NASA Image API response: missing items")?;
    if items.is_empty() {
        return Err(format!("The NASA Image API returned no items for page {page}").into());
    }
    let item = &items[rng.random_range(0..items.len())];
    let data = &item["data"][0];

    let collection_url = item["href"]
        .as_str()
        .ok_or("Unexpected NASA Image API response: missing href")?;
    let collection = fetch_nasa_image_json(collection_url)?;
    let url = collection
        .as_array()
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .ok_or("The selected NASA image has no files")?
        .to_owned();

    // Metadata is only displayed, so a missing field is not an error.
    let field = |name: &str| {
        data.get(name)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_owned()
    };

    Ok(NasaImage {
        nasa_id: field("nasa_id"),
        title: field("title"),
        center: field("center"),
        description: field("description"),
        date: field("date_created").chars().take(10).collect(),
        url,
    })
}
