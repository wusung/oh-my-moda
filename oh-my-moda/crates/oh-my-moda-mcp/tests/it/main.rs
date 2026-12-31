//! 本 crate 的整合測試只編成這一個執行檔。會改變環境變數、目前目錄或全域狀態的測試用 `isolated!()`。
//! 每個 mod 宣告對應 tests/it/ 下的一個測試檔，依字母序排列。

mod d087_support;
mod d087_ws;
mod d098_events_list;
mod d098_subscribe_http;
mod d098_subscribe_stdio;
mod d307_stdio_era;
mod d307_subscriptions;
mod d307_support;
mod d326_stderr_at_exit;
mod d333_http_era;
mod d333_param_headers;
mod d333_subscriptions;
mod event_subscription_test;
mod sa359_mcp_http;
mod sa359_mcp_push;
mod sa359_mcp_reconnect;
mod sa359_mcp_resume;
mod sa359_mcp_retry;
mod sa359_mcp_timeouts;
mod sa359_stream_stub;
mod shutdown_test;
mod stdio_cancel;
mod stdio_client_test;
mod stdio_idle;
mod stdio_write;
mod ws_cancel;
