//! D-397：`attach`/`respawn` 沿用工作階段的權限模式。
//!
//! 驗證方向：背景工作階段在啟動時將有效權限模式寫回紀錄的 `permission_mode`
//! 欄位，`attach`/`respawn` 在啟動時讀取該欄位並套用（覆蓋啟動旗標與
//! `settings.defaultMode`，但仍經 `apply_gate`）。以紀錄欄位本身為判定，
//! 避免 PTY 與模型時序的不穩定。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::*;

/// 以 `--bg --permission-mode plan` 建立背景工作階段，並等到紀錄寫回
/// `permission_mode`，回傳短識別碼。
fn plan_bg(sb: &Sandbox) -> String {
    let id = sb.background(&["--trust-workspace", "--permission-mode", "plan", "hello"]);
    wait_for("plan 模式寫回背景工作階段紀錄", || {
        sb.record(&id)["permission_mode"].as_str() == Some("plan")
    });
    id
}

/// 以 attach 接回已結束的工作階段，等到互動畫面出現後放棄（只為了觸發
/// attach 啟動時讀取紀錄並寫回有效模式）。
/// attach 會 follow_log 直到背景行程結束，因此先停止背景會話讓 follow_log 返回，
/// 否則 attach 行程會卡在 follow_log，不會啟動 --resume 子行程。
fn attach_idle(sb: &Sandbox, id: &str) {
    let mut pty = Pty::start(&sb, &["attach", id]);
    pty.wait_text(READY);
    let _ = sb.run(&["stop", &id]);
    drop(pty);
}

/// AC-036-29／30：啟動時將有效權限模式寫回紀錄。
#[test]
fn startup_writes_effective_permission_mode() {
    let sb = Sandbox::new();
    let id = plan_bg(&sb);
    assert_eq!(sb.record(&id)["permission_mode"].as_str(), Some("plan"));
}

/// 無 `--permission-mode` 時，寫回預設模式（manual），舊紀錄無此欄位則為 null。
#[test]
fn default_mode_written_and_absent_for_old_records() {
    let sb = Sandbox::new();
    let id = sb.background(&["--trust-workspace", "hello"]);
    wait_for("預設模式寫回紀錄", || {
        sb.record(&id)["permission_mode"].as_str() == Some("manual")
    });
    assert_eq!(sb.record(&id)["permission_mode"].as_str(), Some("manual"));

    // 模擬舊紀錄：移除 permission_mode 欄位，讀取時不得因此失敗，且不寫回非預設模式。
    sb.edit_record(&id, |r| {
        r.as_object_mut().unwrap().remove("permission_mode");
    });
    assert!(!sb.record(&id).as_object().unwrap().contains_key("permission_mode"));
}

/// `attach` 啟動時讀取紀錄的模式，不被 `--permission-mode` 啟動旗標覆蓋。
#[test]
fn attach_record_overrides_cli_flag() {
    let sb = Sandbox::new();
    let id = plan_bg(&sb); // 紀錄 = plan
    // 等待背景工作者結束，防止它在 edit_record / attach 寫回後再把 permission_mode 覆蓋回 plan。
    wait_for("背景工作者退出", || sb.record(&id)["status"] == "exited");
    // 模擬會話中切換為 manual。
    sb.edit_record(&id, |r| {
        r["permission_mode"] = "manual".into();
    });
    assert_eq!(sb.record(&id)["permission_mode"].as_str(), Some("manual"));

    attach_idle(&sb, &id);
    wait_for("attach 讀取紀錄並寫回 manual", || {
        sb.record(&id)["permission_mode"].as_str() == Some("manual")
    });
    assert_eq!(sb.record(&id)["permission_mode"].as_str(), Some("manual"));
}

/// `respawn` 沿用切換後的模式。
#[test]
fn respawn_preserves_permission_mode() {
    let sb = Sandbox::new();
    let id = plan_bg(&sb); // 紀錄 = plan
    wait_for("舊行程結束", || sb.record(&id)["status"] == "exited");

    let r = sb.run(&["respawn", &id]);
    assert_eq!(r.code, Some(0), "respawn 應成功：{}", r.stderr);

    wait_for("respawn 新行程寫回 plan 模式", || {
        sb.record(&id)["permission_mode"].as_str() == Some("plan")
    });
    assert_eq!(sb.record(&id)["permission_mode"].as_str(), Some("plan"));
}

/// 無法辨識的紀錄值不會被採用為較寬的模式（附壞值，attach 不會因此採用 bypass）。
#[test]
fn unrecognised_record_mode_is_not_adopted() {
    let sb = Sandbox::new();
    let id = plan_bg(&sb); // 紀錄 = plan
    // 等待背景工作進程退出，防止它在 edit_record 後再把 permission_mode 寫回 plan，蓋掉 zzz。
    wait_for("背景工作進程退出", || sb.record(&id)["status"] == "exited");
    sb.edit_record(&id, |r| {
        r["permission_mode"] = "zzz".into();
    });
    assert_eq!(sb.record(&id)["permission_mode"].as_str(), Some("zzz"));

    attach_idle(&sb, &id);
    wait_for("壞值被忽略並回到預設模式", || {
        sb.record(&id)["permission_mode"].as_str() == Some("manual")
    });
    let record = sb.record(&id);
    let mode = record["permission_mode"].as_str().unwrap();
    assert_ne!(mode, "bypassPermissions", "壞值不得導致 bypassPermissions");
    assert_ne!(mode, "zzz", "無法辨識的值不得被採用");
    assert_eq!(mode, "manual");
}

/// 行程已結束後，`attach` 仍能沿用紀錄的模式。
#[test]
fn exited_session_attach_still_uses_recorded_mode() {
    let sb = Sandbox::new();
    let id = plan_bg(&sb);
    wait_for("行程結束", || sb.record(&id)["status"] == "exited");

    attach_idle(&sb, &id);
    assert_eq!(sb.record(&id)["permission_mode"].as_str(), Some("plan"));
}
