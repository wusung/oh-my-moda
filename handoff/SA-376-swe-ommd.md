# SA-376（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-376 的一部分：支援 `NODE_EXTRA_CA_CERTS`（REQ-327 FR-327-03）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd`（分支 `SA-376-swe-ommd`，已建好）。

## 需求
- 環境變數指定的 PEM 檔中，所有憑證加入信任清單，不取代系統憑證庫。
- 有憑證無法解析時使用其餘憑證並警告；檔案無法讀取或沒有可用憑證時警告後繼續執行。
- 不做：設定檔 `env` 的值、`CLAUDE_CODE_CERT_STORE`、代理規則、用戶端憑證、錯誤訊息提示。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/tls/extra_ca.rs`
```
//! SA-376（REQ-327 FR-327-03）：`NODE_EXTRA_CA_CERTS` 指定的 PEM 憑證，加入系統憑證庫之外的信任清單。
//!
//! 只讀環境變數；設定檔 `env` 尚未支援。加入的憑證同樣受 [`super::verifier`] 的 CA 政策限制。

use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use std::path::{Path, PathBuf};

const ENV: &str = "NODE_EXTRA_CA_CERTS";

/// 讀取環境變數指定的檔案。有問題時在 stderr 警告，並使用其餘憑證；TLS 設定只建立一次，所以只警告一次。
pub(super) fn from_env() -> Vec<CertificateDer<'static>> {
    let Some(path) = std::env::var_os(ENV).filter(|path| !path.is_empty()).map(PathBuf::from) else {
        return Vec::new();
    };
    let (certs, warning) = load(&path);
    if let Some(warning) = warning {
        eprintln!("Warning: {warning}");
    }
    certs
}

fn load(path: &Path) -> (Vec<CertificateDer<'static>>, Option<String>) {
    let pem = match std::fs::read(path) {
        Ok(pem) => pem,
        Err(e) => return (Vec::new(), Some(format!("{ENV}: cannot read {path:?} ({e}); ignored"))),
    };
    let (certs, invalid) = parse(&pem);
    let warning = if certs.is_empty() {
        Some(format!("{ENV}: no usable certificate in {path:?}; it must contain PEM certificates (BEGIN CERTIFICATE)"))
    } else if invalid > 0 {
        Some(format!("{ENV}: ignored {invalid} invalid certificate(s) in {path:?}"))
    } else {
        None
    };
    (certs, warning)
}

/// 回傳 (可用的憑證, 無法解析的個數)。
fn parse(pem: &[u8]) -> (Vec<CertificateDer<'static>>, usize) {
    let mut certs = Vec::new();
    let mut invalid = 0;
    for item in CertificateDer::pem_slice_iter(pem) {
        match item {
            Ok(der) if webpki::anchor_from_trusted_cert(&der).is_ok() => certs.push(der),
            _ => invalid += 1,
        }
    }
    (certs, invalid)
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/tls/extra_ca/tests.rs`
```
use super::{load, parse};
use rcgen::{CertificateParams, KeyPair};
use std::path::Path;

fn valid() -> String {
    let key = KeyPair::generate().unwrap();
    CertificateParams::new(vec!["ca.test".to_string()]).unwrap().self_signed(&key).unwrap().pem()
}

/// 內容不是憑證的 PEM 區塊。
fn block(body: &str) -> String {
    let lines = ["-----BEGIN CERTIFICATE-----", body, "-----END CERTIFICATE-----", ""];
    lines.join(&char::from(10).to_string())
}

/// T6：損壞的憑證不影響其他憑證，不論先後。
#[test]
fn invalid_certificates_are_skipped() {
    let (a, b) = (valid(), valid());
    for (pem, want) in [
        (format!("{a}{b}"), (2, 0)),
        (format!("{a}{}", block("AAAA")), (1, 1)),
        (format!("{}{a}{}{b}", block("!!!!"), block("AAAA")), (2, 2)),
        ("not a certificate".to_string(), (0, 0)),
        (String::new(), (0, 0)),
    ] {
        let (certs, invalid) = parse(pem.as_bytes());
        assert_eq!((certs.len(), invalid), want, "{pem}");
    }
}

/// T4、T5：沒有可用的憑證時說明原因，不中止。
#[test]
fn unusable_files_are_reported() {
    let (certs, warning) = load(Path::new("/no/such/ca.pem"));
    assert!(certs.is_empty());
    assert!(warning.unwrap().contains("NODE_EXTRA_CA_CERTS: cannot read"));
    let (certs, warning) = load(Path::new(env!("CARGO_MANIFEST_PATH")));
    assert!(certs.is_empty());
    assert!(warning.unwrap().contains("must contain PEM certificates"));
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd/oh-my-moda/crates/oh-my-moda-model/tests/sa376_extra_ca.rs`
```
//! SA-376（REQ-327 AC-327-01 的 T1、T2）：`NODE_EXTRA_CA_CERTS` 的憑證加入信任清單。
//! 環境變數與 TLS 設定都是整個行程共用，所以這個檔案只放一項測試。

use oh_my_moda_model::tls;
use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, Issuer, KeyPair, KeyUsagePurpose};
use rustls::pki_types::PrivatePkcs8KeyDer;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// 建立測試 CA，啟動以它簽發憑證的 HTTPS 伺服器；回傳 (CA 的 PEM, 位址)。
#[allow(deprecated)] // ring provider（與 tls 模組相同）
async fn serve() -> (String, SocketAddr) {
    let ca_key = KeyPair::generate().unwrap();
    let mut ca = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca.distinguished_name.push(DnType::CommonName, "SA-376 Test CA");
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca.key_usages = vec![KeyUsagePurpose::KeyCertSign];
    let pem = ca.self_signed(&ca_key).unwrap().pem();

    let key = KeyPair::generate().unwrap();
    let leaf = CertificateParams::new(vec!["localhost".to_string()]).unwrap();
    let leaf = leaf.signed_by(&key, &Issuer::from_params(&ca, &ca_key)).unwrap();
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![leaf.der().clone()], PrivatePkcs8KeyDer::from(key.serialize_der()).into())
        .unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let Ok(mut stream) = acceptor.accept(tcp).await else { continue };
            let _ = stream.read(&mut [0u8; 4096]).await;
            let newline = String::from_utf8(vec![13, 10]).unwrap();
            let reply = ["HTTP/1.1 200 OK", "content-length: 2", "connection: close", "", "ok"].join(&newline);
            let _ = stream.write_all(reply.as_bytes()).await;
            let _ = stream.shutdown().await;
        }
    });
    (pem, addr)
}

