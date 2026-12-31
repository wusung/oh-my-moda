use super::*;

fn parts() -> SystemPromptParts {
    SystemPromptParts { before: vec!["A".into(), "B".into()], after: vec!["C".into()], reminder: None }
}

#[test]
fn render_inserts_claude_md_between_before_and_after() {
    // 有指示檔：與舊的整串 join 相同（元素順序不變）。
    assert_eq!(parts().render(Some("M")).as_deref(), Some("A\n\nB\n\nM\n\nC"));
}

#[test]
fn render_without_claude_md_matches_old_join_of_same_elements() {
    // 對照組：沒有指示檔時，只少那一個元素，其餘位元組相同。
    assert_eq!(parts().render(None).as_deref(), Some("A\n\nB\n\nC"));
}

#[test]
fn render_empty_is_none() {
    assert_eq!(SystemPromptParts::default().render(None), None);
    assert_eq!(SystemPromptParts::default().render(Some("   ")), None);
}

#[test]
fn render_swaps_only_the_middle_segment() {
    // 壓縮後只換指示檔：前後兩段的位元組不變。
    let p = parts();
    let before_render = p.render(Some("OLD")).unwrap();
    let after_render = p.render(Some("NEW-CONTENT")).unwrap();
    assert!(before_render.starts_with("A\n\nB\n\n") && before_render.ends_with("\n\nC"));
    assert!(after_render.starts_with("A\n\nB\n\n") && after_render.ends_with("\n\nC"));
    assert_eq!(after_render, "A\n\nB\n\nNEW-CONTENT\n\nC");
}

#[test]
fn render_reminder_excludes_claude_md_from_system() {
    // reminder 為 Some 時，render 不把指示檔放進 system。
    let p = SystemPromptParts {
        before: vec!["REPLACE".into()],
        after: vec!["APPEND".into()],
        reminder: Some(vec!["CLAUDE-MD".into(), "ENV".into()]),
    };
    assert_eq!(p.render(Some("CLAUDE-MD-CONTENT")).as_deref(), Some("REPLACE\n\nAPPEND"));
    // render_reminder：指示檔在最前，接 reminder 各段。
    assert_eq!(
        p.render_reminder(Some("CLAUDE-MD-CONTENT")).as_deref(),
        Some("CLAUDE-MD-CONTENT\n\nCLAUDE-MD\n\nENV")
    );
}

#[test]
fn render_reminder_none_when_reminder_is_none() {
    assert_eq!(parts().render_reminder(Some("M")).as_deref(), None);
    assert_eq!(SystemPromptParts::default().render_reminder(None), None);
}

#[test]
fn render_reminder_empty_is_none() {
    // 全空白（無指示檔、reminder 清單空）回 None。
    let p = SystemPromptParts { before: vec![], after: vec![], reminder: Some(vec![]) };
    assert_eq!(p.render_reminder(None), None);
    assert_eq!(p.render_reminder(Some("   ")), None);
}

#[test]
fn render_replace_full_blank_is_none() {
    // 全空白的取代文字：before 空、claude_md 不進 system（reminder 是 Some）、after 空 → render None。
    let p = SystemPromptParts {
        before: vec![],
        after: vec![],
        reminder: Some(vec!["ENV".into()]),
    };
    assert_eq!(p.render(Some("CLAUDE-MD")).as_deref(), None);
    // render_reminder 仍有內容：claude_md + reminder。
    assert_eq!(
        p.render_reminder(Some("CLAUDE-MD")).as_deref(),
        Some("CLAUDE-MD\n\nENV")
    );
}

#[test]
fn render_reminder_none_when_bare() {
    // --bare：reminder 是空清單、無 claude_md → render_reminder 為 None。
    let p = SystemPromptParts {
        before: vec!["R".into()],
        after: vec![],
        reminder: Some(vec![]),
    };
    assert_eq!(p.render(None).as_deref(), Some("R"));
    assert_eq!(p.render_reminder(None), None);
}

#[test]
fn cell_is_shared_and_updatable_through_shared_reference() {
    let cell = new_claude_md_cell(Some("v1".into()));
    let other = cell.clone();
    write_claude_md(&other, Some("v2".into()));
    assert_eq!(read_claude_md(&cell).as_deref(), Some("v2"));
}

#[test]
fn omit_memory_then_reload_keeps_no_memory() {
    let cell = new_claude_md_cell(Some("block".into()));
    cell.set_memory(Some("mem".into()));
    assert_eq!(read_claude_md(&cell).as_deref(), Some("block\n\nmem"));
    cell.omit_memory();
    assert_eq!(read_claude_md(&cell).as_deref(), Some("block"));
    // 子代理：omit_memory 之後，再載入記憶仍不寫入
    cell.set_memory(Some("mem2".into()));
    assert_eq!(read_claude_md(&cell).as_deref(), Some("block"));
}
