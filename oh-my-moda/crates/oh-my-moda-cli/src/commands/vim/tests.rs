//! Unit tests for `ommd vim` (REQ-077 / FR-077-01).

use super::*;
use oh_my_moda_config::settings::vim::{EditorMode, VimSettings};

#[test]
fn vim_status_reflects_settings() {
    let settings = VimSettings {
        editor_mode: EditorMode::Vim,
        vim_insert_mode_remaps: [("jj".to_string(), "<Esc>".to_string())]
            .into_iter()
            .collect(),
    };
    let st = vim_status(&settings);
    assert_eq!(st.editor_mode, EditorMode::Vim);
    assert_eq!(st.vim_insert_mode_remaps.len(), 1);
    assert_eq!(st.vim_insert_mode_remaps[0].0, "jj");
    assert_eq!(st.vim_insert_mode_remaps[0].1, "<Esc>");
}

#[test]
fn vim_status_filters_invalid_remaps() {
    let settings = VimSettings {
        editor_mode: EditorMode::Vim,
        vim_insert_mode_remaps: [
            ("jj".to_string(), "<Esc>".to_string()),
            ("j".to_string(), "<Esc>".to_string()), // 長度不符，應被過濾
        ]
        .into_iter()
        .collect(),
    };
    let st = vim_status(&settings);
    assert_eq!(st.vim_insert_mode_remaps.len(), 1);
    assert_eq!(st.vim_insert_mode_remaps[0].0, "jj");
}

#[test]
fn vim_default_status_is_disabled() {
    let settings = VimSettings::default();
    let st = vim_status(&settings);
    assert_eq!(st.editor_mode, EditorMode::Default);
    assert!(st.vim_insert_mode_remaps.is_empty());
}

#[test]
fn run_enable_disable_does_not_panic() {
    run(VimArgs {
        enable: true,
        disable: false,
    });
    run(VimArgs {
        enable: false,
        disable: true,
    });
}

// ---------------------------------------------------------------------------
// D-246：--enable / --disable 不得宣稱改變任何會話（FR-077-11）
// ---------------------------------------------------------------------------

#[test]
fn vim_enable_message_does_not_claim_session_change() {
    let msg = vim_enable_message();
    assert!(msg.contains("不改變目前會話"), "{msg}");
    assert!(!msg.contains("本會話"), "{msg}");
    assert!(!msg.contains("生效"), "{msg}");
    assert!(msg.contains("vim.editor_mode ="), "{msg}");
}

#[test]
fn vim_disable_message_does_not_claim_session_change() {
    let msg = vim_disable_message();
    assert!(msg.contains("不改變目前會話"), "{msg}");
    assert!(!msg.contains("本會話"), "{msg}");
    assert!(!msg.contains("生效"), "{msg}");
    assert!(msg.contains("vim.editor_mode ="), "{msg}");
}
