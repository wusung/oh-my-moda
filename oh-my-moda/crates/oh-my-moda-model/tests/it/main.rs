//! 本 crate 的整合測試只編成這一個執行檔。會改變環境變數、目前目錄或全域狀態的測試用 `isolated!()`。
//! 每個 mod 宣告對應 tests/it/ 下的一個測試檔，依字母序排列。

mod d033_client_timeouts;
mod d048_stream_errors;
mod d049_long_generation_streaming;
mod d060_max_tokens;
mod d089_thinking;
mod d106_default_retry;
mod d106_support;
mod d108_overloaded_retry_env;
mod d109_completed_response;
mod d115_redirect_key_guard;
mod d244_message_stop;
mod d438_bounded;
#[path = "../../../oh-my-moda-config/tests/it/isolated.rs"]
mod isolated;
mod sa261_tls_ca_policy;
mod sa332_api_timeout;
mod sa365_chat_completions;
mod sa365_responses;
mod sa365_tool_ids;
