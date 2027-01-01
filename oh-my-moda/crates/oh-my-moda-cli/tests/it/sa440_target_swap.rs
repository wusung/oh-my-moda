//! SA-440：詢問停留期間寫入目標被換成連結（含 hard link）時拒絕（PR 1）。
//!
//! 互動 PTY：模型要求寫入，出現 `Allow this action? [y/n]:` 詢問提示後，在檔案系統
//! 把目標換成連結／hard link，再核准（`y`）。期望因 pin 比對失敗而拒絕；外部檔案
//! 內容不變，拒絕訊息不得洩漏外部內容。對照：不換檔時正常寫入。
//!
//! 依 FR-250-03-11、AC-250-03-11、PM 裁決（hard link 拒、NotebookEdit 比照 Write）。
#![cfg(unix)]

use crate::d184_support::{tool, Sandbox};
use serde_json::json;
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::time::Duration;

const EXTERNAL: &str = "proj/external.txt";
const SECRET: &str = "SECRET OUTSIDE\n";

/// 建立硬連結（此 toolchain `std::os::unix::fs::hard_link` 不可用，改用 libc::link）。
#[cfg(unix)]
fn hard_link(src: &std::path::Path, dst: &std::path::Path) -> io::Result<()> {
    use std::ffi::CString;
    unsafe {
        let rc = libc::link(
            CString::new(src.as_os_str().as_encoded_bytes()).unwrap().as_ptr(),
            CString::new(dst.as_os_str().as_encoded_bytes()).unwrap().as_ptr(),
        );
        if rc != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

fn seed(sb: &Sandbox, rel: &str, content: &str) {
    let p = sb.path(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&p, content).unwrap();
}

/// 模型發出一次寫入工具呼叫；詢問提示出現時執行 `swap` 換檔，再核准（`y`）。
fn call_then_swap(sb: &Sandbox, call: serde_json::Value, swap: impl FnOnce(&Sandbox)) -> String {
    let (mut tui, _stub) = sb.turn(&["--permission-mode", "manual"], vec![call]);
    tui.prompt(); // 等詢問提示
    swap(sb); // 核准前換檔
    tui.send("y\r");
    std::thread::sleep(Duration::from_millis(500));
    tui.raw()
}

fn write_call(rel: &str) -> serde_json::Value {
    tool("write", json!({"path": rel, "content": "REPLACED\n"}))
}

fn edit_call(rel: &str) -> serde_json::Value {
    tool("edit", json!({"path": rel, "old_string": "original\n", "new_string": "modified\n"}))
}

fn notebook_call(rel: &str) -> serde_json::Value {
    tool(
        "NotebookEdit",
        json!({
            "notebook_path": rel,
            "cell_id": "cell-0",
            "new_source": ["print(1)\n"],
            "edit_mode": "replace",
        }),
    )
}

/// 核准但未換檔：寫入應成功。（ommd cwd=proj，模型傳入相對路徑 `f.txt`）
#[test]
fn write_not_swapped_writes() {
    let sb = Sandbox::new();
    seed(&sb, "proj/f.txt", "original\n");
    let raw = call_then_swap(&sb, write_call("f.txt"), |_| {});
    assert_eq!(fs::read_to_string(sb.path("proj/f.txt")).unwrap(), "REPLACED\n");
    assert!(!raw.contains("refusing"), "{raw}");
}

/// 目標換成指向專案外檔案的連結 → Write 拒絕，外部不變，輸出不含外部內容。
#[test]
fn write_swapped_to_external_symlink_is_refused() {
    let sb = Sandbox::new();
    seed(&sb, "proj/f.txt", "original\n");
    seed(&sb, EXTERNAL, SECRET);
    let raw = call_then_swap(&sb, write_call("f.txt"), |sb| {
        fs::remove_file(sb.path("proj/f.txt")).unwrap();
        symlink(sb.path(EXTERNAL), sb.path("proj/f.txt")).unwrap();
    });
    assert_eq!(fs::read_to_string(sb.path(EXTERNAL)).unwrap(), SECRET);
    assert!(sb.path("proj/f.txt").symlink_metadata().unwrap().file_type().is_symlink());
    assert_ne!(fs::read_to_string(sb.path("proj/f.txt")).ok().as_deref(), Some("REPLACED\n"));
    assert!(!raw.contains(SECRET), "輸出不得洩漏外部內容：{raw}");
    assert!(raw.contains("refusing"), "{raw}");
}

/// Edit 目標換成外部連結 → 拒絕，外部不變。
#[test]
fn edit_swapped_to_external_symlink_is_refused() {
    let sb = Sandbox::new();
    seed(&sb, "proj/f.txt", "original\n");
    seed(&sb, EXTERNAL, SECRET);
    let raw = call_then_swap(&sb, edit_call("f.txt"), |sb| {
        fs::remove_file(sb.path("proj/f.txt")).unwrap();
        symlink(sb.path(EXTERNAL), sb.path("proj/f.txt")).unwrap();
    });
    assert_eq!(fs::read_to_string(sb.path(EXTERNAL)).unwrap(), SECRET);
    assert!(sb.path("proj/f.txt").symlink_metadata().unwrap().file_type().is_symlink());
    assert!(!raw.contains(SECRET));
    assert!(raw.contains("refusing"), "{raw}");
}

/// NotebookEdit 內容變更且目標換成外部連結 → 比照 Write 拒絕。
#[test]
fn notebook_edit_swapped_to_external_symlink_is_refused() {
    let sb = Sandbox::new();
    seed(
        &sb,
        "proj/nb.ipynb",
        r#"{"cells":[{"cell_type":"code","id":"cell-0","source":["print(0)\n"]}],"metadata":{},"nbformat":4,"nbformat_minor":4}"#,
    );
    seed(&sb, EXTERNAL, SECRET);
    let raw = call_then_swap(&sb, notebook_call("nb.ipynb"), |sb| {
        fs::remove_file(sb.path("proj/nb.ipynb")).unwrap();
        symlink(sb.path(EXTERNAL), sb.path("proj/nb.ipynb")).unwrap();
    });
    assert_eq!(fs::read_to_string(sb.path(EXTERNAL)).unwrap(), SECRET);
    assert!(sb.path("proj/nb.ipynb").symlink_metadata().unwrap().file_type().is_symlink());
    assert!(!raw.contains(SECRET));
    assert!(raw.contains("refusing"), "{raw}");
}

/// 父目錄換成連結 → 拒絕。
#[test]
fn parent_dir_swapped_to_symlink_is_refused() {
    let sb = Sandbox::new();
    fs::create_dir_all(sb.path("proj/sub")).unwrap();
    seed(&sb, "proj/sub/f.txt", "original\n");
    seed(&sb, EXTERNAL, SECRET);
    let raw = call_then_swap(&sb, write_call("sub/f.txt"), |sb| {
        let sub = sb.path("proj/sub");
        let other = sb.path("proj/other");
        fs::create_dir(&other).unwrap();
        fs::remove_file(sb.path("proj/sub/f.txt")).unwrap();
        fs::remove_dir(&sub).unwrap();
        symlink(other, &sub).unwrap();
    });
    assert_eq!(fs::read_to_string(sb.path(EXTERNAL)).unwrap(), SECRET);
    assert!(!raw.contains(SECRET));
    assert!(raw.contains("refusing"), "{raw}");
}

/// 新檔位置已是連結 → 拒絕，不建立新檔。
#[test]
fn new_file_at_symlink_location_is_refused() {
    let sb = Sandbox::new();
    seed(&sb, EXTERNAL, SECRET);
    let new_path = sb.path("proj/new.txt");
    symlink(sb.path(EXTERNAL), &new_path).unwrap();
    let raw = call_then_swap(&sb, write_call("new.txt"), |_| {});
    assert_eq!(fs::read_to_string(sb.path(EXTERNAL)).unwrap(), SECRET);
    assert!(new_path.symlink_metadata().unwrap().file_type().is_symlink());
    assert!(!raw.contains(SECRET));
    assert!(raw.contains("refusing"), "{raw}");
}

/// 目標換成專案外檔案的 hard link → 拒絕，外部不變（PM 裁決：hard link 拒）。
#[test]
fn write_swapped_to_external_hard_link_is_refused() {
    let sb = Sandbox::new();
    seed(&sb, "proj/f.txt", "original\n");
    seed(&sb, EXTERNAL, SECRET);
    let raw = call_then_swap(&sb, write_call("f.txt"), |sb| {
        fs::remove_file(sb.path("proj/f.txt")).unwrap();
        hard_link(&sb.path(EXTERNAL), &sb.path("proj/f.txt")).unwrap();
    });
    assert_eq!(fs::read_to_string(sb.path(EXTERNAL)).unwrap(), SECRET);
    // 同 inode：讀 f.txt 得到 SECRET，未被寫成 REPLACED
    assert_eq!(fs::read_to_string(sb.path("proj/f.txt")).unwrap(), SECRET);
    assert!(!raw.contains(SECRET));
    assert!(raw.contains("refusing"), "{raw}");
}

/// 對照：詢問前就是 hard link（未換檔）→ 寫入。
#[test]
fn hard_link_that_was_pin_at_judge_time_writes() {
    let sb = Sandbox::new();
    seed(&sb, EXTERNAL, SECRET);
    seed(&sb, "proj/f.txt", "original\n");
    hard_link(&sb.path("proj/f.txt"), &sb.path("proj/f_link.txt")).unwrap(); // 詢問前即為 hard link
    let raw = call_then_swap(&sb, write_call("f.txt"), |_| {});
    assert_eq!(fs::read_to_string(sb.path("proj/f.txt")).unwrap(), "REPLACED\n");
    assert!(!raw.contains("refusing"), "{raw}");
}
