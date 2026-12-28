//! `deny_read_hit_allowing`：allowRead 只在嚴格更深時重新開放，同路徑時 denyRead 優先（SA-340 裁決 6、8）。

use super::*;

fn cwd() -> PathBuf {
    PathBuf::from("/work/proj")
}
fn home() -> PathBuf {
    PathBuf::from("/home/tester")
}

#[test]
fn allow_read_reopens_only_strictly_deeper_paths() {
    let deny = vec!["/home/tester/.aws".to_string()];
    let h = Some(home());
    // 較深的 allowRead 放行其所列的檔案。
    let allow = vec!["/home/tester/.aws/credentials".to_string()];
    assert_eq!(deny_read_hit_allowing("cat /home/tester/.aws/credentials", &deny, &allow, &cwd(), h.as_deref()), None);
    assert!(deny_read_hit_allowing("cat /home/tester/.aws/config", &deny, &allow, &cwd(), h.as_deref()).is_some());
    // 較寬的 allowRead（~/）不能重新開放。
    let wide = vec!["/home/tester".to_string()];
    assert!(deny_read_hit_allowing("cat /home/tester/.aws/credentials", &deny, &wide, &cwd(), h.as_deref()).is_some());
}

#[test]
fn deny_wins_on_same_or_deeper_path() {
    // 同一路徑另有更深的 denyRead 時，denyRead 優先。
    let deny = vec!["/work/proj".to_string(), "/work/proj/a".to_string()];
    let allow = vec!["/work/proj".to_string()];
    assert!(deny_read_hit_allowing("cat /work/proj/a", &deny, &allow, &cwd(), None).is_some());
    // 同層 allow 與 deny 相同路徑：denyRead 優先。
    let deny = vec!["/work/proj/a".to_string()];
    let allow = vec!["/work/proj/a".to_string()];
    assert!(deny_read_hit_allowing("cat /work/proj/a", &deny, &allow, &cwd(), None).is_some());
}
