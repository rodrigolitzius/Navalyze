use std::{collections::HashMap};

use serde::Serialize;

use crate::{
    navidrome::interface::{scrobble::ScrobbleWithSong, ArtistRole},
    analysis::{Stats, StatsData}
};

#[derive(Serialize, Clone)]
pub struct ArtistData {
    pub name: String,
    pub id: String,
}

impl ArtistData {
    pub fn group(
        scrobbles_with_songs: &Vec<ScrobbleWithSong>,
        artist_types: &ArtistRole
    ) -> HashMap<String, Stats<ArtistData>> {
        let mut artist_stat: HashMap<String, Stats<ArtistData>> = HashMap::new();

        for scrobble in scrobbles_with_songs {
            let duration_hour = scrobble.track.duration / (60.0*60.0);

            for song_artist in &scrobble.track.artists {
                if !song_artist.role.intersects(artist_types.clone()) {continue;}

                let entry = artist_stat.entry(song_artist.artist.id.clone()).or_insert(Stats {
                    data: ArtistData {
                        id: song_artist.artist.id.clone(),
                        name: song_artist.artist.name.clone(),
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
        }

        return artist_stat;
    }
}
