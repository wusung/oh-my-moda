//! D-330 第 1a 批端到端測試：真正啟動 ommd，驗證供應商定義與警告。
//! 用暫存 HOME、假金鑰、本機 stub。

use std::io::Read;
use std::process::Stdio;

use super::d217_support::{stub::Stub, Sandbox};

#[test]
fn d330_e2e_providers_warnings() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![super::d217_support::stub::Reply::Json(vec![
        serde_json::json!({"type": "text", "text": "hi"}),
    ])]);

    // 使用者設定：無效的 acme（無 baseURL）＋ 有效的 moda.apiKey
    sb.settings(serde_json::json!({
        "providers": {
            "acme": { "apiKey": "sk-acme-fake-330" },
            "moda": { "apiKey": "sk-moda-fake-330" }
        }
    }));

    let mut cmd = sb.command(port, &["-p", "hi"]);
    cmd.stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let mut stderr_str = String::new();
    stderr.read_to_string(&mut stderr_str).unwrap();
    let status = child.wait().unwrap();
    assert!(status.success(), "ommd -p 應成功，stderr={stderr_str}");

    // stub 應收到帶 moda 金鑰的請求
    let body = stub.request(1);
    let body_str = serde_json::to_string(&body).unwrap();
    assert!(body_str.contains("sk-moda-fake-330"), "stub 請求應含 moda 金鑰：{body_str}");
    assert!(!body_str.contains("sk-acme-fake-330"), "stub 請求不應含 acme 金鑰：{body_str}");

    // stderr 中 providers.acme 的警告恰好 1 則
    let acme_warnings: Vec<_> = stderr_str
        .lines()
        .filter(|l| l.contains("providers.acme"))
        .collect();
    assert_eq!(
        acme_warnings.len(),
        1,
        "providers.acme 警告應恰好 1 則：{stderr_str}"
    );

    // stderr 輸出不含任何金鑰
    assert!(!stderr_str.contains("sk-acme-fake-330"), "stderr 不應含 acme 金鑰");
    assert!(!stderr_str.contains("sk-moda-fake-330"), "stderr 不應含 moda 金鑰");
}
