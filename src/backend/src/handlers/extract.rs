use std::str::FromStr;
use std::collections::HashMap;

use axum::extract::{FromRef, FromRequestParts, OptionalFromRequestParts, Query};
use axum::http::request::Parts;
use chrono::{WeekdaySet, Weekday};
use chrono_tz::Tz;
use bitflags::bitflags;
use uuid::Uuid;

use crate::{
    api::{ApiState, Sessions, RwLockLoginSession, error::ApiError},
    navidrome::interface::ArtistRole,
    analysis::{self, Stats, StatsExt},
};

trait QueryParam: Sized {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError>;
}

trait QueryParamDefault: QueryParam + Default {
    fn from_query_default(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        return match Self::from_query(&queries) {
            Ok(v) => Ok(v),
            Err(e) => {
                match e {
                    ApiError::MissingParameter(_) => Ok(Self::default()),
                    _ => Err(e)
                }
            }
        };
    }
}

trait QueryParamOption: QueryParam {
    fn from_query_option(queries: &HashMap<String, String>) -> Result<Option<Self>, ApiError> {
        return match Self::from_query(&queries) {
            Ok(v) => Ok(Some(v)),
            Err(e) => {
                match e {
                    ApiError::MissingParameter(_) => Ok(None),
                    _ => Err(e)
                }
            }
        };
    }
}

impl<T: QueryParam + Default> QueryParamDefault for T {}
impl<T: QueryParam> QueryParamOption for T {}

// ==== STRUCTS =====
pub struct SessionExtractor(pub RwLockLoginSession);

pub struct ResponseFilter {
    pub limit: usize,
    pub offset: usize
}

pub struct ResponseSorting {
    pub sorting: analysis::Sorting,
    pub order: analysis::SortingOrder
}

#[derive(Clone, Copy)]
pub struct Range {
    pub start: u64,
    pub end: u64
}

bitflags! {
    pub struct ArtistResponseType: u8 {
        const ALBUMS = 1;
        const TRACKS = 2;
    }
}

pub enum GraphTypeEnum {
    AllTime, Daily, Weekly, Hourly, Monthly, Yearly
}

pub struct StartTs(pub u64);
pub struct EndTS(pub u64);
pub struct StartTime(pub u64);
pub struct EndTime(pub u64);
pub struct Limit(pub usize);
pub struct Offset(pub usize);
pub struct Timezone(pub Tz);
pub struct Resolution(pub u64);
pub struct Weekdays(pub WeekdaySet);
pub struct ArtistRoles(pub ArtistRole);
pub struct ArtistResponseInclude(pub ArtistResponseType);
pub struct GraphType(pub GraphTypeEnum);
pub struct MakeAWrappedTemplate(pub String);
pub struct Sorting(pub analysis::Sorting);
pub struct SortingOrder(pub analysis::SortingOrder);

pub struct StartTsWithDefault(pub u64);
pub struct EndTSWithDefault(pub u64);
pub struct LimitWithDefault(pub usize);
pub struct OffsetWithDefault(pub usize);
pub struct RangeWithDefault(pub Range);
pub struct ResponseFilterWithDefault(pub ResponseFilter);
pub struct ArtistRolesWithDefault(pub ArtistRole);
pub struct SortingWithDefault(pub analysis::Sorting);
pub struct SortingOrderWithDefault(pub analysis::SortingOrder);
pub struct ResponseSortingWithDefault(pub ResponseSorting);

pub struct WeekdaysAndTimezone {pub set: WeekdaySet, pub timezone: Tz}
pub struct TimeRangeAndTimezone {pub range: Range, pub timezone: Tz}
pub struct GraphTypeAndResolution {pub graph_type: GraphTypeEnum, pub resolution: Option<u64>}

// ============================
// ===== FromRequestParts =====
// ============================
impl<S: Send + Sync> FromRequestParts<S> for SessionExtractor
where ApiState: axum::extract::FromRef<S> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut axum::http::request::Parts, state: &S) -> Result<Self, Self::Rejection> {
        let state = ApiState::from_ref(state);

        let auth_header = match parts.headers.get("Authorization") {
            None => {return Err(ApiError::Unauthorized("Missing Authorization header".into()))},
            Some(v) => v
        };

        let header_string = match auth_header.to_str() {
            Ok(v) => v,
            Err(_) => {return Err(ApiError::Unauthorized("Invalid Authorization header".into()))}
        };

        let uuid = match Uuid::from_str(header_string) {
            Ok(v) => v,
            Err(_) => {return Err(ApiError::Unauthorized("Authorization header is not and UUID".into()));}
        };

        return match state.sessions.read().await.contains_key(&uuid) {
            true => Ok(SessionExtractor(get_session_from_uuid(&uuid, &state.sessions).await?)),
            false => {return Err(ApiError::Unauthorized("You don't have permission to access this".into()))}
        }
    }
}

