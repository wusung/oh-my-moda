# SA-376-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-376 第二步：憑證不受信任時的錯誤訊息提示（REQ-327 FR-327-11）。接續 SA-376-swe-ommd 的 604da3975。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd`（分支 `SA-376-2-swe-ommd`，已建好）。

## 需求
- 端點憑證的簽發者不受信任時，錯誤訊息後面提示 `NODE_EXTRA_CA_CERTS` 與系統憑證庫兩種做法。
- 其他錯誤（過期、連線被拒等）的訊息不變。
- 不做：debug log、`CLAUDE_CODE_CERT_STORE`、用戶端憑證。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/tls/hint.rs`
```
//! SA-376（REQ-327 FR-327-11）：端點憑證不受信任時，說明如何加入私有 CA。

use rustls::{CertificateError, Error};

const HINT: &str = "; if this host uses a private CA, set NODE_EXTRA_CA_CERTS to its PEM file or add it to the system trust store";

/// `e` 的來源是「簽發者不受信任」時回傳要接在訊息後面的提示，否則為空字串。
pub(crate) fn private_ca(e: &(dyn std::error::Error + 'static)) -> &'static str {
    let mut current = Some(e);
    while let Some(error) = current {
        // `io::Error::source` 會略過它包住的錯誤本身，所以要另外取出。
        let inner = error.downcast_ref::<std::io::Error>().and_then(|io| io.get_ref());
        let tls = inner.and_then(|inner| inner.downcast_ref()).or_else(|| error.downcast_ref());
        if matches!(tls, Some(Error::InvalidCertificate(CertificateError::UnknownIssuer))) {
            return HINT;
        }
        current = error.source();
    }
    ""
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/tls/hint/tests.rs`
```
use super::{HINT, private_ca};
use rustls::{CertificateError, Error};
use std::io;

#[test]
fn only_an_unknown_issuer_gets_the_hint() {
    let unknown = || Error::InvalidCertificate(CertificateError::UnknownIssuer);
    assert_eq!(private_ca(&unknown()), HINT);
    assert_eq!(private_ca(&io::Error::other(unknown())), HINT);
    assert_eq!(private_ca(&io::Error::other(io::Error::other(unknown()))), HINT);
    for other in [Error::InvalidCertificate(CertificateError::Expired), Error::DecryptError] {
        assert_eq!(private_ca(&io::Error::other(other)), "");
    }
    assert_eq!(private_ca(&io::Error::from(io::ErrorKind::ConnectionRefused)), "");
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/tls.rs`（1 處，用 Edit）

1. 舊：
```
mod extra_ca;
```
新：
```
mod extra_ca;
pub(crate) mod hint;
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/client_timeouts.rs`（1 處，用 Edit）

1. 舊：
```
format!("{} {} failed: {}", action, host, error_chain(e))
```
新：
```
format!("{} {} failed: {}{}", action, host, error_chain(e), crate::tls::hint::private_ca(e))
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/tests/sa376_extra_ca.rs`（2 處，用 Edit）

1. 舊：
```
use oh_my_moda_model::tls;
```
新：
```
use oh_my_moda_model::{ClientTimeouts, tls};
```

2. 舊：
```
    assert!(fetch(tls::client_builder_with_roots(Vec::new()), addr).await.is_err());
```
新：
```
    let error = fetch(tls::client_builder_with_roots(Vec::new()), addr).await.unwrap_err();
    let second = std::time::Duration::from_secs(1);
    let message = ClientTimeouts { connect: second, read: second }.describe("request to", "localhost", &error).to_string();
    assert!(message.contains("UnknownIssuer") && message.contains("set NODE_EXTRA_CA_CERTS"), "{message}");
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's/(寫在設定檔 `env` 的值目前沒有作用。)$/$1模型端點的憑證由不受信任的 CA 簽發時，錯誤訊息會提示這兩種做法。/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd commit -m 'SA-376: 憑證不受信任時提示加入私有 CA（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-2-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

commit 427e858d20a5ae1249f41300dd35115a0a6f19fa
第 4 項原始輸出：`git status --short` 無輸出（已淨）；`git show --stat HEAD` 為 6 個檔（docs/usage.md、client_timeouts.rs、tls.rs、tls/hint.rs、tls/hint/tests.rs、sa376_extra_ca.rs）。
未跑測試
