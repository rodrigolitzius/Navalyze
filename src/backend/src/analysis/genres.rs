use std::collections::HashMap;

use serde::Serialize;

use crate::{
    navidrome::interface::scrobble::ScrobbleWithSong,
    analysis::{Stats, StatsData}
};

#[derive(Serialize, Clone)]
pub struct GenreStat {
    pub name: String,
    pub id: String,
}

impl GenreStat {
    pub fn group(
        scrobbles_with_songs: &Vec<ScrobbleWithSong>
    ) -> HashMap<String, Stats<GenreStat>> {
        let mut genre_stat: HashMap<String, Stats<GenreStat>> = HashMap::new();

        for scrobble in scrobbles_with_songs {
            let duration_hour = scrobble.track.duration / (60.0*60.0);

            for genre in &scrobble.track.genres {
                let entry = genre_stat.entry(genre.id.clone()).or_insert(Stats {
                    data: GenreStat {
                        name: genre.name.clone(),
                        id: genre.id.clone(),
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

        return genre_stat;
    }
}
