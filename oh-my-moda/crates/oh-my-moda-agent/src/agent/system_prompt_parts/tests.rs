use super::*;

fn parts() -> SystemPromptParts {
    SystemPromptParts { before: vec!["A".into(), "B".into()], after: vec!["C".into()] }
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
fn cell_is_shared_and_updatable_through_shared_reference() {
    let cell = new_claude_md_cell(Some("v1".into()));
    let other = cell.clone();
    write_claude_md(&other, Some("v2".into()));
    assert_eq!(read_claude_md(&cell).as_deref(), Some("v2"));
}
