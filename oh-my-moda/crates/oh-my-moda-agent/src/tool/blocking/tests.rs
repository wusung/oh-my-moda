use super::super::read_fence;
use oh_my_moda_config::block::Fence;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// 沒有圍欄（未設 blockReads）時一律放行。
#[test]
fn allows_without_fence_is_permissive() {
    assert!(read_fence::allows(Path::new("/etc/hostname")));
}

/// 圍欄必須帶入阻塞執行緒：漏帶會把圍欄外的檔案也列出；
/// 帶入後，阻塞執行緒內對圍欄外路徑拒絕、內部放行。
#[test]
fn fence_applies_in_the_blocking_thread() {
    let dir = TempDir::new().unwrap();
    let inside = dir.path().join("inside.txt");
    fs::write(&inside, "x").unwrap();

    // outside 必須確實位於圍欄（temp dir）之外。
    let outside = PathBuf::from("/etc/hostname");

    let fence = Fence::for_testing(dir.path().to_path_buf(), vec![dir.path().to_path_buf()]);

    // 沒有帶入圍欄：圍欄外的檔案也會被放行（這正是漏帶圍欄的缺陷）。
    assert!(read_fence::allows(&outside));

    // 帶入圍欄後，阻塞執行緒內對圍欄外路徑拒絕、內部放行。
    let _guard = read_fence::enter_blocking(Some(fence));
    assert!(!read_fence::allows(&outside), "圍欄外的檔案不得出現在阻塞執行緒結果");
    assert!(read_fence::allows(&inside));
    drop(_guard);

    // guard 解除後恢復不限制。
    assert!(read_fence::allows(&outside));
}