// These need to be explicitely passed with the url
impl<S: Send + Sync> FromRequestParts<S> for StartTs {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Self::from_query(&queries)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for EndTS {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Self::from_query(&queries)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Offset {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Self::from_query(&queries)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Limit {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Self::from_query(&queries)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Timezone {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Self::from_query(&queries)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Resolution {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Self::from_query(&queries)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for ArtistRoles {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Self::from_query(&queries)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for ArtistResponseInclude {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Self::from_query(&queries)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for GraphTypeAndResolution {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        let graph_type = GraphType::from_query(&queries)?.0;
        let resolution = Resolution::from_query(&queries);

        let resolution = match graph_type {
            GraphTypeEnum::Weekly => {
                match resolution {
                    Ok(v) => Ok(Some(v.0)),
                    Err(e) => {
                        match e {
                            ApiError::MissingParameter(_) => Ok(None),
                            _ => Err(e)
                        }
                    }
                }
            },
            _ => {
                Ok(Some(resolution?.0))
            }
        }?;

        return Ok(Self {
            graph_type: GraphType::from_query(&queries)?.0,
            resolution: resolution
        })
    }
}

// These can be ommited in the URL as they have a default value
impl<S: Send + Sync> FromRequestParts<S> for StartTsWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Ok(Self(StartTs::from_query_default(&queries)?.0));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for SortingWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Ok(Self(Sorting::from_query_default(&queries)?.0));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for SortingOrderWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Ok(Self(SortingOrder::from_query_default(&queries)?.0));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for EndTSWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Ok(Self(EndTS::from_query_default(&queries)?.0));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for LimitWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Ok(Self(Limit::from_query_default(&queries)?.0));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for OffsetWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Ok(Self(Offset::from_query_default(&queries)?.0));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for ArtistRolesWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Ok(Self(ArtistRoles::from_query_default(&queries)?.0));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for RangeWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        return Ok(Self(Range {
            start: StartTsWithDefault::from_request_parts(parts, state).await?.0,
            end: EndTSWithDefault::from_request_parts(parts, state).await?.0
        }));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for ResponseFilterWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        return Ok(Self(ResponseFilter {
            offset: OffsetWithDefault::from_request_parts(parts, state).await?.0,
            limit: LimitWithDefault::from_request_parts(parts, state).await?.0
        }));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for ResponseSortingWithDefault {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        return Ok(Self(ResponseSorting {
            sorting: SortingWithDefault::from_request_parts(parts, state).await?.0,
            order: SortingOrderWithDefault::from_request_parts(parts, state).await?.0
        }));
    }
}

impl<S: Send + Sync> FromRequestParts<S> for MakeAWrappedTemplate {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Ok(Self::from_query(&queries)?);
    }
}

// These don't have a default and can be optional
impl<S: Send + Sync> OptionalFromRequestParts<S> for Timezone {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Option<Self>, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        return Timezone::from_query_option(&queries);
    }
}

// WeekdaysAndTimezone will return Some if both weekdays and timezones are passed
// If weekdays is passed but not timezone, it will return an error
impl<S: Send + Sync> OptionalFromRequestParts<S> for WeekdaysAndTimezone {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Option<Self>, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        let weekdays = Weekdays::from_query(&queries);
        let timezone = Timezone::from_query(&queries);

        let weekdays = match weekdays {
            Ok(v) => v,
            Err(e) => {match e {
                ApiError::MissingParameter(_) => return Ok(None),
                _ => return Err(e)
            }}
        };

        let timezone = match timezone {
            Ok(v) => v,
            Err(e) => return Err(e)
        };

        return Ok(Some(Self {set: weekdays.0, timezone: timezone.0}));
    }
}

impl<S: Send + Sync> OptionalFromRequestParts<S> for TimeRangeAndTimezone {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Option<Self>, Self::Rejection> {
        let queries = queries_from_request_parts(parts, state).await?;

        let start_time = StartTime::from_query(&queries);
        let end_time = EndTime::from_query(&queries);
        let timezone = Timezone::from_query(&queries);

        let times = match (start_time, end_time) {
            (Ok(st), Ok(et)) => Some((st, et)),

            (Ok(st), Err(e)) => {
                let et = match e {
                    ApiError::MissingParameter(_) => EndTime::from_query_default(&queries),
                    _ => Err(e)
                }?;

                Some((st, et))
            },

            (Err(e), Ok(et)) => {
                let st = match e {
                    ApiError::MissingParameter(_) => StartTime::from_query_default(&queries),
                    _ => Err(e)
                }?;

                Some((st, et))
            },

            (Err(_), Err(_)) => None
        };

