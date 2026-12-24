use super::*;

fn paths(output: &str, separator: u8) -> Vec<PathBuf> {
    parse(output.as_bytes(), separator)
}

#[test]
fn nul_separated_paths_may_contain_newlines() {
    let output = "worktree /r\0HEAD 1\0branch refs/heads/main\0\0worktree /r/a\nworktree /x\0HEAD 2\0detached\0\0";
    assert_eq!(paths(output, 0), [Path::new("/r"), Path::new("/r/a\nworktree /x")]);
}

/// 舊版 git 沒有 `-z`：路徑含換行時只得到截斷的路徑，與實際路徑不同，不會誤認成別的 worktree。
#[test]
fn line_output_takes_only_the_first_field() {
    let output = "worktree /r\nbare\n\nworktree /r/a\nworktree /x\nHEAD 2\nlocked worktree /y\n\n";
    assert_eq!(paths(output, b'\n'), [Path::new("/r"), Path::new("/r/a")]);
}

#[test]
fn the_innermost_worktree_owns_a_path() {
    let list = Worktrees { main: "/r".into(), linked: vec!["/r/w1".into(), "/r/w1/in".into(), "/r/w2".into()] };
    let other = |path: &str| list.other_linked(Path::new(path), Path::new("/r/w1")).is_some();
    assert!(other("/r/w2/f") && other("/r/w1/in/f"));
    assert!(!other("/r/f") && !other("/r/w1/f") && !other("/r/w22/f") && !other("/tmp/f"));
}
