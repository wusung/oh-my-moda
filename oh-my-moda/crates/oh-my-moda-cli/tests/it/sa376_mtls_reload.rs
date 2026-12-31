//! SA-376（REQ-327 FR-327-06）：同一個行程中的用戶端憑證輪替。
//!
//! 每輪都等到 `result` 事件才換檔與送下一輪，不靠固定時間。
#![cfg(target_os = "linux")]

use crate::network_support::{Output, REPLY, Sandbox};
use crate::sa376_mtls_support::{Ca, Identity, MtlsEndpoint, PASSPHRASE, SECRET, Session, assert_no_secret, configured, debug_log, install};
use serde_json::Value;

const DISABLE: &str = "CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION";

struct Case {
    endpoint: MtlsEndpoint,
    sandbox: Sandbox,
    old_ca: Ca,
    new_ca: Ca,
    old: Identity,
    new: Identity,
}

impl Case {
    /// 舊憑證已安裝（私鑰加密），端點只接受舊 CA。
    fn new() -> Self {
        let (old_ca, new_ca) = (Ca::new(), Ca::new());
        let endpoint = MtlsEndpoint::start(&old_ca);
        let (old, new) = (old_ca.issue("old"), new_ca.issue("new"));
        let sandbox = configured(endpoint.sandbox()).with(PASSPHRASE, SECRET);
        install(&sandbox, &old.cert_pem(), &old.encrypted_key_pem());
        Self { endpoint, sandbox, old_ca, new_ca, old, new }
    }

    fn last_seen(&self) -> Vec<u8> {
        self.endpoint.seen().pop().unwrap()
    }

    #[track_caller]
    fn finish(&self) {
        let stderr = std::fs::read_to_string(self.sandbox.path("stderr.txt")).unwrap();
        assert_no_secret(&self.sandbox, &Output { code: None, stdout: String::new(), stderr });
    }
}

#[track_caller]
fn assert_replied(result: &Value) {
    assert_eq!(result["is_error"], false, "{result}");
    assert_eq!(result["result"], REPLY, "{result}");
}

/// 第 8 列：端點改用新 CA、同一路徑換成新的一對 → 下一輪以新憑證成功。
#[test]
fn rotated_certificate_is_used_without_a_restart() {
    let case = Case::new();
    let mut session = Session::start(&case.sandbox);
    assert_replied(&session.turn());
    assert_eq!(case.last_seen(), case.old.der());

    case.endpoint.trust(&case.new_ca);
    install(&case.sandbox, &case.new.cert_pem(), &case.new.encrypted_key_pem());
    assert_replied(&session.turn());
    assert_eq!(case.last_seen(), case.new.der());
    assert!(debug_log(&case.sandbox).contains("client certificate reloaded"));
    case.finish();
}

/// 第 9 列：關閉重新讀取時，同樣的輪替會失敗。
#[test]
fn reload_can_be_disabled() {
    let mut case = Case::new();
    case.sandbox = case.sandbox.with(DISABLE, "1");
    let mut session = Session::start(&case.sandbox);
    assert_replied(&session.turn());

    case.endpoint.trust(&case.new_ca);
    install(&case.sandbox, &case.new.cert_pem(), &case.new.encrypted_key_pem());
    let failed = session.turn();
    assert_eq!(failed["is_error"], true, "{failed}");
    assert_eq!(case.last_seen(), case.old.der());
    assert!(!debug_log(&case.sandbox).contains("client certificate reloaded"));
    case.finish();
}

/// 第 10 列：只換了憑證（與私鑰不相符）→ 保留舊憑證，端點改回舊 CA 後可繼續使用。
#[test]
fn mismatched_files_keep_the_old_certificate() {
    let case = Case::new();
    let mut session = Session::start(&case.sandbox);
    assert_replied(&session.turn());

    case.endpoint.trust(&case.new_ca);
    install(&case.sandbox, &case.new.cert_pem(), &case.old.encrypted_key_pem());
    let failed = session.turn();
    assert_eq!(failed["is_error"], true, "{failed}");
    assert!(debug_log(&case.sandbox).contains("client certificate not reloaded: "));

    case.endpoint.trust(&case.old_ca);
    let before = case.endpoint.seen().len();
    assert_replied(&session.turn());
    assert!(case.endpoint.seen().len() > before);
    assert_eq!(case.last_seen(), case.old.der());
    case.finish();
}
