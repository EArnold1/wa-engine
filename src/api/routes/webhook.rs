use std::env;

use actix_web::{HttpRequest, HttpResponse, Responder, get, post, rt, web};
use hmac::{Hmac, KeyInit, Mac};
use serde::Deserialize;
use sha2::Sha256;

use crate::services::{
    bot::{parser::handle_payload, payload::WebhookPayload},
    messaging::whatsapp::WaMsg,
};

/// Query params Meta sends when verifying the webhook URL.
#[derive(Debug, Deserialize)]
pub(crate) struct VerifyQuery {
    #[serde(rename = "hub.mode")]
    mode: String,
    #[serde(rename = "hub.verify_token")]
    verify_token: String,
    #[serde(rename = "hub.challenge")]
    challenge: String,
}

/// Meta calls this once, when you save the webhook URL in the dashboard.
#[get("/webhook")]
pub(crate) async fn verify(query: web::Query<VerifyQuery>) -> impl Responder {
    if query.mode == "subscribe"
        && query.verify_token
            == env::var("WA_VERIFY_TOKEN").expect("VERIFY_TOKEN should be present")
    {
        HttpResponse::Ok().body(query.challenge.clone())
    } else {
        HttpResponse::Forbidden().finish()
    }
}

/// Meta calls this for every incoming message and status update.
#[post("/webhook")]
pub(crate) async fn receive(
    req: HttpRequest,
    body: web::Bytes,
    wa: web::Data<WaMsg>,
) -> impl Responder {
    let app_secret = env::var("WA_APP_SECRET").expect("APP_SECRET should be present");

    let signature = req
        .headers()
        .get("X-Hub-Signature-256")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();

    if !is_from_meta(&body, signature, &app_secret) {
        return HttpResponse::Unauthorized().finish();
    }

    match serde_json::from_slice::<WebhookPayload>(&body) {
        // Reply first: Meta retries slow webhooks.
        Ok(payload) => {
            rt::spawn(async move { handle_payload(&wa, payload).await });
        }
        Err(error) => eprintln!("Webhook failed: {error}"),
    }

    HttpResponse::Ok().finish()
}

/// Checks `X-Hub-Signature-256` against the raw, unparsed request body.
fn is_from_meta(body: &[u8], signature: &str, app_secret: &str) -> bool {
    let Some(signature) = signature.strip_prefix("sha256=") else {
        return false;
    };
    let Ok(signature) = hex::decode(signature) else {
        return false;
    };

    let mut mac = Hmac::<Sha256>::new_from_slice(app_secret.as_bytes())
        .expect("HMAC accepts a key of any length");
    mac.update(body);
    mac.verify_slice(&signature).is_ok() // constant-time comparison
}
