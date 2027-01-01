use serde::{Deserialize, Serialize};

const MESSAGING_PRODUCT: &str = "whatsapp";

// Types to add: image, template, document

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

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Interactive {
    Button {
        body: InteractiveBody,
        action: ButtonAction,
    },
    List {
        body: InteractiveBody,
        action: ListAction,
    },
}

#[derive(Debug, Serialize, Deserialize)]
struct Menu {
    id: String,
    title: String,
    price: u16,
}

impl Interactive {
    // TODO: this function should accept a menu(menu: Vec<Menu>)
    pub(crate) fn build_list() -> Interactive {
        let menu: Vec<Menu> = vec![
            Menu {
                id: "rice".into(),
                title: "Jollof rice".into(),
                price: 2500,
            },
            Menu {
                id: "chicken".into(),
                title: "Grilled chicken".into(),
                price: 3000,
            },
            Menu {
                id: "juice".into(),
                title: "Orange juice".into(),
                price: 1000,
            },
        ];

        let rows = menu
            .into_iter()
            .map(|p| Row {
                description: Some(format!("{}", p.price)), // TODO: use currency formatter
                id: p.id,
                title: p.title,
            })
            .collect::<Vec<Row>>();

        Interactive::List {
            body: InteractiveBody {
                text: "Welcome! What would you like today?".into(),
            },
            action: ListAction {
                button: "View Menu".into(),
                sections: vec![Section {
                    title: Some("Our Menu".into()), // category(max 20 characters)
                    rows,
                }],
            },
        }
    }
}

#[derive(Debug, Serialize)]
pub struct InteractiveBody {
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct ButtonAction {
    pub buttons: Vec<Button>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Button {
    Reply { reply: Reply },
}

#[derive(Debug, Serialize)]
pub struct Reply {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Serialize)]
pub struct ListAction {
    /// Label of the button that opens the list.
    pub button: String,
    pub sections: Vec<Section>,
}

#[derive(Debug, Serialize)]
pub struct Section {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub rows: Vec<Row>,
}

#[derive(Debug, Serialize)]
pub struct Row {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct InteractiveMsg {
    pub messaging_product: String,
    pub to: String,
    #[serde(rename = "type")]
    pub c_type: String,
    pub interactive: Interactive,
}

impl InteractiveMsg {
    /// Builds the payload for a reply button or list message.
    pub fn new(to: impl Into<String>, interactive: Interactive) -> Self {
        Self {
            messaging_product: MESSAGING_PRODUCT.to_string(),
            to: to.into(),
            c_type: "interactive".to_string(),
            interactive,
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

    #[test]
    fn button_payload_matches_cloud_api_format() {
        let interactive = Interactive::Button {
            body: InteractiveBody {
                text: "Confirm your order?".into(),
            },
            action: ButtonAction {
                buttons: vec![Button::Reply {
                    reply: Reply {
                        id: "confirm".into(),
                        title: "Confirm".into(),
                    },
                }],
            },
        };
        let payload =
            serde_json::to_value(InteractiveMsg::new("15551234567", interactive)).unwrap();

        assert_eq!(
            payload,
            json!({
                "messaging_product": "whatsapp",
                "to": "15551234567",
                "type": "interactive",
                "interactive": {
                    "type": "button",
                    "body": { "text": "Confirm your order?" },
                    "action": {
                        "buttons": [
                            { "type": "reply", "reply": { "id": "confirm", "title": "Confirm" } }
                        ]
                    }
                }
            })
        );
    }

    #[test]
    fn list_payload_matches_cloud_api_format() {
        let interactive = Interactive::List {
            body: InteractiveBody {
                text: "Today's menu".into(),
            },
            action: ListAction {
                button: "View menu".into(),
                sections: vec![Section {
                    title: None,
                    rows: vec![
                        Row {
                            id: "jollof".into(),
                            title: "Jollof rice".into(),
                            description: Some("With chicken".into()),
                        },
                        Row {
                            id: "water".into(),
                            title: "Water".into(),
                            description: None,
                        },
                    ],
                }],
            },
        };
        let payload =
            serde_json::to_value(InteractiveMsg::new("15551234567", interactive)).unwrap();

        assert_eq!(
            payload,
            json!({
                "messaging_product": "whatsapp",
                "to": "15551234567",
                "type": "interactive",
                "interactive": {
                    "type": "list",
                    "body": { "text": "Today's menu" },
                    "action": {
                        "button": "View menu",
                        "sections": [{
                            "rows": [
                                {
                                    "id": "jollof",
                                    "title": "Jollof rice",
                                    "description": "With chicken"
                                },
                                { "id": "water", "title": "Water" }
                            ]
                        }]
                    }
                }
            })
        );
    }
}
