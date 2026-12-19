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
