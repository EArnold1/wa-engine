use crate::services::{
    bot::{payload::WebhookPayload, replies::handle_message},
    menu::MenuService,
    messaging::whatsapp::WaMsg,
};

/// Handles every message and status update in a webhook payload.
pub(crate) async fn handle_payload(wa: &WaMsg, menu: &MenuService, payload: WebhookPayload) {
    let changes = payload
        .entry
        .into_iter()
        .flat_map(|entry| entry.changes)
        .filter(|change| change.field == "messages");

    for change in changes {
        for status in &change.value.statuses {
            if status.status == "failed" {
                eprintln!("Message {} was not delivered", status.id);
            }
        }

        for message in &change.value.messages {
            handle_message(wa, menu, message).await;
        }
    }
}