async fn fetch(builder: reqwest::ClientBuilder, addr: SocketAddr) -> reqwest::Result<String> {
    let client = builder.no_proxy().resolve("localhost", addr).timeout(std::time::Duration::from_secs(10)).build()?;
    client.get(format!("https://localhost:{}/", addr.port())).send().await?.text().await
}

#[tokio::test]
async fn extra_certificates_are_trusted() {
    let (pem, addr) = serve().await;
    // 對照：不信任這個 CA 時連線失敗。
    assert!(fetch(tls::client_builder_with_roots(Vec::new()), addr).await.is_err());

    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("sa376-ca.pem");
    std::fs::write(&file, pem).unwrap();
    // SAFETY: 這個行程只有這一項測試，此時沒有其他執行緒讀寫環境變數。
    unsafe { std::env::set_var("NODE_EXTRA_CA_CERTS", &file) };
    assert_eq!(fetch(tls::client_builder(), addr).await.unwrap(), "ok");
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/tls.rs`（2 處，用 Edit）

1. 舊：
```
mod policy;
```
新：
```
mod extra_ca;
mod policy;
```

2. 舊：
```
/// 系統憑證庫；個別讀取錯誤略過（與 reqwest `rustls-tls-native-roots` 相同）。
fn system_roots() -> Vec<CertificateDer<'static>> {
    rustls_native_certs::load_native_certs().certs
}
```
新：
```
/// 系統憑證庫，加上 `NODE_EXTRA_CA_CERTS` 的憑證（SA-376）；
/// 系統憑證庫的個別讀取錯誤略過（與 reqwest `rustls-tls-native-roots` 相同）。
fn system_roots() -> Vec<CertificateDer<'static>> {
    let mut roots = rustls_native_certs::load_native_certs().certs;
    roots.extend(extra_ca::from_env());
    roots
}
```

## 步驟 5：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's/(或以 `SSL_CERT_FILE` 指向含新根的 PEM。)$/$1不想修改系統信任庫時，也可以在啟動 ommd 前設定環境變數 `NODE_EXTRA_CA_CERTS=<PEM 檔>`（尚未出版）：檔案內的憑證會加入信任清單，不取代系統憑證庫。檔案無法讀取或有憑證無法解析時會印出警告，並使用其餘憑證。寫在設定檔 `env` 的值目前沒有作用。/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd status --short`（應為 2 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd commit -m 'SA-376: 支援 NODE_EXTRA_CA_CERTS（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
604da3975

第 4 項原始輸出：
(status --short：無輸出)
commit 9f0b278d56a16d9107e5f48b0dc98cb4d9f646c8
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 14:36:44 2026 +0800

    SA-376: 支援 NODE_EXTRA_CA_CERTS（試跑）

 docs/usage.md                                      |  2 +-
 oh-my-moda/crates/oh-my-moda-model/src/tls.rs      |  8 +++-
 .../crates/oh-my-moda-model/src/tls/extra_ca.rs    | 53 ++++++++++++++++++++++++
 .../oh-my-moda-model/src/tls/extra_ca/tests.rs     | 41 +++++++++++++++++
 .../oh-my-moda-model/tests/sa376_extra_ca.rs       |  1 +
 5 files changed, 102 insertions(+), 3 deletions(-)

退回修正 1 已完成：
commit 604da3975 SA-376: 還原測試檔的換行（試跑）
 1 file changed, 62 insertions(+), 1 deletion(-)
（sha256sum 與預期值 ea31f05d62518f2f02714d0c809c4138094b2aeba519eb49712ee28656163c5b 相符）

未跑測試

## 退回修正 1

`sa376_extra_ca.rs` 寫入時多跳脫了一層：整個檔案只有一行，換行變成兩個字元。其他 4 個檔案都正確，不要動。不要用 Write 重寫，直接執行下列指令。

1. 還原換行與引號：
```
perl -pi -e '$b=quotemeta(chr(92)); $n=chr(10); s/${b}n/$n/g; s/$b//g; chomp' /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd/oh-my-moda/crates/oh-my-moda-model/tests/sa376_extra_ca.rs
```
2. 核對校驗碼：
```
sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd/oh-my-moda/crates/oh-my-moda-model/tests/sa376_extra_ca.rs
```
預期值：`ea31f05d62518f2f02714d0c809c4138094b2aeba519eb49712ee28656163c5b`。**不同就停下來回報，不要自行改檔，不要提交。**
3. 相同才提交：
```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd commit -am "SA-376: 還原測試檔的換行（試跑）" && git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-ommd log --oneline -1
```
