use axum::http::HeaderValue;
use reqwest::header;

use crate::{
    handlers::*,
    handlers::extract::{RangeWithDefault, WeekdaysAndTimezone, SessionExtractor, ArtistRolesWithDefault, MakeAWrappedTemplate, TimeRangeAndTimezone, ResponseSortingWithDefault},
    navidrome::interface::scrobble::ScrobbleWithSongFilter,

    analysis::{artists::ArtistData, albums::AlbumData, tracks::TrackData, stats::Stats, genres::GenreStat},
    analysis::Stats as AnalysisStats,

    make_a_wrapped::WrappedFormat
};

pub async fn make_a_wrapped(
    SessionExtractor(session): SessionExtractor,
    State(state): State<ApiState>,
    RangeWithDefault(range): RangeWithDefault,
    ArtistRolesWithDefault(artist_roles): ArtistRolesWithDefault,
    MakeAWrappedTemplate(template): MakeAWrappedTemplate,
    ResponseSortingWithDefault(response_sorting): ResponseSortingWithDefault,
    time_range: Option<TimeRangeAndTimezone>,
    weekdays: Option<WeekdaysAndTimezone>
) -> Result<(StatusCode, HeaderMap, Bytes), ApiError> {
    let make_a_wrapped = (&*state.make_a_wrapped).as_ref()
        .ok_or_else(|| ApiError::BadRequest("Make A Wrapped is disabled on this server".into()))?;

    let navidrome = &session.read().await.navidrome_interface;

    let mut scrobbles = navidrome.get_library().await?
        .filter_range(range);

    if let Some(days) = weekdays {
        scrobbles = scrobbles.filter_weekdays(days.set, days.timezone)
    }

    if let Some(time_range) = time_range {
        scrobbles = scrobbles.filter_time_range(time_range.range, time_range.timezone)
    }

    let artists = ArtistData::group(&scrobbles, &artist_roles)
        .into_values()
        .collect::<Vec<AnalysisStats<ArtistData>>>();

    let artists = response_sorting.sort(artists);

    let albums = AlbumData::group(&scrobbles)
        .into_values()
        .collect::<Vec<AnalysisStats<AlbumData>>>();

    let albums = response_sorting.sort(albums);

    let tracks = TrackData::group(&scrobbles)
        .into_values()
        .collect::<Vec<AnalysisStats<TrackData>>>();

    let tracks = response_sorting.sort(tracks);

    let genres = GenreStat::group(&scrobbles)
        .into_values()
        .collect::<Vec<AnalysisStats<GenreStat>>>();

    let genres = response_sorting.sort(genres);

    let minutes_played = (Stats::group(&scrobbles).played_hours * 60.0) as u64;

    let wrapped_format = WrappedFormat::Png;
    let mut wrapped_image = None;

    if let Some(first_artist) = artists.first() {
        wrapped_image = Some(navidrome.get_art(
            &first_artist.data.id,
            Some(&"400".to_string())
        ).await?);
    }

    let artists: Vec<String> = artists.into_iter().map(|a| a.data.name).take(5).collect();
    let albums: Vec<String> = albums.into_iter().map(|a| a.data.name).take(5).collect();
    let tracks: Vec<String> = tracks.into_iter().map(|t| t.data.name).take(5).collect();
    let genres: Vec<String> = genres.into_iter().map(|o| o.data.name).collect::<Vec<String>>();

    let artists = if artists.is_empty() {Vec::from(["No artists".to_string()])} else {artists};
    let albums = if albums.is_empty() {Vec::from(["No albums".to_string()])} else {albums};
    let tracks = if tracks.is_empty() {Vec::from(["No tracks".to_string()])} else {tracks};
    let genre = genres.into_iter().next().unwrap_or(String::from("No Genre"));

    let wrapped = make_a_wrapped.get_wrapped(
        artists, albums, tracks,
        minutes_played, &genre, &wrapped_format,
        wrapped_image, &template
    ).await?;

    let mut headers = HeaderMap::new();
    headers.append(header::CONTENT_TYPE, HeaderValue::from_str(wrapped_format.to_mime()).unwrap());

    return Ok((
        StatusCode::OK,
        headers,
        wrapped
    ));
}
