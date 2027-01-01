use reqwest::Result;
use serde::{Deserialize, Serialize};

use crate::{
    config::Env,
    services::messaging::{
        api::API,
        message_types::{Interactive, InteractiveMsg, MarkRead, Text},
    },
};

// TODO: send menu, send template

pub(crate) struct WaMsg {
    api: API,
    messages_url: String,
}

#[derive(Debug, Deserialize)]
struct MessageId {
    id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SendResponse {
    messages: Vec<MessageId>,
}

impl SendResponse {
    /// ID of the sent message, used to match delivery and read webhooks.
    pub(crate) fn message_id(&self) -> Option<&str> {
        self.messages.first().map(|message| message.id.as_str())
    }
}

#[derive(Debug, Deserialize)]
pub struct MarkReadResponse {
    pub(crate) success: bool,
}

impl WaMsg {
    pub(crate) fn init() -> Self {
        Self {
            api: API::new(),
            messages_url: format!("{}/messages", Env::init().wa_phone_id),
        }
    }

    /// Send any message and return its ID. Success means accepted, not delivered.
    async fn send<B: Serialize>(&self, message: &B) -> Result<SendResponse> {
        self.api.post(&self.messages_url, message).await
    }

    /// Only works within 24 hours of the user's last message.
    pub(crate) async fn send_text(&self, to: &str, body: &str) -> Result<SendResponse> {
        self.send(&Text::new(to, body)).await
    }

    pub(crate) async fn mark_as_read(&self, message_id: &str) -> Result<MarkReadResponse> {
        self.api
            .post(&self.messages_url, &MarkRead::new(message_id))
            .await
    }

    // pub(crate) async fn send_interactive(
    //     &self,
    //     to: &str,
    //     interactive: Interactive,
    // ) -> Result<SendResponse> {
    //     self.send(&InteractiveMsg::new(to, interactive)).await
    // }

    // TODO: Remove and use send_interactive
    pub(crate) async fn send_list_menu(&self, to: &str) -> Result<SendResponse> {
        self.send(&InteractiveMsg::new(to, Interactive::build_list()))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_message_id_from_send_response() {
        let response: SendResponse = serde_json::from_value(json!({
            "messaging_product": "whatsapp",
            "contacts": [{ "input": "15551234567", "wa_id": "15551234567" }],
            "messages": [{ "id": "wamid.abc" }]
        }))
        .unwrap();

        assert_eq!(response.message_id(), Some("wamid.abc"));
    }
}
