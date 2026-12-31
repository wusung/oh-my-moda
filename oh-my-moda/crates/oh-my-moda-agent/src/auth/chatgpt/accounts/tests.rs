use super::*;

const SECRET_ACCESS: &str = "at-0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const SECRET_REFRESH: &str = "rt-0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const SECRET_ID: &str = "id-0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn tokens() -> Tokens {
    Tokens {
        access_token: SECRET_ACCESS.to_string(),
        refresh_token: SECRET_REFRESH.to_string(),
        id_token: SECRET_ID.to_string(),
        scopes: vec!["chatgpt.tokens.use.direct".to_string()],
        expires_at: 1790003600,
        earliest_refresh_at: None,
    }
}

fn account(client_id: &str, subject: &str) -> Account {
    Account {
        client_id: client_id.to_string(),
        subject: subject.to_string(),
        email: Some(format!("{client_id}@example.com")),
        tokens: Some(tokens()),
    }
}

fn new_store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("建立暫存目錄");
    let store = Store::at(dir.path());
    (dir, store)
}

#[test]
fn missing_file_is_empty_saved() {
    let (_dir, store) = new_store();
    let saved = store.load().expect("不存在應回傳空的 Saved");
    assert!(saved.accounts().is_empty());
    assert!(saved.active().is_none());
}

#[test]
fn write_then_read_round_trip() {
    let (dir, store) = new_store();
    let a1 = account("cid-1", "sub-1");
    let a2 = account("cid-2", "sub-2");
    store.update(|saved| {
        saved.sign_in(a1);
        saved.sign_in(a2);
        Ok(())
    }).expect("寫入應成功");
    let saved = store.load().expect("重讀應成功");
    assert_eq!(saved.accounts().len(), 2);
    assert_eq!(saved.active().map(|a| a.client_id.as_str()), Some("cid-2"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&dir.path().join(SUBDIR).join(FILE_NAME)), FILE_MODE, "檔案應為 0600");
        assert_eq!(mode(&dir.path().join(SUBDIR)), DIR_MODE, "目錄應為 0700");
    }
}

#[test]
fn change_error_leaves_file_unchanged() {
    let (_dir, store) = new_store();
    store.update(|saved| {
        saved.sign_in(account("cid-1", "sub-1"));
        Ok(())
    }).expect("第一次寫入");
    let before = std::fs::read(store.file_path()).expect("讀取檔案內容");
    let err = store
        .update(|_saved| -> Result<()> { Err(anyhow::anyhow!("失敗")) })
        .unwrap_err();
    let _ = err;
    let after = std::fs::read(store.file_path()).expect("讀取檔案內容");
    assert_eq!(before, after, "change 回錯誤時檔案應逐位元不變");
}

