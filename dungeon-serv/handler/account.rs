use anyhow::Context;
use axum::extract::{Json, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use crate::handler::Result;
use crate::service::{Account, Hashing};

#[derive(Debug, Deserialize)]
pub struct SignUpReq {
    username: String,
    password: String,
    email: String,
}

#[derive(Debug, Serialize)]
pub struct SignUpResp {}

pub async fn sign_up(
    State(play): State<Account>,
    State(hash): State<Hashing>,
    Json(body): Json<SignUpReq>,
    // TypedHeader(ua): TypedHeader<UserAgent>,
) -> Result<(StatusCode, Json<SignUpResp>)> {
    let hash = hash.create_hash(&body.password).context("hashing error")?;
    let response = SignUpResp {};
    Ok((StatusCode::OK, Json(response)))
}

#[derive(Debug, Deserialize)]
pub struct SignInReq {
    username_or_email: String,
    password: String,
}

#[derive(Debug, Serialize)]
pub struct SignInResp {}

pub async fn sign_in(
    State(play): State<Account>,
    Json(body): Json<SignInReq>,
) -> Result<(StatusCode, Json<SignInResp>)> {
    let response = SignInResp {};
    Ok((StatusCode::OK, Json(response)))
}

#[derive(Debug, Deserialize)]
pub struct SignOutReq {}

#[derive(Debug, Serialize)]
pub struct SignOutResp {}

pub async fn sign_out(
    State(play): State<Account>,
    Json(body): Json<SignOutReq>,
) -> Result<(StatusCode, Json<SignOutResp>)> {
    let response = SignOutResp {};
    Ok((StatusCode::OK, Json(response)))
}

#[derive(Debug, Deserialize)]
pub struct ActivateReq {
    token: String,
}

#[derive(Debug, Serialize)]
pub struct ActivateResp {}

pub async fn activate(
    State(play): State<Account>,
    Json(body): Json<ActivateReq>,
) -> Result<(StatusCode, Json<ActivateResp>)> {
    let response = ActivateResp {};
    Ok((StatusCode::OK, Json(response)))
}

#[derive(Debug, Deserialize)]
pub struct DeactivateReq {
    password: String,
}

#[derive(Debug, Serialize)]
pub struct DeactivateResp {}

pub async fn deactivate(
    State(play): State<Account>,
    Json(body): Json<DeactivateReq>,
) -> Result<(StatusCode, Json<DeactivateResp>)> {
    let response = DeactivateResp {};
    Ok((StatusCode::OK, Json(response)))
}
