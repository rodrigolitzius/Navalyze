pub mod time;
pub mod tracks;
pub mod albums;
pub mod artists;
pub mod playlists;
pub mod stats;
pub mod genres;
pub mod distribution;

pub mod group;

use serde::Serialize;

pub enum Sorting {
    PlayCount, PlayTime, Recent
}

pub enum SortingOrder {
    Descending, Ascending
}

#[derive(Serialize)]
pub struct StatsData {
    pub played_hours: f64,
    pub plays: u64,
    pub latest_timestamp: u64
}

#[derive(Serialize)]
pub struct Stats<T> {
    #[serde(flatten)]
    pub data: T,
    pub stats: StatsData
}

pub trait StatsExt<T>: Sized {
    fn sort(self, sorting: &Sorting, order: &SortingOrder) -> Self;
}

impl<T> StatsExt<T> for Vec<Stats<T>> {
    fn sort(mut self, sorting: &Sorting, order: &SortingOrder) -> Self {
        match sorting {
            Sorting::PlayCount => self.sort_by(|a, b| { b.stats.plays.cmp(&a.stats.plays)}),
            Sorting::PlayTime => self.sort_by(|a, b| { b.stats.played_hours.total_cmp(&a.stats.played_hours)}),
            Sorting::Recent => self.sort_by(|a, b| { b.stats.latest_timestamp.cmp(&a.stats.latest_timestamp)})
        };

        match order {
            SortingOrder::Ascending => self.reverse(),
            SortingOrder::Descending => {}
        }

        return self;
    }
}
