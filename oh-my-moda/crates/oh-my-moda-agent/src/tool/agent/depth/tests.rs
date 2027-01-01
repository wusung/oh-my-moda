use super::*;
use std::time::Duration;

#[tokio::test]
async fn nested_scopes_count_and_restore() {
    assert_eq!(current(), 0);
    let inner = scope_child(async {
        assert_eq!(current(), 1);
        scope_child(async { current() }).await
    })
    .await;
    assert_eq!(inner, 2);
    assert_eq!(current(), 0, "正常結束後應還原");
}

#[tokio::test]
async fn error_path_restores_depth() {
    let r: Result<(), &str> = scope_child(async { Err("boom") }).await;
    assert!(r.is_err());
    assert_eq!(current(), 0, "回傳錯誤後應還原");
}

#[tokio::test]
async fn cancelled_future_restores_depth() {
    // 內層 future 永不完成；timeout 取消後 drop，外層深度須回到 0。
    let res = tokio::time::timeout(
        Duration::from_millis(20),
        scope_child(async {
            assert_eq!(current(), 1);
            std::future::pending::<()>().await;
        }),
    )
    .await;
    assert!(res.is_err(), "應被 timeout 取消");
    assert_eq!(current(), 0, "取消（drop）後應還原");
}

#[tokio::test]
async fn limit_reached_at_max_depth() {
    fn descend(n: usize) -> std::pin::Pin<Box<dyn Future<Output = bool> + Send>> {
        Box::pin(async move {
            if n == 0 {
                return at_limit();
            }
            scope_child(descend(n - 1)).await
        })
    }
    // 深度 limit() 時已達上限；未達上限的層數不觸發。
    assert!(descend(limit()).await);
    assert!(!descend(limit() - 1).await);
}

#[tokio::test]
async fn parse_limit_invalid_inputs_use_default() {
    assert_eq!(parse_limit(None), DEFAULT_LIMIT);
    assert_eq!(parse_limit(Some("")), DEFAULT_LIMIT);
    assert_eq!(parse_limit(Some("   ")), DEFAULT_LIMIT);
    assert_eq!(parse_limit(Some("0")), DEFAULT_LIMIT);
    assert_eq!(parse_limit(Some("-1")), DEFAULT_LIMIT);
    assert_eq!(parse_limit(Some("abc")), DEFAULT_LIMIT);
    // 對照見下方的 "1"、"12"：只差正號。
    assert_eq!(parse_limit(Some("+1")), DEFAULT_LIMIT);
    assert_eq!(parse_limit(Some("+12")), DEFAULT_LIMIT);
    assert_eq!(parse_limit(Some("1")), 1);
    assert_eq!(parse_limit(Some("3")), DEFAULT_LIMIT);
    assert_eq!(parse_limit(Some("  12  ")), 12);
}
