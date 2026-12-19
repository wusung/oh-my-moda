//! Unit tests for `settings::vim` (REQ-077 / FR-077-01～06).

use super::*;

#[test]
fn editor_mode_deserializes_vim_and_default() {
    let vim: VimSettings = serde_json::from_str(r#"{"editorMode": "vim"}"#).unwrap();
    assert_eq!(vim.editor_mode, EditorMode::Vim);
    let vim: VimSettings = serde_json::from_str(r#"{"editorMode": "default"}"#).unwrap();
    assert_eq!(vim.editor_mode, EditorMode::Default);
    let vim: VimSettings = serde_json::from_str("{}").unwrap();
    assert_eq!(vim.editor_mode, EditorMode::Default);
}

#[test]
fn vim_insert_mode_remaps_keeps_only_valid_two_char_to_esc() {
    let raw = vec![
        ("jj".to_string(), "<Esc>".to_string()),   // 有效
        ("jk".to_string(), "<Esc>".to_string()),   // 有效
        ("j".to_string(), "<Esc>".to_string()),    // 長度不符，忽略
        ("jjk".to_string(), "<Esc>".to_string()),  // 長度不符，忽略
        ("jj".to_string(), "<Enter>".to_string()), // 目標不符，忽略
        ("  ".to_string(), "<Esc>".to_string()),   // 空白非可列印，忽略
    ];
    let kept = parse_vim_insert_mode_remaps(&raw);
    assert_eq!(kept.len(), 2);
    assert!(kept.contains(&("jj".to_string(), "<Esc>".to_string())));
    assert!(kept.contains(&("jk".to_string(), "<Esc>".to_string())));
}

#[test]
fn vim_remap_window_is_one_second() {
    assert_eq!(VIM_REMAP_WINDOW_MS, 1_000);
}

#[test]
fn vim_settings_round_trip() {
    let json = r#"{"editorMode": "vim", "vimInsertModeRemaps": {"jj": "<Esc>", "jk": "<Enter>"}}"#;
    let vim: VimSettings = serde_json::from_str(json).unwrap();
    assert_eq!(vim.editor_mode, EditorMode::Vim);
    assert_eq!(vim.vim_insert_mode_remaps.len(), 2);
    // 解析後保留原始映射；過濾由 parse_vim_insert_mode_remaps 於消費端執行。
    assert!(vim.vim_insert_mode_remaps.contains_key("jj"));
    assert!(vim.vim_insert_mode_remaps.contains_key("jk"));
}
