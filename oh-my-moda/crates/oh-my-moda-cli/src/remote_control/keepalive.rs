//! 讓兩端察覺網路已經中斷的連線（REQ-395）。沒有這項設定時，筆電睡眠或換網路之後，
//! 用戶端會一直等回覆，伺服器會一直保留舊連線。

use socket2::{SockRef, TcpKeepalive};
use std::time::Duration;
use tokio::net::TcpStream;

/// 對方多久沒有回應就視為斷線。
const DEAD_AFTER: Duration = Duration::from_secs(30);

/// 設定失敗時連線照常使用，只是較慢察覺斷線。
pub(super) fn enable(stream: &TcpStream) {
    let probes = TcpKeepalive::new().with_time(DEAD_AFTER / 2).with_interval(DEAD_AFTER / 6);
    #[cfg(unix)]
    let probes = probes.with_retries(3);
    let socket = SockRef::from(stream);
    let _ = socket.set_tcp_keepalive(&probes);
    // 有資料還沒送達時不會送出探測，要另外限制。
    #[cfg(target_os = "linux")]
    let _ = socket.set_tcp_user_timeout(Some(DEAD_AFTER));
}
