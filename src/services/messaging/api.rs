use std::time::Duration;

use crate::config::{BASE_URL, Env};
use axum::http::{HeaderMap, HeaderValue};
use reqwest::{Result, header::AUTHORIZATION};
use serde::{Serialize, de::DeserializeOwned};

pub(crate) struct API {
    client: reqwest::Client,
    headers: HeaderMap<HeaderValue>,
}

impl API {
    pub(crate) fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("failed to build HTTP client");
        let mut headers = HeaderMap::new();

        headers.insert(
            AUTHORIZATION,
            format!("Bearer {}", Env::init().wa_token).parse().unwrap(),
        );
        Self { client, headers }
    }

    pub(crate) async fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        self.client
            .get(format!("{}/{}", BASE_URL, url))
            .headers(self.headers.clone())
            .send()
            .await?
            .error_for_status()?
            .json::<T>()
            .await
    }

    pub(crate) async fn post<T, B>(&self, url: &str, body: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        self.client
            .post(format!("{}/{}", BASE_URL, url))
            .headers(self.headers.clone())
            .json(body)
            .send()
            .await?
            .error_for_status()?
            .json::<T>()
            .await
    }
}
