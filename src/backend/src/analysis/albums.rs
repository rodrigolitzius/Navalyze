use std::{collections::HashMap};

use serde::Serialize;

use crate::{
    navidrome::interface::scrobble::ScrobbleWithSong,
    analysis::{Stats, StatsData}
};

#[derive(Serialize, Clone)]
pub struct AlbumData {
    pub name: String,
    pub artist: String,
    pub id: String,
}

impl AlbumData {
    pub fn group(
        scrobbles_with_songs: &Vec<ScrobbleWithSong>
    ) -> HashMap<String, Stats<AlbumData>> {
        let mut album_stat: HashMap<String, Stats<AlbumData>> = HashMap::new();

        for scrobble in scrobbles_with_songs {
            let duration_hour = scrobble.track.duration / (60.0*60.0);

            let entry = album_stat.entry(scrobble.track.album_id.clone()).or_insert(Stats {
                data: AlbumData {
                    name: scrobble.track.album.clone(),
                    artist: scrobble.track.album_artist.clone(),
                    id: scrobble.track.album_id.clone(),
                },
                stats: StatsData {
                    latest_timestamp: 0,
                    played_hours: 0.0,
                    plays: 0
                }
            });

            entry.stats.played_hours += duration_hour;
            entry.stats.plays += 1;

            if scrobble.scrobble.submission_time > entry.stats.latest_timestamp {
                entry.stats.latest_timestamp = scrobble.scrobble.submission_time
            }
        }

        return album_stat;
    }
}
