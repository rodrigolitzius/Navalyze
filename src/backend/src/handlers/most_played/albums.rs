use crate::handlers::most_played::prelude::*;
use crate::analysis::albums::AlbumData;

pub async fn most_played_albums(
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

    let album_stat = AlbumData::group(&scrobbles);

    let albums: Vec<Stats<AlbumData>> = album_stat.into_values().collect();

    let response = response_sorting.sort(albums);
    let response = response_filter.select(response);

    return Ok(Json(serde_json::to_value(response).unwrap()));
}
