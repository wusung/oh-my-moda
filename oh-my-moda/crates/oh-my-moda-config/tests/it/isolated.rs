//! 讓測試在自己的子行程執行。
//!
//! 同一個 crate 的整合測試編成一個執行檔，在同一個行程內並行。環境變數、目前目錄與只能設定一次的
//! 全域狀態屬於整個行程，因此會改變它們的測試要在開頭寫 `isolated!();`：父行程以 `--exact` 重新執行
//! 同一個測試，測試內容只在子行程執行。只用鎖不夠，沒有取得鎖的測試仍會讀到改變後的值。

const INSIDE: &str = "OMMD_TEST_ISOLATED";

/// 傳回 `true` 表示已在子行程執行並通過，呼叫端直接結束。`marker` 是測試內的巢狀函式的型別名稱。
pub fn passed_in_child(marker: &str) -> bool {
    // `it::檔名::測試::{{closure}}::here` → `檔名::測試`
    let path = marker.strip_suffix("::here").expect("marker");
    let (_, test) = path.split_once("::").expect("crate prefix");
    let test = test.replace("::{{closure}}", "");
    if std::env::var(INSIDE).is_ok_and(|inside| inside == test) {
        return false;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &test, "--include-ignored", "--nocapture", "--test-threads=1"])
        .env(INSIDE, &test)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    // 名稱不符時子行程會執行 0 個測試並成功結束
    assert!(out.status.success() && text.contains("1 passed"), "子行程 {test}：{}\n{text}", out.status);
    print!("{text}");
    true
}

macro_rules! isolated {
    () => {
        fn here() {}
        if crate::isolated::passed_in_child(std::any::type_name_of_val(&here)) {
            return;
        }
    };
}
pub(crate) use isolated;
