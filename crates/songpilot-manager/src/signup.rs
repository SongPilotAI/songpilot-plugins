pub const SIGNUP_WEB_URL: &str = "https://songpilot.ai/plugins#download";

pub fn signup_url() -> String {
    if let Ok(custom) = std::env::var("SONGPILOT_SIGNUP_URL") {
        let trimmed = custom.trim();
        if trimmed.starts_with("https://") || trimmed.starts_with("http://127.0.0.1") {
            return trimmed.to_string();
        }
    }
    SIGNUP_WEB_URL.to_string()
}
