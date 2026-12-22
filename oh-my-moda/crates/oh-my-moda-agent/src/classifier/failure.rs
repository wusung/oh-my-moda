//! 分類器失敗類別：由模型錯誤分類，並提供訊息用的類別名稱與指引（FR-180-06、16）。

use oh_my_moda_model::anthropic::sse_error::MaxTokensError;
use oh_my_moda_model::error::http_status_of;

/// 分類器呼叫失敗類別（FR-180-06 用於組裝錯誤訊息）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassifierError {
    /// 指定的模型不存在（HTTP 404 / 模型下架）。
    ModelNotFound,
    /// 服務不可用（HTTP 5xx）。
    ServiceUnavailable,
    /// 網路錯誤、連線失敗或逾時（無 HTTP status 的 transport 錯誤）。
    Timeout,
    /// 有文字，但無法解析成 verdict。
    ParseError,
    /// 請求正常結束，但沒有文字或只有空白；只有這一類會重問（FR-180-14）。
    EmptyResponse,
    /// 輸出達上限（`stop_reason=max_tokens`）。
    OutputLimit,
    /// 其他失敗，訊息在 String 內。
    Other(String),
}

impl std::fmt::Display for ClassifierError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClassifierError::ModelNotFound => write!(f, "model not found"),
            ClassifierError::ServiceUnavailable => write!(f, "service unavailable"),
            ClassifierError::Timeout => write!(f, "request timed out"),
            ClassifierError::ParseError => write!(f, "response could not be parsed"),
            ClassifierError::EmptyResponse => write!(f, "response contained no text"),
            ClassifierError::OutputLimit => write!(f, "response reached the output token limit"),
            ClassifierError::Other(s) => write!(f, "{s}"),
        }
    }
}

impl ClassifierError {
    /// 訊息中的失敗類別。
    pub(super) fn category(&self) -> &'static str {
        match self {
            ClassifierError::ModelNotFound => "模型不存在",
            ClassifierError::ServiceUnavailable => "服務不可用",
            ClassifierError::Timeout => "逾時",
            ClassifierError::ParseError => "回應無法解析",
            ClassifierError::EmptyResponse => "沒有判定結果（已重問 1 次）",
            ClassifierError::OutputLimit => "輸出達上限",
            ClassifierError::Other(_) => "其他失敗",
        }
    }

    /// 訊息中的指引。
    pub(super) fn guidance(&self) -> &'static str {
        match self {
            ClassifierError::EmptyResponse => "請再試一次；加上 --debug-file <檔案> 可查看詳情。",
            ClassifierError::OutputLimit => "請提高 OMMD_MAX_TOKENS，或移除該設定。",
            _ => "請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。",
        }
    }
}

/// 將模型呼叫錯誤分類為 ClassifierError（FR-180-06 失敗類別）。
///
/// `stop_reason=max_tokens` → OutputLimit；HTTP 404 → ModelNotFound；HTTP 5xx →
/// ServiceUnavailable；其他 HTTP 狀態碼（含 4xx 非 404） → Other；無 HTTP status 的
/// transport 錯誤：逾時 → Timeout；其餘（DNS/連線失敗/重設） → Other。
pub(super) fn classify_error(err: &anyhow::Error) -> ClassifierError {
    if err.downcast_ref::<MaxTokensError>().is_some() {
        return ClassifierError::OutputLimit;
    }
    if let Some(status) = http_status_of(err) {
        match status {
            404 => ClassifierError::ModelNotFound,
            s if (500..=599).contains(&s) => ClassifierError::ServiceUnavailable,
            _ => ClassifierError::Other(format!("HTTP {status}")),
        }
    } else if let Some(req_err) = err.downcast_ref::<reqwest::Error>() {
        if req_err.is_timeout() {
            ClassifierError::Timeout
        } else {
            ClassifierError::Other(format!("transport error: {req_err}"))
        }
    } else {
        ClassifierError::Other(format!("unknown error: {err}"))
    }
}
