//! `/tasks` 選單中的 MCP 事件訂閱項目：顯示與停止。

use super::{confirm_stop, sanitize};
use crate::tool::mcp::{Listed, SUBSCRIPTIONS};

/// Enter 查看的完整內容：三行，分別是說明、事件、伺服器；欄位皆經 sanitize。
pub(super) fn details(ev: &Listed) -> String {
    format!(
        "說明：{}\n事件：{}\n伺服器：{}",
        sanitize(&ev.description),
        sanitize(&ev.event),
        sanitize(&ev.server),
    )
}

/// 停止一筆事件訂閱：先確認，再 `stop_by_user`；找不到或已停止時回「未停止」。
pub(super) async fn stop(ev: &Listed) -> String {
    let question = format!("停止事件訂閱？{}", sanitize(&ev.description));
    if !confirm_stop(question).await {
        return "已取消，未停止訂閱。".to_string();
    }
    if SUBSCRIPTIONS.stop_by_user(&ev.id) {
        format!("已停止事件訂閱：{}", sanitize(&ev.description))
    } else {
        "未停止：訂閱在確認前已結束。".to_string()
    }
}
