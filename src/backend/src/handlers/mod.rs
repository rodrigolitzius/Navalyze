pub mod time;
pub mod other;
pub mod single;
pub mod most_played;
pub mod extract;
pub mod distribution;
pub mod make_a_wrapped;
// pub mod responses;

use std::collections::{HashMap, HashSet};
use tokio::sync::RwLock;
use serde::{Deserialize};
use serde_json::json;
use uuid::Uuid;

use axum::{
    extract::{Query, Json, State, Path},
    http::{StatusCode, HeaderMap},
    body::Bytes
};

use crate::{
    api::{ApiState, LoginSession, error::*},
    analysis::Stats
};

#[derive(Deserialize)]
pub struct RawLoginRequest {
    pub username: String,
    pub password: String,
    pub url: String
}

#[derive(Deserialize)]
#[derive(Clone)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub url: String
}

impl From<RawLoginRequest> for LoginRequest {
    fn from(value: RawLoginRequest) -> Self {
        return LoginRequest {
            username: value.username,
            password: value.password,
            url: value.url.trim_end_matches('/').to_string()
        };
    }
}
