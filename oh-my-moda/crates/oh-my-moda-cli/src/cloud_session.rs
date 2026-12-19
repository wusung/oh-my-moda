//! SA-103 / REQ-103: `--cloud [description|session_id|url]` 解析與會話解析。
//!
//! moda 平台沒有 claude.ai 雲端，`--cloud` 以本機 session store 承載（PM 2026-12-20）。
//! - 說明文字（非 UUID、非 URL）→ 建立新會話（AC-103-01）。
//! - UUID → 只附加既有會話，不存在即報錯（AC-103-02／04）。
//! - URL → 只接受 `https://claude.ai/code/<id>`，解析出 `<id>` 後只附加既有會話（AC-103-03／04）。

use oh_my_moda_agent::cli_session_store::SessionStore;
use uuid::Uuid;

/// 唯一接受的雲端會話 URL 前綴。
pub const CLOUD_URL_PREFIX: &str = "https://claude.ai/code/";

/// `--cloud` 引數的分類結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloudTarget {
    /// 建立新會話，附說明文字。
    New(String),
    /// 以 session ID 附加既有會話。
    AttachId(Uuid),
    /// 以 claude.ai URL 附加既有會話（保留原 URL 供輸出）。
    AttachUrl { id: Uuid, url: String },
}

/// `--cloud` 失敗原因；`exit_code` 2＝引數格式錯誤，1＝會話不存在或讀取失敗。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudError {
    pub message: String,
    pub exit_code: i32,
}

impl CloudError {
    fn usage(message: String) -> Self {
        Self { message, exit_code: 2 }
    }
    fn fatal(message: String) -> Self {
        Self { message, exit_code: 1 }
    }
}

/// 解析成功的 `--cloud` 會話。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudSession {
    pub id: Uuid,
    /// true＝新建；false＝附加既有會話。
    pub created: bool,
}

/// 分類 `--cloud` 引數（不碰 session store）。
pub fn parse_cloud_arg(raw: &str) -> Result<CloudTarget, CloudError> {
    let arg = raw.trim();
    if arg.is_empty() {
        return Err(CloudError::usage(
            "--cloud 需要說明文字、session ID 或 https://claude.ai/code/<id> URL".into(),
        ));
    }
    if arg.contains("://") {
        return parse_cloud_url(arg).map(|id| CloudTarget::AttachUrl { id, url: arg.to_string() });
    }
    match Uuid::parse_str(arg) {
        Ok(id) => Ok(CloudTarget::AttachId(id)),
        Err(_) => Ok(CloudTarget::New(arg.to_string())),
    }
}

/// 自 `https://claude.ai/code/<id>` 取出 session ID；其他網域、空 ID、格式不符皆報錯。
pub fn parse_cloud_url(url: &str) -> Result<Uuid, CloudError> {
    let Some(rest) = url.strip_prefix(CLOUD_URL_PREFIX) else {
        return Err(CloudError::usage(format!(
            "無效的雲端會話 URL（只接受 {CLOUD_URL_PREFIX}<session-id>）: {url}"
        )));
    };
    let rest = rest.split(['?', '#']).next().unwrap_or("");
    let id = rest.strip_suffix('/').unwrap_or(rest);
    if id.is_empty() {
        return Err(CloudError::usage(format!("雲端會話 URL 缺少 session ID: {url}")));
    }
    if id.contains('/') {
        return Err(CloudError::usage(format!(
            "無效的雲端會話 URL（只接受 {CLOUD_URL_PREFIX}<session-id>）: {url}"
        )));
    }
    Uuid::parse_str(id).map_err(|_| {
        CloudError::usage(format!("雲端會話 URL 內的 session ID 格式無效（需為 UUID）: {id}"))
    })
}

/// 依 `--cloud` 引數建立或附加會話；附加只載入既有會話，不存在即報錯。
pub fn resolve_cloud_session(store: &SessionStore, raw: &str) -> Result<CloudSession, CloudError> {
    match parse_cloud_arg(raw)? {
        CloudTarget::New(_) => {
            let id = Uuid::new_v4();
            store
                .load_or_create(id)
                .map(|_| CloudSession { id, created: true })
                .map_err(|e| CloudError::fatal(format!("建立雲端會話失敗: {e}")))
        }
        CloudTarget::AttachId(id) | CloudTarget::AttachUrl { id, .. } => match store.load_existing(&id) {
            Ok(Some(_)) => Ok(CloudSession { id, created: false }),
            Ok(None) => Err(CloudError::fatal(format!("找不到雲端會話: {id}"))),
            Err(e) => Err(CloudError::fatal(format!("讀取 session store 失敗: {e}"))),
        },
    }
}

#[cfg(test)]
mod tests;
