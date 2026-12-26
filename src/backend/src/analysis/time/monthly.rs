use std::collections::HashMap;

use chrono::{DateTime, Datelike};
use chrono_tz::Tz;

use crate::analysis::time::insert_bin;

pub fn group(
    data: &Vec<(DateTime<Tz>, f64)>
) -> HashMap<u64, f64> {
    let values: Vec<(u64, f64)> = data.iter().map(|d| {
        let month = d.0.month() as u64;
        (month, d.1)
    }).collect();

    let max_month = values.iter().max_by(|a,b| {a.0.cmp(&b.0)}).unwrap_or(&(0u64, 0.0)).0;

    return insert_bin(max_month as f64, max_month as f64, &values)
        .unwrap_or(values)
        .into_iter().collect();
}
