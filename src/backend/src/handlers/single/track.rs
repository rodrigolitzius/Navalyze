use crate::handlers::single::prelude::*;

pub async fn track_info(
    SessionExtractor(session): SessionExtractor,
    Path(id): Path<String>,
    RangeWithDefault(range): RangeWithDefault,
    ResponseFilterWithDefault(response_filter): ResponseFilterWithDefault,
    ResponseSortingWithDefault(response_sorting): ResponseSortingWithDefault,
    time_range: Option<TimeRangeAndTimezone>,
    weekdays: Option<WeekdaysAndTimezone>
) -> Result<Json<serde_json::Value>, ApiError> {
    let navidrome = &session.read().await.navidrome_interface;

    let mut scrobbles = navidrome.get_library().await?
        .filter_range(range)
        .filter_track(&HashSet::from([id.as_str()]));

    if let Some(days) = weekdays {
        scrobbles = scrobbles.filter_weekdays(days.set, days.timezone)
    }

    if let Some(time_range) = time_range {
        scrobbles = scrobbles.filter_time_range(time_range.range, time_range.timezone)
    }

    let timestamps: Vec<u64> = scrobbles.iter().map(|s| s.scrobble.submission_time).collect();
    let timestamps = response_filter.select(timestamps);

    let songs_stats = TrackData::group(&scrobbles);

    let tracks: Vec<Stats<TrackData>> = songs_stats.into_values().collect();

    let tracks = response_sorting.sort(tracks);
    let tracks = response_filter.select(tracks);

    if tracks.is_empty() {
        return Ok(Json(json!([])))
    }

    let response = json!({
        "name": tracks[0].data.name,
        "artists": tracks[0].data.artists,
        "album": tracks[0].data.album,
        "album_id": tracks[0].data.album_id,
        "stats": &tracks[0].stats,
        "timestamps": timestamps
    });

    return Ok(Json(response))
}
