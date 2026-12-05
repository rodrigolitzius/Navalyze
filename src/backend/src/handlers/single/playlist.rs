use serde::Serialize;
use crate::handlers::single::prelude::*;

#[derive(Serialize)]
struct Response {
    name: String,
    tracks: Vec<Stats<TrackData>>,
    played_hours: f64,
    plays: u64
}

pub async fn playlist_info(
    SessionExtractor(session): SessionExtractor,
    Path(id): Path<String>,
    RangeWithDefault(range): RangeWithDefault,
    ResponseSortingWithDefault(response_sorting): ResponseSortingWithDefault,
    time_range: Option<TimeRangeAndTimezone>,
    weekdays: Option<WeekdaysAndTimezone>
) -> Result<Json<serde_json::Value>, ApiError> {
    let navidrome = &session.read().await.navidrome_interface;

    let playlist = navidrome.get_playlist(&id).await.
        ok_or(ApiError::BadRequest("Unknown playlist".into()))?;

    let mut scrobbles = navidrome.get_library().await?
        .filter_range(range)
        .filter_track(&playlist.song_ids.iter().map(|s| s.as_str()).collect());

    if let Some(days) = weekdays {
        scrobbles = scrobbles.filter_weekdays(days.set, days.timezone)
    }

    if let Some(time_range) = time_range {
        scrobbles = scrobbles.filter_time_range(time_range.range, time_range.timezone)
    }

    let songs_stats = TrackData::group(&scrobbles);

    let mut played_hours = 0.0;
    let mut plays = 0;

    let tracks: Vec<Stats<TrackData>> = songs_stats.into_values().map(|t| {
        played_hours += t.stats.played_hours;
        plays += t.stats.plays;
        t
    }).collect();

    let tracks = response_sorting.sort(tracks);

    let response = Response {
        name: playlist.name.clone(),
        tracks: tracks,
        played_hours, plays
    };

    return Ok(Json(serde_json::to_value(response).unwrap()))
}
