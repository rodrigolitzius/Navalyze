use std::collections::HashMap;

use chrono::{DateTime, Datelike};
use chrono_tz::Tz;

use crate::analysis::time::insert_bin;

pub fn group(
    data: &Vec<(DateTime<Tz>, f64)>
) -> HashMap<u64, f64> {
    let years: Vec<i64> = data.iter().map(|f| f.0.year() as i64).collect();

    let min = years.iter().min().unwrap_or(&0);
    let max = years.iter().max().unwrap_or(&0);

    let num_years = (max - min) + 1;

    let values: Vec<(u64, f64)> = data.iter().map(|d| {
        let year = (d.0.year() as i64 - min) as u64;
        (year, d.1)
    }).collect();

    return insert_bin(num_years as f64, (num_years-1) as f64, &values)
        .unwrap_or(values)
        .into_iter()
        .map(|t| (t.0 + (*min as u64), t.1))
        .collect();
}
