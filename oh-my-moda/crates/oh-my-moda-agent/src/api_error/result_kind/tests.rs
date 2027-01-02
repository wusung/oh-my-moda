use super::*;

#[test]
fn typed_errors_count_even_with_context() {
    let errors = [
        anyhow::Error::new(ResponseError("bad".to_string())),
        anyhow::Error::new(InterruptedOutput { text: String::new(), notice: "n".to_string() }),
    ];
    for error in errors {
        assert!(is_api_error(&error), "{error}");
        let wrapped = error.context("while asking the model");
        assert!(is_api_error(&wrapped), "{wrapped:#}");
    }
}

/// 只有文字像 API 錯誤的不算。
#[test]
fn plain_messages_do_not_count() {
    for message in ["model endpoint h returned HTTP 500: x", "model returned an empty response", "exceeded maximum iterations (2)"] {
        assert!(!is_api_error(&anyhow::anyhow!("{message}")), "{message}");
    }
}
