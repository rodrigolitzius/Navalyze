pub mod prelude {
    pub use crate::{
        handlers::*,
        handlers::extract::{RangeWithDefault, ResponseFilterWithDefault, WeekdaysAndTimezone, TimeRangeAndTimezone, SessionExtractor, ResponseSortingWithDefault},
        navidrome::interface::scrobble::ScrobbleWithSongFilter,
        analysis::tracks::TrackData
    };
}

pub mod artist;
pub mod album;
pub mod track;
pub mod playlist;
