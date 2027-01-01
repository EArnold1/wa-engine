use std::env;

pub static BASE_URL: &str = "https://graph.facebook.com/v27.0";

pub struct Env {
    pub wa_token: String,
}

impl Env {
    pub fn init() -> Self {
        Self {
            wa_token: env::var("WA_TOKEN").expect("WA_TOKEN should be provided"),
        }
    }
}
