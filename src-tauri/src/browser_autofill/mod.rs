//! Общие проверки origin для будущих браузерных адаптеров Vaultix.
//!
//! Этот модуль намеренно не выдаёт секреты и не выполняет Autofill самостоятельно.
//! Он задаёт единое правило доверия к адресу вкладки для Firefox и Chromium.

mod origin;

pub use origin::{BrowserOrigin, parse_browser_origin, website_matches_origin};
