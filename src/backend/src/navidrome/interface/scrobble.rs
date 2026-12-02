use std::collections::HashSet;

use serde::Deserialize;
use chrono::{DateTime, Datelike, TimeZone, Timelike, WeekdaySet};

use crate::{
    handlers::extract::Range,
    navidrome::interface::{SongData, SongLanguage}
};

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scrobble {
    pub media_file_id: String,
    pub submission_time: u64
}

#[derive(Clone)]
pub struct ScrobbleWithSong<'a> {
    pub scrobble: &'a Scrobble,
    pub track: &'a SongData
}

pub trait ScrobbleWithSongFilter<'a> {
    fn filter_range(self, range: Range) -> Self;
    fn filter_time_range<T: TimeZone>(self, range: Range, timezone: T) -> Self;
    fn filter_weekdays<T: TimeZone>(self, weekdays: WeekdaySet, timezone: T) -> Self;
    fn filter_album(self, album_ids: &HashSet<&str>) -> Self;
    fn filter_artist(self, artist_ids: &HashSet<&str>) -> Self;
    fn filter_track(self, track_ids: &HashSet<&str>) -> Self;

    // These ones were used in the past. I'll keep them as i want to, in the future
    // have endpoints for individual languages, genres and release_types
    #[allow(unused)]
    fn filter_language(self, languages: &HashSet<SongLanguage>) -> Self;
    #[allow(unused)]
    fn filter_release_types(self, types: &HashSet<&str>) -> Self;
    #[allow(unused)]
    fn filter_genre(self, genres: &HashSet<&str>) -> Self;
}

impl<'a> ScrobbleWithSongFilter<'a> for Vec<ScrobbleWithSong<'a>> {
    fn filter_range(self, range: Range) -> Self {
        return self.into_iter().filter(|s| range.contains(s.scrobble.submission_time)).collect();
    }

    fn filter_time_range<T: TimeZone>(self, range: Range, timezone: T) -> Self {
        self.into_iter().filter(|s|
            range.contains(s.scrobble.date_time(timezone.clone()).unwrap().num_seconds_from_midnight() as u64)
        ).collect()
    }

    fn filter_weekdays<T: TimeZone>(self, weekdays: WeekdaySet, timezone: T) -> Self {
        self.into_iter().filter(|s| {
            weekdays.contains(s.scrobble.date_time(timezone.clone()).unwrap().weekday())
        }).collect()
    }

    fn filter_language(self, languages: &HashSet<SongLanguage>) -> Self {
        self.into_iter().filter(|scrobble| {
            let scrobble_languages = &scrobble.track.languages;

            let mut all = Vec::new();
            for language in languages {
                all.push(scrobble_languages.contains(language));
            }

            for scrobble_language in scrobble_languages {
                all.push(languages.contains(&scrobble_language));
            }

            all.iter().all(|l| *l)
        }).collect()
    }

    fn filter_release_types(self, types: &HashSet<&str>) -> Self {
        return self.into_iter().filter(|s| {
            let contains: Vec<bool> = s.track.release_types.iter().map(|r| {
                types.contains(&r.release_type.as_str())
            }).collect();

            contains.iter().any(|b| *b)
        }).collect();
    }

    fn filter_genre(self, genres: &HashSet<&str>) -> Self {
        return self.into_iter().filter(|s| {
            s.track.genres.iter().any(|g| {
                genres.contains(&g.id.as_str())
            })
        }).collect();
    }

    fn filter_album(self, album_ids: &HashSet<&str>) -> Self {
        return self.into_iter().filter(|s| album_ids.contains(&s.track.album_id.as_str())).collect();
    }

    fn filter_artist(self, artist_ids: &HashSet<&str>) -> Self {
        return self.into_iter().filter(|s| {
            let track_artist_ids: Vec<&str> = s.track.artists.iter().map(|a| a.artist.id.as_str()).collect();

            for artist_id in artist_ids {
                if track_artist_ids.contains(artist_id) {
                    return true;
                }
            }

            return false;
        }).collect();
    }

    fn filter_track(self, track_ids: &HashSet<&str>) -> Self {
        return self.into_iter().filter(|s| track_ids.contains(&s.track.id.as_str())).collect();
    }
}

impl Scrobble {
    pub fn date_time<T>(&self, tz: T) -> Option<DateTime<T>>
    where T: TimeZone {
        return Some(DateTime::from_timestamp_secs(self.submission_time as i64)?.with_timezone(&tz));
    }
}
