use std::collections::HashMap;

use serde::Serialize;

use crate::{
    navidrome::interface::scrobble::ScrobbleWithSong,
    analysis::{Stats, StatsData}
};

#[derive(Serialize, Clone)]
pub struct TrackStatArtists {
    pub name: String,
    pub id: String,
}

#[derive(Serialize, Clone)]
pub struct TrackData {
    pub name: String,
    pub year: Option<u64>,
    pub artists: Vec<TrackStatArtists>,
    pub album: String,
    pub album_id: String,
    pub id: String,
}

impl TrackData {
    pub fn group(
        scrobbles_with_songs: &Vec<ScrobbleWithSong>
    ) -> HashMap<String, Stats<TrackData>> {
        let mut track_stat: HashMap<String, Stats<TrackData>> = HashMap::new();

        for scrobble in scrobbles_with_songs {
            let duration_hour = scrobble.track.duration / (60.0*60.0);

            let entry = track_stat.entry(scrobble.track.id.clone()).or_insert(Stats {
                stats: StatsData { played_hours: 0.0, plays: 0, latest_timestamp: 0 },
                data: TrackData {
                    name: scrobble.track.title.clone(),
                    artists: scrobble.track.artists.iter().map(|a|
                        TrackStatArtists {id: a.artist.id.clone(), name: a.artist.name.clone()}
                    ).collect(),
                    album: scrobble.track.album.clone(),
                    album_id: scrobble.track.album_id.clone(),
                    id: scrobble.track.id.clone(),
                    year: scrobble.track.original_year
                }
            });

            entry.stats.played_hours += duration_hour;
            entry.stats.plays += 1;

            if scrobble.scrobble.submission_time > entry.stats.latest_timestamp {
                entry.stats.latest_timestamp = scrobble.scrobble.submission_time
            }

            if let (Some(entry_year), Some(track_year)) = (entry.data.year, scrobble.track.original_year) {
                entry.data.year = Some(u64::min(entry_year, track_year))
            }
        }

        return track_stat;
    }
}
