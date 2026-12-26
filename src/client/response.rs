use reqwest::{Response, StatusCode};
use serde::{Deserialize, de::DeserializeOwned};

use crate::prelude::*;

#[derive(Deserialize)]
pub struct DetectedLanguage
{
    pub language: String,
}

#[derive(Deserialize)]
struct ErrorBody
{
    error: String,
}

pub async fn read_json<T: DeserializeOwned>(response: Response) -> Result<T>
{
    let body = check_status(response).await?.bytes().await?;

    Ok(serde_json::from_slice(&body)?)
}

pub async fn read_text(response: Response) -> Result<String>
{
    Ok(check_status(response).await?.text().await?)
}

pub async fn read_health(response: Response) -> Result<Health>
{
    if response.status() == StatusCode::SERVICE_UNAVAILABLE
    {
        return Ok(Health::LoadingModel);
    }

    check_status(response).await?;

    Ok(Health::Ready)
}

async fn check_status(response: Response) -> Result<Response>
{
    let status = response.status();

    if status.is_success()
    {
        return Ok(response);
    }

    Err(Error::Server {
        status: status.as_u16(),
        message: error_message(&response.text().await?),
    })
}

/// Errors are sent either as JSON or as plain text, depending on where the server raised them.
fn error_message(body: &str) -> String
{
    serde_json::from_str::<ErrorBody>(body)
        .map_or_else(|_| body.trim().to_owned(), |body| body.error)
}