        let result = match times {
            Some(v) => {
                Some((timezone?, v.0, v.1))
            },
            None => None
        };

        return Ok(match result {
            Some(v) => Some(Self {
                range: Range {start: v.1.0, end: v.2.0},
                timezone: v.0.0
            }),
            None => None
        });
    }
}

// ============================
// ======= Query Params =======
// ============================
impl QueryParam for StartTs {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let start = queries.get("a")
            .ok_or_else(|| ApiError::MissingParameter("Missing \"a\" argument (Starting timestamp)".into()))?
            .parse().map_err(|_| ApiError::BadRequest("Failed to parse \"a\" argument".into()))?;

        return Ok(Self(start));
    }
}

impl QueryParam for EndTS {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let end = queries.get("b")
            .ok_or_else(|| ApiError::MissingParameter("Missing \"b\" argument (Ending timestamp)".into()))?
            .parse().map_err(|_| ApiError::BadRequest("Failed to parse \"b\" argument".into()))?;

        return Ok(Self(end));
    }
}

impl QueryParam for StartTime {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let start = queries.get("start_time")
            .ok_or_else(|| ApiError::MissingParameter("Missing \"start_time\" argument (Starting time)".into()))?
            .parse().map_err(|_| ApiError::BadRequest("Failed to parse \"start_time\" argument".into()))?;

        return Ok(Self(start));
    }
}

impl QueryParam for EndTime {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let start = queries.get("end_time")
            .ok_or_else(|| ApiError::MissingParameter("Missing \"end_time\" argument (Ending time)".into()))?
            .parse().map_err(|_| ApiError::BadRequest("Failed to parse \"end_time\" argument".into()))?;

        return Ok(Self(start));
    }
}

impl QueryParam for Timezone {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let timezone = queries.get("tz").ok_or_else(|| {
            ApiError::MissingParameter("No timezone specified".into())
        })?;

        let timezone = timezone.parse().map_err(|_| {
            ApiError::BadRequest("Failed to parse timezone".into())
        })?;

        return Ok(Self(timezone));
    }
}

impl QueryParam for Weekdays {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let weekdays_vec = queries.get("weekdays").ok_or_else(|| ApiError::MissingParameter("Missing weekdays".into()))?
            .split(",")
            .collect::<Vec<&str>>()
            .into_iter().map(|w| { w.parse::<u8>() })
            .collect::<Result<Vec<u8>, <u8 as FromStr>::Err>>().map_err(|_| {ApiError::BadRequest("Invalid string".into())})?
            .into_iter().map(|w| { Weekday::try_from(w) })
            .collect::<Result<Vec<Weekday>, <Weekday as TryFrom<u8>>::Error>>().map_err(|e| {ApiError::BadRequest(format!("Could not convert value to a weekday: {}", e.to_string()).into())})?;

        let mut weekdays = WeekdaySet::EMPTY;

        for weekday in weekdays_vec {
            weekdays.insert(weekday);
        }

        return Ok(Self(weekdays))
    }
}

impl QueryParam for Resolution {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let resolution = queries.get("res").ok_or_else(|| {
            ApiError::MissingParameter("No resolution specified".into())
        })?;

        let resolution: u64 = resolution.parse().map_err(|_| {
            ApiError::BadRequest("Invalid resolution string".into())
        })?;

        return Ok(Self(resolution));
    }
}

impl QueryParam for Offset {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        return Ok(Self(
            queries.get("offset")
                .ok_or_else(|| ApiError::MissingParameter("Missing offset parameter".into()))?
                .parse().map_err(|_| ApiError::BadRequest("Failed to parse offset paramater".into()))?
        ))
    }
}

impl QueryParam for Limit {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        return Ok(Self(
            queries.get("limit")
                .ok_or_else(|| ApiError::MissingParameter("Missing limit parameter".into()))?
                .parse().map_err(|_| ApiError::BadRequest("Failed to parse limit paramater".into()))?
        ))
    }
}

impl QueryParam for ArtistRoles {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let artist_strings: Vec<&str> = queries.get("type")
            .ok_or_else(|| ApiError::MissingParameter("Artist type(s) not specified".into()))?
            .split(",").collect();

        return Ok(Self(ArtistRole::from(artist_strings)))
    }
}

impl QueryParam for MakeAWrappedTemplate {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let template = queries.get("template").ok_or_else(|| {
            ApiError::MissingParameter("Template not specified".into())
        })?;

        return Ok(Self(template.clone()));
    }
}

impl QueryParam for ArtistResponseInclude {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let includes: Vec<&str> = queries.get("include")
            .ok_or_else(|| ApiError::MissingParameter("'include' not specified.".into()))?
            .split(",").collect();

