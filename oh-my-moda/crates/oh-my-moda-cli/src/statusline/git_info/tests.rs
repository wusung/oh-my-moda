//! SA-377 單元測試：git 遠端來源的純解析邏輯（`run_git` 的查詢行為在整合測試
//! `tests/it/sa377_statusline_git.rs` 驗證，第 2 個 commit）。

use super::*;

#[test]
fn https_帶帳密去掉使用者資訊且不進入輸出() {
    // AC-076-11：帶帳密的 origin，欄位正確且整份 JSON 不含 `tok`（此處測解析）。
    let info = parse_origin("https://user:tok@github.com/ex/repo.git").unwrap();
    assert_eq!(info.host, "github.com");
    assert_eq!(info.owner, "ex");
    assert_eq!(info.name, "repo");
    let joined = format!("{}{}{}", info.host, info.owner, info.name);
    assert!(!joined.contains("tok"), "{joined}");
}

#[test]
fn git_at_語法的子群組_owner含斜線() {
    // AC-076-11：`git@gitlab.com:g/sub/r.git` → owner 為 `g/sub`。
    let info = parse_origin("git@gitlab.com:g/sub/r.git").unwrap();
    assert_eq!(info.host, "gitlab.com");
    assert_eq!(info.owner, "g/sub");
    assert_eq!(info.name, "r");
}

#[test]
fn ssh_連接埠不進入_host() {
    let info = parse_origin("ssh://git@gitlab.com:2222/g/sub/r.git").unwrap();
    assert_eq!(info.host, "gitlab.com");
    assert_eq!(info.owner, "g/sub");
    assert_eq!(info.name, "r");
}

#[test]
fn 沒有_git_suffix_照常解析() {
    let info = parse_origin("https://github.com/ex/repo").unwrap();
    assert_eq!(info.host, "github.com");
    assert_eq!(info.owner, "ex");
    assert_eq!(info.name, "repo");
}

#[test]
fn 查詢字串與_fragment不進入欄位() {
    let info = parse_origin("https://github.com/ex/repo.git?a=1&b=2#frag").unwrap();
    assert_eq!(info.host, "github.com");
    assert_eq!(info.owner, "ex");
    assert_eq!(info.name, "repo");
}

#[test]
fn 結尾的_斜線與_git皆被去掉() {
    let info = parse_origin("http://github.com/ex/repo.git/").unwrap();
    assert_eq!(info.host, "github.com");
    assert_eq!(info.owner, "ex");
    assert_eq!(info.name, "repo");
}

#[test]
fn host_port_is_stripped() {
    let info = parse_origin("https://github.com:8443/ex/repo.git").unwrap();
    assert_eq!(info.host, "github.com");
    assert_eq!(info.owner, "ex");
    assert_eq!(info.name, "repo");
}

#[test]
fn 本機路徑不解析() {
    assert!(parse_origin("/home/ubuntu/repo.git").is_none());
    assert!(parse_origin("./repo.git").is_none());
    assert!(parse_origin("repo.git").is_none());
}

#[test]
fn file_url不解析() {
    assert!(parse_origin("file:///home/ubuntu/repo.git").is_none());
}

#[test]
fn 只有一段路徑缺少_owner或_name() {
    assert!(parse_origin("https://github.com/repo").is_none());
    assert!(parse_origin("https://github.com/ex/").is_none());
    assert!(parse_origin("https://github.com/").is_none());
    assert!(parse_origin("").is_none());
}

#[test]
fn 不支援的_scheme不解析() {
    assert!(parse_origin("ftp://host/x/y.git").is_none());
}
