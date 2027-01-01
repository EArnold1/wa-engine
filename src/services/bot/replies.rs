use crate::services::{
    bot::payload::{IncomingMessage, InteractiveReply, MessageContent},
    menu::{MenuItem, MenuService, format_naira},
    messaging::{
        message_types::{Interactive, InteractiveBody, ListAction, Row, Section},
        whatsapp::WaMsg,
    },
};

#[derive(Debug, PartialEq)]
enum Reply {
    Menu,
    Text(String),
}

/// Marks a message as read and replies to it. Errors are logged so that one
/// bad message doesn't stop the rest.
pub(crate) async fn handle_message(wa: &WaMsg, menu: &MenuService, message: &IncomingMessage) {
    println!("[message] {}", message.id);

    // TODO: skip message IDs already handled, Meta can send an event twice
    if let Err(error) = wa.mark_as_read(&message.id).await {
        eprintln!("Could not mark {} as read: {error}", message.id);
    }

    let result = match reply_to(&message.content) {
        Some(Reply::Menu) => {
            wa.send_interactive(&message.from, menu_list(menu.items()))
                .await
        }
        Some(Reply::Text(text)) => wa.send_text(&message.from, &text).await,
        None => return,
    };

    if let Err(error) = result {
        eprintln!("Could not reply to {}: {error}", message.id);
    }
}

/// Decides what to send back. `None` means no reply.
fn reply_to(content: &MessageContent) -> Option<Reply> {
    let menu_triggers = ["hi", "hello", "menu"];
    match content {
        MessageContent::Text { text } => {
            let body = text.body.to_lowercase();
            if menu_triggers.contains(&body.trim()) {
                Some(Reply::Menu)
            } else {
                Some(Reply::Text("Send 'menu' to see our menu".to_string()))
            }
        }
        MessageContent::Interactive { interactive } => match interactive {
            InteractiveReply::ButtonReply {
                button_reply: selection,
            }
            | InteractiveReply::ListReply {
                list_reply: selection,
            } => Some(Reply::Text(format!("You selected {}.", selection.title))),
            InteractiveReply::Unsupported => None,
        },
        MessageContent::Reaction => None,
        MessageContent::Unsupported => Some(Reply::Text(
            "Sorry, I can't read that yet. Send a 'menu' to see the menu.".to_string(),
        )),
    }
}

/// Turns dishes into a list message. Meta allows at most 10 rows per message.
fn menu_list(items: &[MenuItem]) -> Interactive {
    let rows = items
        .iter()
        .map(|item| Row {
            id: item.id.clone(),
            title: item.title.clone(),
            description: Some(format_naira(item.price)),
        })
        .collect();

    Interactive::List {
        body: InteractiveBody {
            text: "Welcome! What would you like today?".into(),
        },
        action: ListAction {
            button: "View Menu".into(),
            sections: vec![Section {
                title: Some("Our Menu".into()),
                rows,
            }],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn reply_for(mut content: Value) -> Option<Reply> {
        content["id"] = json!("wamid.abc");
        content["from"] = json!("15551234567");
        content["timestamp"] = json!("1");
        let message: IncomingMessage = serde_json::from_value(content).unwrap();
        reply_to(&message.content)
    }

    #[test]
    fn text_gets_the_menu() {
        let reply = reply_for(json!({ "type": "text", "text": { "body": "hi" } }));
        assert_eq!(reply, Some(Reply::Menu));
    }

    #[test]
    fn menu_list_shows_every_dish_with_its_price() {
        let menu = MenuService::new();
        let list = serde_json::to_value(menu_list(menu.items())).unwrap();
        let rows = list["action"]["sections"][0]["rows"].as_array().unwrap();

        assert_eq!(rows.len(), menu.items().len());
        assert_eq!(
            rows[0],
            json!({ "id": "rice", "title": "Jollof rice", "description": "₦2,500" })
        );
    }

    #[test]
    fn selections_are_confirmed() {
        for kind in ["list_reply", "button_reply"] {
            let reply = reply_for(json!({
                "type": "interactive",
                "interactive": { "type": kind, kind: { "id": "rice", "title": "Jollof rice" } }
            }));
            assert_eq!(reply, Some(Reply::Text("You selected Jollof rice.".into())));
        }
    }

    #[test]
    fn reactions_are_ignored_and_other_types_get_a_hint() {
        let reaction = json!({ "type": "reaction", "reaction": { "emoji": "x" } });
        let image = json!({ "type": "image", "image": { "id": "1" } });

        assert_eq!(reply_for(reaction), None);
        assert!(matches!(reply_for(image), Some(Reply::Text(_))));
    }
}
