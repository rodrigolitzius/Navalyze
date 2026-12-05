use crate::handlers::most_played::prelude::*;
use crate::analysis::playlists::PlaylistData;

pub async fn most_played_playlists(
    SessionExtractor(session): SessionExtractor,
    RangeWithDefault(range): RangeWithDefault,
    ResponseFilterWithDefault(response_filter): ResponseFilterWithDefault,
    ResponseSortingWithDefault(response_sorting): ResponseSortingWithDefault,
    time_range: Option<TimeRangeAndTimezone>,
    weekdays: Option<WeekdaysAndTimezone>
) -> Result<Json<serde_json::Value>, ApiError> {
    let navidrome = &session.read().await.navidrome_interface;

    let mut scrobbles = navidrome.get_library().await?
        .filter_range(range);

    if let Some(days) = weekdays {
        scrobbles = scrobbles.filter_weekdays(days.set, days.timezone)
    }

    if let Some(time_range) = time_range {
        scrobbles = scrobbles.filter_time_range(time_range.range, time_range.timezone)
    }

    let response: Vec<Stats<PlaylistData>> =
        PlaylistData::group(&scrobbles, &navidrome.playlists)
        .into_values().collect::<Vec<Stats<PlaylistData>>>();

    let response = response_sorting.sort(response);
    let response = response_filter.select(response);

    return Ok(Json(serde_json::to_value(response).unwrap()));
}
