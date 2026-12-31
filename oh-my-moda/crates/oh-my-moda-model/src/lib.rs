#[cfg(not(test))] #[macro_use] extern crate oh_my_moda_out; // D-350
pub mod anthropic;
pub mod betas;
pub mod chat_completions;
pub mod client_timeouts;
pub mod context_overflow;
pub mod custom_headers;
pub mod error;
pub mod max_tokens;
pub mod moda;
pub mod model_limits;
pub mod model_overrides;
pub mod retry;
pub mod safeguard;
pub mod stop_reason;
pub mod thinking;
pub mod tls;
mod tool_call_id;
pub mod traits;

pub use anthropic::AnthropicModel;
pub use client_timeouts::ClientTimeouts;
pub use error::{HttpStatusError, RetryHints, fallback_status_of, http_status_of};
pub use moda::ModaModel;
pub use retry::RetryPolicy;
pub use stop_reason::StopReason;
pub use thinking::ThinkingBlock;
pub use safeguard::{alternative_model, detect_switch, format_switch_notice, is_safeguard_signal};
pub use traits::Model;
