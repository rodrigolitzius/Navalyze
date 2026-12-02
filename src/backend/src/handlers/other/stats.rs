use crate::{
    analysis::stats::Stats, handlers::{extract::{RangeWithDefault, SessionExtractor, TimeRangeAndTimezone, WeekdaysAndTimezone}, *}, navidrome::interface::scrobble::ScrobbleWithSongFilter
};

pub async fn stats(
    SessionExtractor(session): SessionExtractor,
    RangeWithDefault(range): RangeWithDefault,
    time_range: Option<TimeRangeAndTimezone>,
    weekdays: Option<WeekdaysAndTimezone>,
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

    let stats = Stats::group(&scrobbles);

    return Ok(Json(serde_json::to_value(stats).unwrap()))
}
