use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct WebhookPayload {
    pub(crate) object: String,
    pub(crate) entry: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Entry {
    pub(crate) id: String,
    pub(crate) changes: Vec<Change>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Change {
    pub(crate) field: String,
    pub(crate) value: ChangeValue,
}

/// Carries either `messages` or `statuses`, depending on the event.
#[derive(Debug, Deserialize)]
pub(crate) struct ChangeValue {
    pub(crate) metadata: Option<Metadata>,
    #[serde(default)]
    pub(crate) contacts: Vec<Contact>,
    #[serde(default)]
    pub(crate) messages: Vec<IncomingMessage>,
    #[serde(default)]
    pub(crate) statuses: Vec<MessageStatus>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Metadata {
    pub(crate) display_phone_number: String,
    pub(crate) phone_number_id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Contact {
    pub(crate) wa_id: Option<String>,
    pub(crate) profile: Option<Profile>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Profile {
    pub(crate) name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct IncomingMessage {
    pub(crate) id: String,
    pub(crate) from: String,
    pub(crate) timestamp: String,
    #[serde(flatten)]
    pub(crate) content: MessageContent,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum MessageContent {
    Text {
        text: IncomingText,
    },
    Interactive {
        interactive: InteractiveReply,
    },
    /// An emoji reaction to one of our messages.
    Reaction,
    /// Any type we don't handle yet, such as image or location.
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Deserialize)]
pub(crate) struct IncomingText {
    pub(crate) body: String,
}

/// What the customer picked from a button or list message.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum InteractiveReply {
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
pub(crate) struct Selection {
    pub(crate) id: String,
    pub(crate) title: String,
}

/// Delivery update for a message we sent.
#[derive(Debug, Deserialize)]
pub(crate) struct MessageStatus {
    pub(crate) id: String,
    pub(crate) status: String,
    pub(crate) timestamp: String,
}
