/*
   Copyright 2019-2026 David Población Criado

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       https://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
*/

//! nasa-wallpaper - cambio lo sfondo del desktop con immagini NASA.

extern crate clap;
extern crate colored;
extern crate rand;
extern crate reqwest;
extern crate wallpaper;

#[macro_use]
extern crate serde_derive;

mod apod;
mod nasa_image_api;

use clap::{Arg, Command};
use colored::*;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use std::error::Error;
use std::ffi::OsString;
use std::process;

pub(crate) use apod::*;
pub(crate) use nasa_image_api::*;

const LICENSE_TEXT: &str = r#"
   Copyright 2019-2026 David Población Criado

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       https://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
"#;

const VERSION: &str = "2.1.4";
const MSG_DONE: &str = "Done";
const MSG_CHANGING: &str = "Changing wallpaper...";
/// Error shown by the retired `unsplash` subcommand.
const MSG_UNSPLASH_RETIRED: &str = "the unsplash command is no longer available because Unsplash has shut down the service it used. Use 'nasa-wallpaper apod' or 'nasa-wallpaper nasa_image' instead.";

pub(crate) type WallpaperResult<T> = Result<T, Box<dyn Error>>;

/// Prints the program license text to stdout.
fn print_license() {
    println!("{}", LICENSE_TEXT);
}

/// Returns today's date in US Eastern time (EST/EDT).
///
/// The APOD "day" is keyed off US Eastern time, so using this avoids fetching
/// "tomorrow" in other time zones.
fn get_today_est() -> (i16, i8, i8) {
    let tz = TimeZone::get("America/New_York").expect("valid timezone");
    let now = jiff::Zoned::now().with_time_zone(tz);
    let d = now.date();
    (d.year(), d.month(), d.day())
}

/// Builds the CLI definition (commands/flags) for `nasa-wallpaper`.
fn cli() -> Command {
    Command::new("nasa-wallpaper")
        .version(VERSION)
        .author("David Población Criado")
        .about("Change desktop wallpaper with NASA images")
        .arg_required_else_help(true)
        .subcommand(
            Command::new("apod")
                .about("Get the APOD (Astronomical Picture of the Day)")
                .arg(
                    Arg::new("date")
                        .short('d')
                        .long("date")
                        .value_name("DATE")
                        .help("Date of the APOD. Format: YYYY-MM-DD (default: today)"),
                )
                // Deprecated: the new APOD API does not need a key. Kept (hidden)
                // so existing scripts keep working.
                .arg(
                    Arg::new("key")
                        .short('k')
                        .long("key")
                        .value_name("API_KEY")
                        .hide(true),
                )
                .arg(
                    Arg::new("low")
                        .short('l')
                        .long("low")
                        .action(clap::ArgAction::SetTrue)
                        .help("Use a lower resolution image"),
                ),
        )
        .subcommand(
            Command::new("nasa_image")
                .about("Get a random image from the NASA Image Library (https://images.nasa.gov)")
                .arg(
                    Arg::new("query")
                        .short('q')
                        .long("query")
                        .value_name("Q")
                        .action(clap::ArgAction::Set)
                        .help("Free text search terms to compare to all indexed metadata"),
                )
                .arg(
                    Arg::new("center")
                        .short('c')
                        .long("center")
                        .value_name("CENTER")
                        .action(clap::ArgAction::Set)
                        .help("NASA center which published the media"),
                )
                .arg(
                    Arg::new("location")
                        .short('o')
                        .long("location")
                        .value_name("LOCATION")
                        .action(clap::ArgAction::Set)
                        .help("Terms to search for in “Location” fields"),
                )
                .arg(
                    Arg::new("nasa_id")
                        .short('i')
                        .long("nasa_id")
                        .value_name("NASA_ID")
                        .action(clap::ArgAction::Set)
                        .help("The media asset’s NASA ID"),
                )
                .arg(
                    Arg::new("photographer")
                        .short('p')
                        .long("phtographer")
                        .value_name("PHOTOGRAPHER")
                        .action(clap::ArgAction::Set)
                        .help("The primary photographer’s name"),
                )
                .arg(
                    Arg::new("title")
                        .short('t')
                        .long("title")
                        .value_name("TITLE")
                        .action(clap::ArgAction::Set)
                        .help("Terms to search for in “Title” fields"),
                )
                .arg(
                    Arg::new("year_start")
                        .long("year_start")
                        .value_name("YEAR_START")
                        .action(clap::ArgAction::Set)
                        .help("The start year for results. Format: YYYY"),
                )
                .arg(
                    Arg::new("year_end")
                        .long("year_end")
                        .value_name("YEAR_END")
                        .action(clap::ArgAction::Set)
                        .help("The end year for results. Format: YYYY"),
                ),
        )
        // Retired: Unsplash shut down source.unsplash.com. Kept (hidden) so existing
        // scripts get a clear error.
        .subcommand(
            Command::new("unsplash")
                .about("No longer available: Unsplash has shut down the service it used")
                .hide(true),
        )
        .subcommand(Command::new("license").about("Print the license of this program"))
}

