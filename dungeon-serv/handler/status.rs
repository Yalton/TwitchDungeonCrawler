use axum::extract::{Json, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use crate::handler::Result;
use crate::service::{Account, Dungeon};

#[derive(Debug, Deserialize)]
pub struct StatusReq {}

#[derive(Debug, Serialize)]
pub struct StatusResp {}

pub async fn status(
    State(play): State<Account>,
    State(game): State<Dungeon>,
    Json(body): Json<StatusReq>,
) -> Result<(StatusCode, Json<StatusResp>)> {
    let response = StatusResp {};
    Ok((StatusCode::OK, Json(response)))
}