#[test]
fn bad_json_is_error_and_file_unchanged() {
    let (_dir, store) = new_store();
    std::fs::create_dir_all(store.dir()).expect("建立目錄");
    std::fs::write(store.file_path(), "{ not valid json").expect("寫入壞 JSON");
    let before = std::fs::read(store.file_path()).expect("讀取檔案內容");
    assert!(store.load().is_err(), "壞 JSON load 應回錯誤");
    assert!(
        store.update(|_| Ok(())).is_err(),
        "壞 JSON update 應回錯誤"
    );
    let after = std::fs::read(store.file_path()).expect("讀取檔案內容");
    assert_eq!(before, after, "壞 JSON 時檔案不得變動");

    // 版本不是 1 也回錯誤，不覆寫。
    std::fs::write(store.file_path(), r#"{"version": 2}"#).expect("寫入版本 2");
    let before = std::fs::read(store.file_path()).expect("讀取檔案內容");
    assert!(store.load().is_err());
    assert_eq!(std::fs::read(store.file_path()).unwrap(), before);
}

#[test]
fn same_email_two_accounts_both_kept() {
    let (_dir, store) = new_store();
    store.update(|saved| {
        saved.sign_in(Account {
            client_id: "cid-a".to_string(),
            subject: "sub-a".to_string(),
            email: Some("same@example.com".to_string()),
            tokens: None,
        });
        saved.sign_in(Account {
            client_id: "cid-b".to_string(),
            subject: "sub-b".to_string(),
            email: Some("same@example.com".to_string()),
            tokens: None,
        });
        Ok(())
    }).expect("兩筆寫入");
    let saved = store.load().unwrap();
    assert_eq!(saved.accounts().len(), 2, "相同電子郵件的兩個身分都應保留");
}

#[test]
fn sign_in_same_identity_once() {
    let (_dir, store) = new_store();
    let acc = account("cid-1", "sub-1");
    store.update(|saved| {
        saved.sign_in(acc.clone());
        saved.sign_in(account("cid-1", "sub-1"));
        Ok(())
    }).expect("兩次 sign_in");
    let saved = store.load().unwrap();
    assert_eq!(saved.accounts().len(), 1, "同一身分兩次只應有一筆");
    assert_eq!(saved.active().map(|a| a.client_id.as_str()), Some("cid-1"));
}

/// 再次登入較早的帳號時，使用中的是它，不是清單最後一筆。
#[test]
fn signing_in_again_activates_that_account() {
    let mut saved = Saved::new();
    for id in ["1", "2", "1"] {
        saved.sign_in(account(&format!("cid-{id}"), &format!("sub-{id}")));
    }
    assert_eq!(saved.accounts().len(), 2);
    assert_eq!(saved.active().map(|a| a.client_id.as_str()), Some("cid-1"));
}

/// 欄位型別錯誤時，錯誤訊息不含檔案內容。
#[test]
fn load_error_does_not_contain_the_content() {
    let (_dir, store) = new_store();
    let content = serde_json::json!({"version": 1, "host_id": null, "active": null,
        "accounts": [{"client_id": "c", "subject": "s", "email": null, "tokens": SECRET_ACCESS}]});
    std::fs::create_dir_all(store.dir()).expect("建立目錄");
    std::fs::write(store.file_path(), content.to_string()).unwrap();
    let error = format!("{:#}", store.load().err().expect("應回錯誤"));
    assert!(error.contains("is not valid (line 1") && !error.contains("0123456789"), "{error}");
}

#[test]
fn clear_tokens_keeps_identity() {
    let (_dir, store) = new_store();
    store.update(|saved| {
        saved.sign_in(account("cid-1", "sub-1"));
        Ok(())
    }).expect("寫入");
    assert!(store.update(|saved| Ok(saved.clear_tokens("cid-1", "sub-1"))).unwrap());
    assert!(!store.update(|saved| Ok(saved.clear_tokens("cid-9", "sub-9"))).unwrap(), "不存在應回 false");
    let saved = store.load().unwrap();
    assert_eq!(saved.accounts().len(), 1);
    assert!(saved.accounts()[0].tokens.is_none(), "clear_tokens 後 token 不應在檔案內");
    let content = std::fs::read_to_string(store.file_path()).unwrap();
    assert!(!content.contains(SECRET_ACCESS), "access_token 不得出現在檔案內");
    assert!(!content.contains(SECRET_REFRESH), "refresh_token 不得出現在檔案內");
    assert!(!content.contains(SECRET_ID), "id_token 不得出現在檔案內");
}

#[test]
fn host_id_is_stable_uuid() {
    let (_dir, store) = new_store();
    let id1 = store.host_id().unwrap();
    let id2 = store.host_id().unwrap();
    assert_eq!(id1, id2, "host_id 兩次應相同");
    assert!(id1.starts_with("urn:uuid:"), "host_id 應為 urn:uuid:{id1}");
    let uuid = uuid::Uuid::parse_str(&id1["urn:uuid:".len()..]).expect("解析 UUID");
    assert_eq!(uuid.get_version_num(), 4, "應為 UUID v4");
}

#[test]
fn concurrent_updates_store_all_accounts() {
    let (td, store) = new_store(); // td 暫存目錄須在兩個執行緒結束前保持存活
    let mut handles = Vec::new();
    for thread_id in 0..2usize {
        let s = Store::at(td.path());
        handles.push(std::thread::spawn(move || {
            for i in 0..50usize {
                let n = thread_id * 50 + i;
                s.update(|saved| {
                    saved.sign_in(Account {
                        client_id: format!("cid-{n}"),
                        subject: format!("sub-{n}"),
                        email: None,
                        tokens: None,
                    });
                    Ok(())
                }).expect("update 應成功");
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let saved = store.load().unwrap();
    assert_eq!(saved.accounts().len(), 100, "兩個執行緒各 50 筆應共 100 筆");
}

#[test]
fn tokens_and_account_debug_do_not_leak_secrets() {
    let t = tokens();
    let debug = format!("{t:?}");
    assert!(!debug.contains(SECRET_ACCESS), "access_token 洩漏：{debug}");
    assert!(!debug.contains(SECRET_REFRESH), "refresh_token 洩漏：{debug}");
    assert!(!debug.contains(SECRET_ID), "id_token 洩漏：{debug}");

    let acc = account("cid-1", "sub-1");
    // 先確認這三個值確實放進結構內（測試才有意義）。
    assert_eq!(acc.tokens.as_ref().unwrap().access_token, SECRET_ACCESS);
    assert_eq!(acc.tokens.as_ref().unwrap().refresh_token, SECRET_REFRESH);
    assert_eq!(acc.tokens.as_ref().unwrap().id_token, SECRET_ID);
    let debug = format!("{acc:?}");
    assert!(!debug.contains(SECRET_ACCESS), "account access_token 洩漏：{debug}");
    assert!(!debug.contains(SECRET_REFRESH), "account refresh_token 洩漏：{debug}");
    assert!(!debug.contains(SECRET_ID), "account id_token 洩漏：{debug}");
}

/// 最後登入的帳號是使用中的帳號；切換到其他有 token 的帳號後，兩筆都還在。
#[test]
fn activate_switches_to_a_signed_in_account() {
    let mut saved = Saved::new();
    saved.sign_in(account("cid-1", "sub-1"));
    saved.sign_in(account("cid-2", "sub-2"));
    assert_eq!(saved.active().unwrap().client_id, "cid-2");
    assert!(saved.activate("cid-1", "sub-1"));
    assert_eq!(saved.active().unwrap().client_id, "cid-1");
    assert_eq!(saved.accounts().len(), 2);
}

/// client ID 與 subject 都要相符，而且要有 token；否則使用中的帳號不變。
#[test]
fn activate_refuses_unknown_and_signed_out_accounts() {
    let mut saved = Saved::new();
    saved.sign_in(account("cid-2", "sub-2"));
    saved.sign_in(account("cid-1", "sub-1"));
    assert!(saved.clear_tokens("cid-2", "sub-2"));
    for (client_id, subject) in [("cid-9", "sub-9"), ("cid-2", "sub-1"), ("cid-2", "sub-2")] {
        assert!(!saved.activate(client_id, subject), "{client_id} {subject}");
        assert_eq!(saved.active().unwrap().client_id, "cid-1", "{client_id} {subject}");
    }
}

#[cfg(unix)]
#[test]
fn saving_removes_leftover_temp_files_only() {
    let (dir, store) = new_store();
    store.update(|saved| Ok(saved.sign_in(account("cid-1", "sub-1")))).expect("第一次寫入");
    let inside = |name: &str| dir.path().join(SUBDIR).join(name);
    let kept = [".tmp-abc", ".tmp-abcdefg", ".tmp-ab.def", "tmp-abc123", "notes"];
    for name in kept.iter().chain([&".tmp-aB3xY9"]) {
        std::fs::write(inside(name), SECRET_REFRESH).unwrap();
    }
    std::fs::create_dir(inside(".tmp-dir123")).unwrap();
    store.update(|saved| Ok(saved.sign_in(account("cid-2", "sub-2")))).expect("第二次寫入");
    assert!(!inside(".tmp-aB3xY9").exists());
    assert!(kept.iter().chain([&".tmp-dir123"]).all(|name| inside(name).exists()));
    assert_eq!(store.load().unwrap().accounts().len(), 2);
}

#[cfg(unix)]
#[test]
fn a_symlinked_directory_is_not_written() {
    let (dir, store) = new_store();
    let elsewhere = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), dir.path().join(SUBDIR)).unwrap();
    assert!(store.update(|saved| Ok(saved.sign_in(account("cid-1", "sub-1")))).is_err());
    assert_eq!(std::fs::read_dir(elsewhere.path()).unwrap().count(), 0);
}

#[test]
fn reading_does_not_create_the_directory() {
    let (dir, store) = new_store();
    assert!(store.load().unwrap().accounts().is_empty());
    assert!(!dir.path().join(SUBDIR).exists());
}

/// 說明只給一次：先前只記住身分（沒有 token）不算看過；登出不清除。
#[test]
fn the_notice_is_taken_once_and_survives_sign_out() {
    let (dir, store) = new_store();
    let identity = Account { tokens: None, ..account("cid-1", "sub-1") };
    store.update(|saved| Ok(saved.remember(identity))).expect("只記住身分");
    store.update(|saved| Ok(saved.sign_in(account("cid-1", "sub-1")))).expect("登入");
    assert!(store.take_notice().unwrap());
    store.update(|saved| Ok(saved.clear_tokens("cid-1", "sub-1"))).expect("登出");
    let file = std::fs::read_to_string(dir.path().join(SUBDIR).join(FILE_NAME)).unwrap();
    assert!(!file.contains(SECRET_ACCESS) && !file.contains(SECRET_REFRESH) && !file.contains(SECRET_ID), "{file}");
    store.update(|saved| Ok(saved.sign_in(account("cid-1", "sub-1")))).expect("再次登入");
    assert!(!store.take_notice().unwrap());
}
