use std::env;

use actix_web::{HttpRequest, HttpResponse, Responder, get, post, web};
use hmac::{Hmac, KeyInit, Mac};
use serde::Deserialize;
use sha2::Sha256;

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

#[derive(Debug, Deserialize)]
pub(crate) struct WebhookPayload {
    object: String,
    entry: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    changes: Vec<Change>,
}

#[derive(Debug, Deserialize)]
struct Change {
    field: String,
    value: ChangeValue,
}

/// Carries either `messages` or `statuses`, depending on the event.
#[derive(Debug, Deserialize)]
struct ChangeValue {
    metadata: Option<Metadata>,
    #[serde(default)]
    contacts: Vec<Contact>,
    #[serde(default)]
    messages: Vec<IncomingMessage>,
    #[serde(default)]
    statuses: Vec<MessageStatus>,
}

#[derive(Debug, Deserialize)]
struct Metadata {
    display_phone_number: String,
    phone_number_id: String,
}

#[derive(Debug, Deserialize)]
struct Contact {
    wa_id: Option<String>,
    profile: Option<Profile>,
}

#[derive(Debug, Deserialize)]
struct Profile {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct IncomingMessage {
    id: String,
    from: String,
    timestamp: String,
    #[serde(flatten)]
    content: MessageContent,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum MessageContent {
    Text {
        text: IncomingText,
    },
    Interactive {
        interactive: InteractiveReply,
    },
    /// Any type we don't handle yet, such as image or location.
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Deserialize)]
struct IncomingText {
    body: String,
}

/// What the customer picked from a button or list message.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum InteractiveReply {
    ButtonReply {
        button_reply: Selection,
    },
    ListReply {
        list_reply: Selection,
    },
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Deserialize)]
struct Selection {
    id: String,
    title: String,
}

/// Delivery update for a message we sent.
#[derive(Debug, Deserialize)]
struct MessageStatus {
    id: String,
    status: String,
    timestamp: String,
}

/// Meta calls this once, when you save the webhook URL in the dashboard.
#[get("/webhook")]
pub(crate) async fn verify(query: web::Query<VerifyQuery>) -> impl Responder {
    if query.mode == "subscribe"
        && query.verify_token == env::var("VERIFY_TOKEN").expect("VERIFY_TOKEN should be present")
    {
        HttpResponse::Ok().body(query.challenge.clone())
    } else {
        HttpResponse::Forbidden().finish()
    }
}

/// Meta calls this for every incoming message and status update.
#[post("/webhook")]
pub(crate) async fn receive(req: HttpRequest, body: web::Bytes) -> impl Responder {
    let app_secret = env::var("APP_SECRET").expect("APP_SECRET should be present");

    let signature = req
        .headers()
        .get("X-Hub-Signature-256")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();

    if !is_from_meta(&body, signature, &app_secret) {
        return HttpResponse::Unauthorized().finish();
    }

    match serde_json::from_slice::<WebhookPayload>(&body) {
        Ok(_payload) => { /* TODO: handle messages and statuses */ }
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
