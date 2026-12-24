use super::*;
use crate::tool::worktree_access::state::Entry;

fn state(worktree: &str, branch: Option<&str>) -> WorktreeState {
    WorktreeState {
        common_dir: "/r/.git".into(),
        worktree: worktree.into(),
        original_dir: "/r".into(),
        entry: Entry::Created,
        branch: branch.map(Into::into),
        base: None,
    }
}

#[test]
fn branch_comes_from_the_state_or_the_naming_rule() {
    for (worktree, recorded, expected) in [
        ("/r/.claude/worktrees/worktree-n1", Some("other"), Some("other")),
        ("/r/.claude/worktrees/worktree-n1", None, Some("worktree-n1")),
        ("/r/.claude/worktrees/worktree-a/b", None, Some("worktree-a/b")),
        ("/r/.ommd-worktrees/side", None, Some("side")),
        ("/r/.ommd-worktrees/side/.claude/worktrees/worktree-n1", None, Some("worktree-n1")),
        ("/r/elsewhere", None, None),
    ] {
        assert_eq!(created(&state(worktree, recorded)).as_deref(), expected, "{worktree}");
    }
}

/// 不在 ommd 建立的分支上時，不執行 git。
#[test]
fn other_branches_are_never_deleted() {
    let nowhere = Path::new("/nonexistent");
    for current in [Some("mine"), None] {
        assert!(delete(nowhere, Some("w"), current, true).unwrap_err().starts_with("no branch was deleted"));
    }
    assert!(delete(nowhere, None, Some("mine"), true).unwrap_err().starts_with("no branch was deleted"));
}
