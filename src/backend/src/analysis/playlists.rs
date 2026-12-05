use std::collections::HashMap;

use serde::Serialize;

use crate::{
    navidrome::interface::{scrobble::ScrobbleWithSong, Playlist},
    analysis::{Stats, StatsData}
};

#[derive(Serialize, Clone)]
pub struct PlaylistData {
    pub name: String,
    pub id: String,
}

impl PlaylistData {
    pub fn group(
        scrobbles_with_songs: &Vec<ScrobbleWithSong>,
        playlists: &Vec<Playlist>
    ) -> HashMap<String, Stats<PlaylistData>> {
        let mut playlist_stat: HashMap<String, Stats<PlaylistData>> = HashMap::new();

        for scrobble in scrobbles_with_songs {
            let duration_hour = scrobble.track.duration / (60.0*60.0);

            for playlist in playlists {
                if !playlist.song_ids.contains(&scrobble.track.id) {continue;}

                let entry = playlist_stat.entry(playlist.id.clone()).or_insert(Stats {
                    data: PlaylistData {
                        id: playlist.id.clone(),
                        name: playlist.name.clone(),
                    },
                    stats: StatsData {
                        played_hours: 0.0,
                        plays: 0,
                        latest_timestamp: 0
                    }
                });

                entry.stats.played_hours += duration_hour;
                entry.stats.plays += 1;

                if scrobble.scrobble.submission_time > entry.stats.latest_timestamp {
                    entry.stats.latest_timestamp = scrobble.scrobble.submission_time
                }
            }
        }

        return playlist_stat;
    }
}
