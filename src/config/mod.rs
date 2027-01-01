use std::env;

pub static BASE_URL: &str = "https://graph.facebook.com/v27.0";

/// App settings, loaded once at startup and shared through `web::Data<Env>`.
/// Holds secrets, so it deliberately doesn't implement `Debug`.
pub struct Env {
    pub port: u16,
    pub wa_token: String,
    pub wa_phone_id: String,
    pub wa_verify_token: String,
    pub wa_app_secret: String,
}

impl Env {
    /// Reads `.env` and the environment. Panics if a variable is missing or invalid.
    pub fn init() -> Self {
        dotenvy::dotenv().ok();

        Self {
            port: required("PORT")
                .parse()
                .expect("PORT should be a number from 0 to 65535"),
            wa_token: required("WA_TOKEN"),
            wa_phone_id: required("WA_PHONE_ID"),
            wa_verify_token: required("WA_VERIFY_TOKEN"),
            wa_app_secret: required("WA_APP_SECRET"),
        }
    }
}

/// An empty value counts as missing: an empty secret would make signatures forgeable.
fn required(name: &str) -> String {
    env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| panic!("{name} should be provided"))
}
