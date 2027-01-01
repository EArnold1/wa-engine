use std::env;

pub static BASE_URL: &str = "https://graph.facebook.com/v27.0";

pub struct Env {
    pub wa_token: String,
    pub wa_phone_id: String,
}

impl Env {
    pub fn init() -> Self {
        Self {
            wa_token: env::var("WA_TOKEN").expect("WA_TOKEN should be provided"),
            wa_phone_id: env::var("WA_PHONE_ID").expect("WA_PHONE_ID should be provided"),
        }
    }
}
