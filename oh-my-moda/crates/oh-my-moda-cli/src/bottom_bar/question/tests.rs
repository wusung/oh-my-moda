//! 詢問的排版：完整顯示，或完全不顯示主機名稱。

use super::super::edit::Shown;
use super::super::layout::{compose, Content};

fn content(host: &str) -> Content {
    Content {
        label: "❯ ".into(),
        input: Shown { text: "draft".into(), caret: 5 },
        status: vec!["s".into(); 9],
        mode: "mode".into(),
        question: Some((format!("Allow {host} in the sandbox?"), "ctrl+x o this session · ctrl+x d deny".into())),
        ..Default::default()
    }
}

#[test]
fn the_question_sits_above_the_input_and_keeps_the_draft() {
    let l = compose(&content("a.test"), (80, 30));
    assert!(l.asked);
    assert_eq!(l.rows[..3], ["", "╭ Allow a.test in the sandbox?", "╰ ctrl+x o this session · ctrl+x d deny"]);
    assert_eq!(l.rows[l.caret.0 as usize], "❯ draft");
}

/// 任何終端大小都要保留對話區；標示為完整顯示時，主機名稱一定全部看得到。
#[test]
fn long_names_are_shown_whole_or_not_at_all() {
    let host = "abcdefghi.".repeat(25) + "zz";
    let (mut whole, mut hidden) = (0, 0);
    for rows in 10..60 {
        for cols in [20, 40, 80, 200] {
            let l = compose(&content(&host), (cols, rows));
            assert!(l.rows.len() as u16 + 2 <= rows, "{cols}x{rows}: {}", l.rows.len());
            let text: String = l.rows.iter().map(|r| r.trim_start_matches(['╭', '│', '╰']).trim()).collect();
            assert_eq!(l.asked, text.contains(&host), "{cols}x{rows}");
            if l.asked { whole += 1 } else { hidden += 1 }
        }
    }
    assert!(whole > 0 && hidden > 0, "兩種情況都要測到：{whole} {hidden}");
}

#[test]
fn no_question_means_no_extra_rows() {
    let plain = Content { question: None, ..content("a.test") };
    let l = compose(&plain, (80, 30));
    assert!(!l.asked && !l.rows.concat().contains("sandbox"));
}