/// Normalizes arguments for backwards-compatible shorthand flags.
///
/// Before v2.1.2 every subcommand could also be written as a flag, e.g.
/// `nasa-wallpaper -a ...` or `nasa-wallpaper --apod ...` for
/// `nasa-wallpaper apod ...`. Only the first argument is converted.
fn normalize_args(mut args: Vec<OsString>) -> Vec<OsString> {
    let subcommand = match args.get(1).and_then(|arg| arg.to_str()) {
        Some("-a" | "--apod") => "apod",
        Some("-n" | "--nasa_image") => "nasa_image",
        Some("-u" | "--unsplash") => "unsplash",
        Some("--license") => "license",
        _ => return args,
    };
    args[1] = OsString::from(subcommand);
    args
}

/// Program entry point.
///
/// Parses CLI arguments and dispatches to the chosen subcommand.
fn main() {
    let args = normalize_args(std::env::args_os().collect());
    let matches = cli().get_matches_from(args);

    match matches.subcommand() {
        Some(("apod", sub_matches)) => {
            let date = match sub_matches.get_one::<String>("date") {
                Some(date) => match parse_apod_date(date) {
                    Ok(date) => date,
                    Err(err) => {
                        eprintln!(
                            "{}",
                            format!("Error: invalid date '{}' ({}). Use YYYY-MM-DD", date, err)
                                .red()
                        );
                        process::exit(1);
                    }
                },
                None => {
                    let (year, month, day) = get_today_est();
                    Date::new(year, month, day).expect("valid date")
                }
            };
            if sub_matches.get_one::<String>("key").is_some() {
                println!(
                    "{}",
                    "Warning: the APOD API no longer requires an API key. The --key option is ignored."
                        .yellow()
                );
            }
            let low = sub_matches.get_flag("low");

            let apod = match get_apod(APOD_API_URL, date) {
                Ok(apod) => apod,
                Err(err) => {
                    eprintln!("{}", format!("Error: {}", err).red());
                    process::exit(1);
                }
            };
            println!("{}", apod);
            if apod.media_type != "image" {
                println!(
                    "{} {}",
                    "The date you have chosen for the APOD has no image. See the original content in:"
                        .yellow(),
                    apod.url.yellow()
                );
                return;
            }
            println!("{}", MSG_CHANGING.yellow());
            if let Err(err) = set_wallpaper(&apod, low) {
                eprintln!("{}", format!("Error: {}", err).red());
                process::exit(1);
            }
            println!("{}", MSG_DONE.green());
        }
        Some(("unsplash", _)) => {
            eprintln!("{}", format!("Error: {}", MSG_UNSPLASH_RETIRED).red());
            process::exit(1);
        }
        Some(("nasa_image", sub_matches)) => {
            let q = sub_matches
                .get_one::<String>("query")
                .map(|s| s.as_str())
                .unwrap_or("");
            let center = sub_matches
                .get_one::<String>("center")
                .map(|s| s.as_str())
                .unwrap_or("");
            let location = sub_matches
                .get_one::<String>("location")
                .map(|s| s.as_str())
                .unwrap_or("");
            let nasa_id = sub_matches
                .get_one::<String>("nasa_id")
                .map(|s| s.as_str())
                .unwrap_or("");
            let photographer = sub_matches
                .get_one::<String>("photographer")
                .map(|s| s.as_str())
                .unwrap_or("");
            let title = sub_matches
                .get_one::<String>("title")
                .map(|s| s.as_str())
                .unwrap_or("");
            let year_start = sub_matches
                .get_one::<String>("year_start")
                .map(|s| s.as_str())
                .unwrap_or("1900");
            let (est_year, _, _) = get_today_est();
            let est_year_str = est_year.to_string();
            let year_end = sub_matches
                .get_one::<String>("year_end")
                .map(|s| s.as_str())
                .unwrap_or(&est_year_str);

            let nasa_image = match get_nasa_image(&NasaImageSearch {
                base_url: NASA_IMAGE_API_URL,
                q,
                center,
                location,
                nasa_id,
                photographer,
                title,
                year_start,
                year_end,
            }) {
                Ok(nasa_image) => nasa_image,
                Err(err) => {
                    eprintln!("{}", format!("Error: {}", err).red());
                    process::exit(1);
                }
            };
            println!("{}", nasa_image);
            println!("{}", MSG_CHANGING.yellow());
            if let Err(err) = wallpaper::set_from_url(&nasa_image.url) {
                eprintln!("{}", format!("Error: {}", err).red());
                process::exit(1);
            }
            println!("{}", MSG_DONE.green());
        }
        Some(("license", _)) => {
            print_license();
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
