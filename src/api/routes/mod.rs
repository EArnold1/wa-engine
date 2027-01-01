use actix_web::web;

pub(crate) mod webhook;

/// Registers every route on the app.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(webhook::verify).service(webhook::receive);
}
