//! REQ-304 B（SA-333 第 2 步）：`git status` 放行、其餘 `git` 詢問、與 `cd`、環境變數的組合。

use super::Fx;

#[test]
fn git_status_is_read_only() {
    let fx = Fx::new();
    fx.read_only(&[
        "git status",
        "git status -s",
        "git status --short -b",
        "git status --porcelain",
        "git status --ignored",
        "git status --ignored=matching",
        "git status a.txt",
        "git status -- sub",
        "cd . && git status",
    ]);
    let here = format!("cd {} && git status", fx.at("home/work").display());
    fx.read_only(&[here.as_str()]);
}

#[test]
fn git_status_options_not_in_list_ask() {
    Fx::new().asks(&[
        "git status -u",
        "git status -p",
        "git status --output=z",
        "git status --untracked-files=no",
        "git status -uno",
        "git status --ahead-behind",
        "git status --column",
    ]);
}

#[test]
fn git_status_paths_checked() {
    Fx::new().asks(&["git status ../o.txt", "git status /etc/passwd", "git status ../../out", "git status *", "git status :/", "git status :!sub"]);
}

#[test]
fn git_other_subcommands_ask() {
    Fx::new().asks(&["git log", "git diff", "git show", "git st", "git ls-remote", "git", "git -C . status", "git --no-pager status", "git status -- x; git log"]);
}

#[test]
fn git_with_cd_elsewhere_asks() {
    let fx = Fx::new();
    fx.asks(&[
        "cd sub && git status",
        "command cd sub && git status",
        "git status; cd sub",
        "cd sub && timeout 5 git status",
        "cd sub; git status",
        "cd ..; git status",
    ]);
    // 不論先後：git 在前、cd 在後也拒絕
    fx.asks(&["git status && cd sub"]);
}

#[test]
fn git_env_variables() {
    for var in ["GIT_DIR", "GIT_WORK_TREE", "GIT_EXTERNAL_DIFF", "GIT_CONFIG_GLOBAL", "GIT_INDEX_FILE", "GIT_NOT_A_KNOWN_VAR"] {
        Fx::new().var(var, "x").asks(&["git status"]);
    }
    for var in ["GIT_AUTHOR_NAME", "GIT_COMMITTER_EMAIL", "GIT_OPTIONAL_LOCKS", "GIT_PAGER", "GIT_TERMINAL_PROMPT"] {
        Fx::new().var(var, "x").read_only(&["git status"]);
    }
}

#[test]
fn git_after_changed_command_asks() {
    let mut fx = Fx::new();
    fx.changed = true;
    fx.asks(&["git status"]);
}

/// REQ-304 G5：`cd .` 與目前目錄的絕對路徑併用 git 放行；其他目錄詢問。
#[test]
fn git_cd_to_current_directory_is_read_only() {
    let fx = Fx::new();
    fx.read_only(&["cd . && git status"]);
    let here = format!("cd {} && git status", fx.at("home/work").display());
    fx.read_only(&[here.as_str()]);
    fx.asks(&["cd sub && git status"]);
}

#[test]
fn git_non_content_subcommands_are_read_only() {
    Fx::new().read_only(&[
        "git rev-parse --show-toplevel",
        "git rev-parse --abbrev-ref HEAD",
        "git rev-parse --verify HEAD~1",
        "git rev-parse --format=%H HEAD",
        "git rev-list --count HEAD",
        "git rev-list --max-count=3 HEAD",
        "git merge-base main HEAD",
        "git describe --tags --always",
        "git for-each-ref --format='%(refname)'",
        "git ls-files",
        "git ls-files -o --exclude-standard",
        "git ls-files -- a.txt",
        "git shortlog -sn",
        "git shortlog -s --since=1.week",
        "git branch",
        "git branch -a",
        "git branch -vv",
        "git branch --show-current",
        "git branch --list 'f*'",
        "git tag",
        "git tag -l 'v*'",
        "git remote",
        "git remote -v",
        "git worktree list",
        "git worktree list --porcelain",
        "git reflog",
        "git reflog show",
        "git stash list",
        "git config --get user.name",
    ]);
}

#[test]
fn git_non_content_subcommands_with_other_forms_ask() {
    Fx::new().asks(&[
        "git branch new",
        "git branch -d x",
        "git branch --list",
        "git tag v1",
        "git tag -d v1",
        "git remote add x y",
        "git remote show origin",
        "git remote -v x",
        "git worktree add x",
        "git worktree remove x",
        "git reflog expire",
        "git reflog show --oneline",
        "git stash",
        "git stash pop",
        "git stash show",
        "git config user.name",
        "git config --get",
        "git config --get a b",
        "git config --get *",
        "git rev-parse --output=z",
        "git rev-list --max-count 3 HEAD",
        "git shortlog --output=z",
        "git shortlog --since 1.week",
        "git ls-files --foo",
        "git describe --output=z",
        "git for-each-ref refs/heads/*",
        "git ls-files ../o.txt",
    ]);
}

/// `%(raw)`、`%(*raw)` 會印出物件內容（步驟 3 完成前詢問）。
#[test]
fn git_for_each_ref_raw_asks() {
    Fx::new().asks(&["git for-each-ref --format='%(raw)'", "git for-each-ref --format='%(*raw)'", "git for-each-ref --format=%(raw)"]);
}
