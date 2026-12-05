use crate::analysis::StatsData;
use crate::handlers::single::prelude::*;
use crate::handlers::extract::{ArtistResponseInclude, ArtistResponseType};
use crate::analysis::albums::AlbumData;
use serde::Serialize;

#[derive(Serialize)]
struct ResponseAlbum {
    name: String,
    artist: String,
    id: String,
    year: Option<u64>,
    stats: StatsData
}

#[derive(Serialize)]
struct ResponseArtist {
    pub name: String,
    pub id: String
}

#[derive(Serialize)]
struct ResponseTrack {
    pub id: String,
    pub name: String,
    pub artists: Vec<ResponseArtist>,
    pub album: String,
    pub album_id: String,
    stats: StatsData
}

#[derive(Serialize)]
struct Response {
    name: String,
    artist_type: Option<String>,
    gender: Option<String>,
    albums: Vec<ResponseAlbum>,
    tracks: Vec<ResponseTrack>,
    played_hours: f64,
    plays: u64
}

pub async fn artist_info(
    SessionExtractor(session): SessionExtractor,
    State(state): State<ApiState>,
    Path(id): Path<String>,
    RangeWithDefault(range): RangeWithDefault,
    ResponseFilterWithDefault(response_filter): ResponseFilterWithDefault,
    ResponseSortingWithDefault(response_sorting): ResponseSortingWithDefault,
    ArtistResponseInclude(include): ArtistResponseInclude,
    time_range: Option<TimeRangeAndTimezone>,
    weekdays: Option<WeekdaysAndTimezone>
) -> Result<Json<serde_json::Value>, ApiError> {
    let session = &session.read().await;

    let artist = session.navidrome_interface.get_artist(&id).await?;

    let mbz_artist = match artist.mbz_id {
        Some(v) => state.storage.get_artist(session.db_domain_id, v).await?,
        None => None
    };
    let mut scrobbles = session.navidrome_interface.get_library().await?
        .filter_range(range)
        .filter_artist(&HashSet::from([id.as_str()]));

    if let Some(days) = weekdays {
        scrobbles = scrobbles.filter_weekdays(days.set, days.timezone)
    }

    if let Some(time_range) = time_range {
        scrobbles = scrobbles.filter_time_range(time_range.range, time_range.timezone)
    }

    let (artist_type, gender) = match mbz_artist {
        Some(v) => (v.artist_type, v.gender),
        None => (None, None)
    };

    let mut played_hours = 0.0;
    let mut plays = 0;

    let mut albums_response: Option<Vec<ResponseAlbum>> = None;
    let mut tracks_response: Option<Vec<ResponseTrack>> = None;

    if include.contains(ArtistResponseType::ALBUMS) {
        let albums: Vec<Stats<AlbumData>> = AlbumData::group(&scrobbles).into_values().map(|album| {
            played_hours += album.stats.played_hours;
            plays += album.stats.plays;
            album
        }).collect();

        let albums = response_sorting.sort(albums);

        albums_response = Some(albums.into_iter().map(|album|
            ResponseAlbum {
                artist: album.data.artist,
                id: album.data.id,
                name: album.data.name,
                year: None,
                stats: album.stats
            }).collect()
        );
    }

    if include.contains(ArtistResponseType::TRACKS) {
        let tracks = TrackData::group(&scrobbles).into_values().map(|track| {
            played_hours += track.stats.played_hours;
            plays += track.stats.plays;
            track
        }).collect();

        let tracks = response_sorting.sort(tracks);

        tracks_response = Some(tracks.into_iter().map(|track|
            ResponseTrack {
                artists: track.data.artists.into_iter()
                    .map(|t| ResponseArtist {id: t.id, name: t.name}).collect(),
                id: track.data.id,
                name: track.data.name,
                album: track.data.album,
                album_id: track.data.album_id,
                stats: track.stats
            }).collect()
        );
    }

    let result = Response {
        name: artist.name,
        artist_type: artist_type,
        gender: gender,
        albums: response_filter.select(albums_response.unwrap_or(Vec::new())),
        tracks: response_filter.select(tracks_response.unwrap_or(Vec::new())),
        played_hours, plays
    };

    return Ok(Json(serde_json::to_value(result).unwrap()));
}
