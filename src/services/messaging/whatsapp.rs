// send text
//
// send menu
//
// send template
//
// mark as read
//
//

use std::env;

use reqwest::Result;
use serde::{Deserialize, Serialize};

use crate::services::messaging::{
    api::API,
    message_types::{Text, TextBody},
};

const MESSAGING_PRODUCT: &str = "whatsapp";

struct WaMsg {
    api: API,
}

// enum OutgoingMsg {
//     Text {
//         body: String,
//         preview_url: Option<bool>,
//     },
// }

// struct Message {
//     messaging_product: String,
//     to: String,
// }
//

#[derive(Debug, Serialize, Deserialize)]
struct Ids {
    id: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct TextOutput {
    messages: Vec<Ids>,
}

impl WaMsg {
    fn init() -> Self {
        let api = API::new();

        Self { api }
    }

    async fn send_text(&self, to: &str, body: String) -> Result<()> {
        let url = format!(
            "{}/messages",
            env::var("WA_PHONE_ID").expect("WA_PHONE_ID should be present")
        );

        let data = &self
            .api
            .post::<TextOutput, Text>(
                &url,
                &Text {
                    to: to.to_string(),
                    messaging_product: MESSAGING_PRODUCT.to_string(),
                    text: TextBody {
                        body,
                        preview_url: None,
                    },
                    c_type: "text".to_string(),
                },
            )
            .await?;

        Ok(())
    }
}
