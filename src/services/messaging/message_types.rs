use serde::Serialize;

const MESSAGING_PRODUCT: &str = "whatsapp";

#[derive(Debug, Serialize)]
pub struct TextBody {
    pub body: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_url: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct Text {
    pub messaging_product: String,
    pub to: String,
    pub text: TextBody,
    #[serde(rename = "type")]
    pub c_type: String, // `type` is a reserved keyword in Rust
}

impl Text {
    /// Builds the payload for a plain text message.
    pub fn new(to: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            messaging_product: MESSAGING_PRODUCT.to_string(),
            to: to.into(),
            c_type: "text".to_string(),
            text: TextBody {
                body: body.into(),
                preview_url: None,
            },
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MarkRead {
    pub messaging_product: String,
    pub status: String,
    pub message_id: String,
}

impl MarkRead {
    /// Builds the payload that marks a received message as read.
    pub fn new(message_id: impl Into<String>) -> Self {
        Self {
            messaging_product: MESSAGING_PRODUCT.to_string(),
            status: "read".to_string(),
            message_id: message_id.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn text_payload_matches_cloud_api_format() {
        let payload = serde_json::to_value(Text::new("15551234567", "hello")).unwrap();

        assert_eq!(
            payload,
            json!({
                "messaging_product": "whatsapp",
                "to": "15551234567",
                "type": "text",
                "text": { "body": "hello" }
            })
        );
    }

    #[test]
    fn mark_read_payload_matches_cloud_api_format() {
        let payload = serde_json::to_value(MarkRead::new("wamid.abc")).unwrap();

        assert_eq!(
            payload,
            json!({
                "messaging_product": "whatsapp",
                "status": "read",
                "message_id": "wamid.abc"
            })
        );
    }
}
