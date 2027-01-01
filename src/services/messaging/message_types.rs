use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TextBody {
    pub body: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_url: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Text {
    pub messaging_product: String,
    pub to: String,
    pub text: TextBody,
    #[serde(alias = "type")]
    pub c_type: String, // alias for type
}

// pub enum MsgType {
//     Text,
// }
