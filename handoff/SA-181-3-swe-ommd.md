# SA-181-3（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-181 第三步：快取的憑證是否為已過期的 JWT（REQ-181 FR-181-04(b)、AC-181-11）。只做純函式判斷（解碼 payload 的 exp，不驗簽章）。接續 SA-181-2-swe-ommd 的 5dcb2e9e9。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-3-swe-ommd`（分支 `SA-181-3-swe-ommd`，已建好）。

## 需求
- JWT 為三段，payload 為 base64url（結尾 `=` 可有可無）；payload 的 `exp` 不晚於 now（秒）即已過期。
- 不是三段、payload 解碼失敗、不是 JSON、沒有 exp 或 exp 非整數，一律視為未過期。
- 不驗簽章，不接請求與重跑。
- 不做：接到請求流程、401／403 重跑、single-flight。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/jwt.rs`
```
//! SA-181（REQ-181 FR-181-04(b)、AC-181-11）：快取的憑證是 JWT 且 `exp` 已過時，請求前要重跑 helper。
//! 只讀取 payload 的 `exp`，不驗簽章（驗簽不是 ommd 的責任；這裡只判斷是否已過期）。
//! 不是 JWT 的值一律視為未過期，交由 API 端判斷。

use serde_json::Value;

const DOT: char = 46u8 as char;

/// `token` 是 JWT（三段、payload 含 `exp`）且 `exp` 不晚於 `now_unix`（秒）時為 true。
pub fn is_expired(token: &str, now_unix: u64) -> bool {
    let mut parts = token.split(DOT);
    let (Some(_), Some(payload), Some(_), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let Some(bytes) = decode_base64url(payload) else { return false };
    let Ok(claims) = serde_json::from_slice::<Value>(&bytes) else { return false };
    claims.get("exp").and_then(Value::as_u64).is_some_and(|exp| exp <= now_unix)
}

/// base64url，結尾的 `=` 可省略也可保留；遇到其他字元回傳 `None`。
fn decode_base64url(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut buffer, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            b'=' => break,
            _ => return None,
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper/jwt/tests.rs`
```
use super::is_expired;

const P100: &str = "eyJleHAiOjEwMH0";
const P200: &str = "eyJleHAiOjIwMH0";
const PAD100: &str = "eyJleHAiOjEwMH0=";
const NO_EXP: &str = "eyJzdWIiOiJ4In0";
const NOT_JSON: &str = "bm90IGpzb24";

fn token(payload: &str) -> String {
    format!("aGVhZGVy.{payload}.c2ln")
}

#[test]
fn expired_when_exp_is_not_later_than_now() {
    assert!(is_expired(&token(P100), 100));
    assert!(is_expired(&token(P100), 101));
    assert!(!is_expired(&token(P200), 100));
}

#[test]
fn padding_is_optional() {
    assert!(is_expired(&token(PAD100), 100));
    assert!(!is_expired(&token(PAD100), 99));
}

#[test]
fn values_that_are_not_expiring_jwts_are_not_expired() {
    for value in ["", "opaque-token-123", "a.b", "a.b.c.d", "aGVhZGVy.!!.c2ln"] {
        assert!(!is_expired(value, u64::MAX), "{value}");
    }
    assert!(!is_expired(&token(NO_EXP), u64::MAX));
    assert!(!is_expired(&token(NOT_JSON), u64::MAX));
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/api_key_helper.rs`（1 處，用 Edit）

1. 舊：
```
pub mod ttl;
```
新：
```
pub mod jwt;
pub mod ttl;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-3-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-3-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-3-swe-ommd commit -m 'SA-181: 判斷快取的 JWT 是否已過期（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-3-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-3-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-3-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 3312d5cb942be234e8d60ad077e79b19b989d896

第 4 項輸出：
git status --short：無輸出（乾淨）
git show --stat HEAD：
commit 3312d5cb942be234e8d60ad077e79b19b989d896
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 22:03:54 2026 +0800

    SA-181: 判斷快取的 JWT 是否已過期（試跑）

 .../crates/oh-my-moda-agent/src/api_key_helper.rs  |  1 +
 .../oh-my-moda-agent/src/api_key_helper/jwt.rs     | 46 ++++++++++++++++++++++
 .../src/api_key_helper/jwt/tests.rs                | 33 ++++++++++++++++
 3 files changed, 80 insertions(+)

測試：未跑測試
