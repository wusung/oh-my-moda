//! 回合之間的訊號（SA-031：`-p --input-format stream-json`）。
//!
//! 不用 `tokio::signal::ctrl_c`：它會先執行登記前的處理函式，而 ommd 的清理處理函式
//! （MCP 伺服器、工具輸出）清理後會重送訊號，行程就以 SIGINT 結束，而不是正常的結束碼。

use super::signals::{self, SignalTrap};
use super::{POLL, Stopped};

/// 從建立到丟棄為止接管 SIGINT、SIGTERM、SIGHUP。執行回合之前要先 [`Between::end`]。
pub struct Between(Option<SignalTrap>);

impl Between {
    pub fn begin() -> Self {
        Self(SignalTrap::install())
    }

    /// 等到 SIGINT。收到 SIGTERM、SIGHUP 時以該訊號結束行程。
    pub async fn interrupted(&mut self) {
        while !self.take() {
            tokio::time::sleep(POLL).await;
        }
    }

    /// 還原原處置；期間收到 SIGINT 時回傳 `true`。
    pub fn end(mut self) -> bool {
        self.0 = None; // 先還原再檢查，兩者之間到達的訊號才不會遺失
        self.take()
    }

    fn take(&mut self) -> bool {
        match signals::take() {
            None => false,
            Some(Stopped::By(_)) => true,
            Some(Stopped::Exit(sig)) => {
                self.0 = None; // 重送後由原處置清理並結束行程
                signals::raise(sig);
                true
            }
        }
    }
}