        let mut result = ArtistResponseType::empty();

        for include in includes {
            match include {
                "albums" => {result.insert(ArtistResponseType::ALBUMS);}
                "tracks" => {result.insert(ArtistResponseType::TRACKS);}
                v => {
                    return Err(ApiError::BadRequest(
                        format!("{} on 'include' parameter is not valid", v)));
                }
            }
        }

        return Ok(Self(result))
    }
}

impl QueryParam for GraphType {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let graph_type: &str = queries.get("graph_type")
            .ok_or_else(|| ApiError::MissingParameter("'graph_type' not specified.".into()))?;

        let result = match graph_type {
            "all_time" => GraphTypeEnum::AllTime,
            "daily" => GraphTypeEnum::Daily,
            "weekly" => GraphTypeEnum::Weekly,
            "hourly" => GraphTypeEnum::Hourly,
            "monthly" => GraphTypeEnum::Monthly,
            "yearly" => GraphTypeEnum::Yearly,
            v => {
                return Err(ApiError::BadRequest(
                    format!("{} on 'graph_type' parameter is not valid", v)));
            }
        };

        return Ok(Self(result))
    }
}

impl QueryParam for Sorting {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let graph_type: &str = queries.get("sort")
            .ok_or_else(|| ApiError::MissingParameter("'sort' not specified.".into()))?;

        let result = match graph_type {
            "recent" => analysis::Sorting::Recent,
            "play_time" => analysis::Sorting::PlayTime,
            "play_count" => analysis::Sorting::PlayCount,
            v => {
                return Err(ApiError::BadRequest(
                    format!("{} on 'sort' parameter is not valid", v)));
            }
        };

        return Ok(Self(result))
    }
}

impl QueryParam for SortingOrder {
    fn from_query(queries: &HashMap<String, String>) -> Result<Self, ApiError> {
        let graph_type: &str = queries.get("order")
            .ok_or_else(|| ApiError::MissingParameter("'order' not specified.".into()))?;

        let result = match graph_type {
            "asc" => analysis::SortingOrder::Ascending,
            "desc" => analysis::SortingOrder::Descending,
            v => {
                return Err(ApiError::BadRequest(
                    format!("{} on 'order' parameter is not valid", v)));
            }
        };

        return Ok(Self(result))
    }
}

// ============================
// ====== Param Defaults ======
// ============================
impl Default for Weekdays {fn default() -> Self {return Self(WeekdaySet::ALL)}}
impl Default for StartTs {fn default() -> Self {return Self(u64::MIN)}}
impl Default for EndTS {fn default() -> Self {return Self(u64::MAX)}}
impl Default for StartTime {fn default() -> Self {return Self(0)}}
impl Default for EndTime {fn default() -> Self {return Self(86399)}}
impl Default for Limit {fn default() -> Self {return Self(usize::MAX)}}
impl Default for Offset {fn default() -> Self {return Self(usize::MIN)}}
impl Default for ArtistRoles {fn default() -> Self {return Self(ArtistRole::ARTIST)}}
impl Default for Sorting {fn default() -> Self {return Self(analysis::Sorting::PlayTime)}}
impl Default for SortingOrder {fn default() -> Self {return Self(analysis::SortingOrder::Descending)}}

// ============================
// ========== Other ===========
// ============================
impl Range {
    pub fn contains(&self, other: u64) -> bool {
        return (self.start <= other) && (self.end >= other);
    }
}

impl ResponseFilter {
    pub fn select<'a, T>(&self, response: Vec<T>) -> Vec<T> {
        return response.into_iter().skip(self.offset).take(self.limit).collect();
    }
}

impl ResponseSorting {
    pub fn sort<T>(&self, response: Vec<Stats<T>>) -> Vec<Stats<T>> {
        return response.sort(&self.sorting, &self.order);
    }
}

// ==== FUNCTIONS =====
async fn get_session_from_uuid(uuid: &Uuid, sessions: &Sessions) -> Result<RwLockLoginSession, ApiError> {
    let session = sessions.read().await;

    let result = match session.get(uuid) {
        Some(v) => v,
        None => {
            return Err(ApiError::Internal("Could not find token".into()));
        }
    };

    return Ok(result.clone());
}

pub async fn queries_from_request_parts<S: Send + Sync>(parts: &mut Parts, state: &S) -> Result<HashMap<String, String>, ApiError> {
    let Query(queries) = Query::<HashMap<String, String>>::from_request_parts(parts, state)
        .await.map_err(|e| ApiError::BadRequest(format!("Invalid queries: {}", e)))?;

    return Ok(queries)
}
