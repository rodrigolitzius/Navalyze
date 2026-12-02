use crate::handlers::time::prelude::*;
use crate::handlers::extract::ResponseFilterWithDefault;
use crate::analysis::group::release_types;

pub async fn release_types_time(
    SessionExtractor(session): SessionExtractor,
    Timezone(timezone): Timezone,
    RangeWithDefault(range): RangeWithDefault,
    graph_type: GraphTypeAndResolution,
    ResponseFilterWithDefault(response_filter): ResponseFilterWithDefault,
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

    let mut all_release_types: HashMap<String, HashMap<u64, f64>> = HashMap::new();

    for (release_type, datetimes) in release_types::group(&scrobbles, timezone).into_iter() {
        let grouped = group_type(&datetimes, graph_type.resolution, &graph_type.graph_type);

        all_release_types.entry(release_type).or_insert(grouped);
    }

    let mut sorted_release_types: Vec<(String, HashMap<u64, f64>)> = all_release_types.into_iter().collect();
    sorted_release_types.sort_by(|a, b| {
        let hashmap_a = &a.1;
        let hashmap_b = &b.1;

        let b_value: f64 = hashmap_b.values().sum::<f64>();
        let a_value: f64 = hashmap_a.values().sum::<f64>();

        b_value.total_cmp(&a_value)
    });
    let sorted_release_types = response_filter.select(sorted_release_types);

    let result: HashMap<String, HashMap<u64, f64>> = sorted_release_types.into_iter().map(|l| {
        (l.0, l.1)
    }).collect();

    return Ok(Json(serde_json::to_value(result).unwrap()));
}
