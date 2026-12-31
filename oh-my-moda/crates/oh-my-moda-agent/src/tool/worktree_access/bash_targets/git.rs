//! git 指向的庫追蹤（REQ-189 FR-189-25，D-275）。
//!
//! `GitEnv` 記錄當前 shell 的 git 環境：執行目錄（`cd`/`env -C`/`sudo -D` 後）、
//! 已 export 的 `GIT_DIR` / `GIT_WORK_TREE`、以及固定值變數（`D=值`）。命令是
//! `git` 時，由 `git_targets` 產生 `git: true` 的庫目標，讓進入的會話連主
//! 工作樹都拒絕。
//!
//! `bash -c '…'` 與命令替換內（`depth > 0`）不產生 git 目標（FR-189-25 明列不擋）。

use std::collections::BTreeMap;
use std::env;

use super::{Cwd, Target, Word};

/// git 環境狀態。
#[derive(Debug, Clone, Default)]
pub(super) struct GitEnv {
    /// 目前的 git 執行目錄。`Some("")`＝原目錄（未切換）；`None`＝無法確定。
    pub(super) dir: Option<String>,
    /// 已 export 的 `GIT_DIR` / `GIT_WORK_TREE` 值（固定文字，不含變數名）。
    pub(super) exported: Option<String>,
    /// 已知固定值的變數（`D=值` 等整段只有指定、沒有命令時記入）。
    pub(super) vars: BTreeMap<String, String>,
}

impl GitEnv {
    /// `cd D` / `pushd D` / `env -C D` / `sudo -D D` 更新執行目錄。
    /// 絕對路徑取代；相對路徑接在後面（允許 `..`）；無參數／`-`／含未知變數 → `None`。
    pub(super) fn chdir(&mut self, base: &Cwd, dir: Option<&Word>) {
        let text = match dir {
            Some(d) if !d.dynamic => d.text.trim_end_matches('/'),
            _ => { self.dir = None; return; }
        };
        if text.is_empty() || text == "-" {
            self.dir = None; return;
        }
        if let Some(rest) = text.strip_prefix('~') {
            match env::var("HOME") {
                Ok(home) if !home.is_empty() && (rest.is_empty() || rest.starts_with('/')) => {
                    self.dir = Some(format!("{home}{rest}"));
                }
                _ => self.dir = None,
            }
            return;
        }
        let base_str = match base {
            Cwd::Original => "",
            Cwd::Static(s) => s.as_str(),
            Cwd::Changed(_) => { self.dir = None; return; }
        };
        self.dir = Some(if text.starts_with('/') {
            text.to_string()
        } else if base_str.is_empty() {
            text.to_string()
        } else {
            format!("{base_str}/{text}")
        });
    }

    /// `export GIT_DIR=` / `export GIT_WORK_TREE=` 記錄持續值。
    pub(super) fn set_exported(&mut self, value: String) {
        self.exported = Some(value);
    }

    /// 記錄固定值變數（`D=值`）。值含 `$`、`{`、`}`、反引號、萬用字元時不記入（無法確定）。
    pub(super) fn set_var(&mut self, name: &str, value: &str) {
        if value.is_empty()
            || value.contains('$')
            || value.contains('{')
            || value.contains('}')
            || value.contains('`')
            || value.contains('*')
            || value.contains('?')
            || value.contains('[')
        {
            self.vars.remove(name);
            return;
        }
        self.vars.insert(name.to_string(), value.to_string());
    }

    /// 變數被 `read`/`for`/`unset`/`D+=` 改動時移除。
    pub(super) fn remove_var(&mut self, name: &str) {
        self.vars.remove(name);
    }

    /// 展開 `$D` / `${D}` / `$HOME` / `${HOME}`；固定值變數優先，其次 `$HOME`。
    /// 展開後仍含 `$`、反引號、萬用字元 → 無法確定，回傳 `None`。
    fn expand(&self, text: &str) -> Option<String> {
        let rest = text.strip_prefix('$').or(text.strip_prefix("${")).unwrap_or(text);
        let (name, after_brace) = if let Some(rest) = text.strip_prefix("${") {
            let name = rest.split_once('}').map(|(n, _)| n).unwrap_or(rest);
            (name, rest.split_once('}').map(|(_, a)| a).unwrap_or(""))
        } else if let Some(rest) = text.strip_prefix('$') {
            // 變數名：英數字與底線
            let len = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').count();
            let name = &rest[..len];
            (name, &rest[len..])
        } else {
            (text, "")
        };
        let value = if name == "HOME" {
            env::var("HOME").ok().filter(|h| !h.is_empty())
        } else {
            self.vars.get(name).cloned()
        };
        let Some(value) = value else { return None; };
        let expanded = format!("{value}{after_brace}");
        if expanded.contains('$') || expanded.contains('`') || expanded.contains('*')
            || expanded.contains('?') || expanded.contains('[')
        {
            return None;
        }
        Some(expanded)
    }
}

/// 命令是 `git` 時產生 `git: true` 的庫目標（FR-189-25）。
///
/// `depth > 0`（`bash -c`／命令替換內）不產生 git 目標。
/// 下一個參數若為固定值則回傳其文字；動態時嘗試以 git_env 展開；失敗回傳 None。
fn next_arg(args: &[Word], i: usize, git_env: &GitEnv) -> Option<String> {
    args.get(i + 1).and_then(|v| {
        if v.dynamic {
            git_env.expand(&v.text)
        } else {
            Some(v.text.clone())
        }
    })
}

pub(super) fn git_targets(
    name: &str,
    args: &[Word],
    env_assignments: &[Word],
    cwd: &Cwd,
    git_env: &GitEnv,
    depth: usize,
    out: &mut Vec<Target>,
) {
    if name != "git" || depth > 0 {
        return;
    }
    // 子命令之前的 -C：依序套用，有效目錄＝最後一個 -C 的值。
    let mut eff_dir = git_env.dir.clone();
    let mut i = 0;
    while i < args.len() {
        let w = &args[i];
        if w.dynamic { break; }
        let t = w.text.as_str();
        if t == "--" { i += 1; break; }
        if t.starts_with('-') && t.len() > 1 {
            if let Some(rest) = t.strip_prefix("--git-dir=") {
                push_resolved(out, eff_dir.as_deref(), rest, git_env, true);
            } else if t == "--git-dir" {
                if let Some(v) = next_arg(args, i, git_env) {
                    push_resolved(out, eff_dir.as_deref(), &v, git_env, true);
                    i += 1;
                }
            } else if let Some(rest) = t.strip_prefix("--work-tree=") {
                push_resolved(out, eff_dir.as_deref(), rest, git_env, true);
            } else if t == "--work-tree" {
                if let Some(v) = next_arg(args, i, git_env) {
                    push_resolved(out, eff_dir.as_deref(), &v, git_env, true);
                    i += 1;
                }
            } else if t == "-C" {
                if let Some(dir) = next_arg(args, i, git_env) {
                    eff_dir = Some(chdir_path(eff_dir.as_deref(), &dir, git_env));
                } else {
                    eff_dir = None;
                }
                i += 1;
            } else if let Some(rest) = t.strip_prefix("-C") {
                if !rest.is_empty() {
                    eff_dir = Some(chdir_path(eff_dir.as_deref(), rest, git_env));
                }
            }
            i += 1;
        } else {
            break; // 子命令開始
        }
    }
    // 命令前 GIT_DIR= / GIT_WORK_TREE=
    for w in env_assignments {
        if !w.dynamic {
            if let Some((name, value)) = w.text.split_once('=') {
                if matches!(name, "GIT_DIR" | "GIT_WORK_TREE") {
                    push_resolved(out, eff_dir.as_deref(), value, git_env, true);
                }
            }
        }
    }
    // 已 export 的值（命令列選項與命令前指定優先於 export）
    let has_git_dir_opt = args.iter().any(|w| !w.dynamic && (w.text == "--git-dir"
        || w.text.starts_with("--git-dir=")
        || w.text == "--work-tree"
        || w.text.starts_with("--work-tree=")));
    let has_env_var = env_assignments.iter().any(|w| !w.dynamic && w.text.split_once('=')
        .is_some_and(|(n, _)| matches!(n, "GIT_DIR" | "GIT_WORK_TREE")));
    if !has_git_dir_opt && !has_env_var {
        if let Some(v) = &git_env.exported {
            push_resolved(out, eff_dir.as_deref(), v, git_env, true);
        }
    }
    // 有效目錄與原目錄不同才產生目標（cd <主> && git status → <主>；自身 worktree 不產生）
    if let Some(dir) = &eff_dir {
        if !dir.is_empty() && !is_original_dir(cwd, dir) {
            out.push(Target::Path { path: dir.clone(), git: true });
        }
    }
}

/// 以 `base` 為基準解析 `rel`（相對路徑接在後方，`~` 展開為 $HOME、變數展開）。
fn push_resolved(
    out: &mut Vec<Target>,
    base: Option<&str>,
    rel: &str,
    git_env: &GitEnv,
    git: bool,
) {
    let rel = rel.trim_end_matches('/');
    if rel.is_empty() { return; }
    let resolved = if rel.starts_with('/') {
        rel.to_string()
    } else if let Some(rest) = rel.strip_prefix('~') {
        match env::var("HOME") {
            Ok(home) if !home.is_empty() && (rest.is_empty() || rest.starts_with('/')) => {
                format!("{home}{rest}")
            }
            _ => return,
        }
    } else if rel.starts_with('$') || rel.starts_with("${") {
        match git_env.expand(rel) {
            Some(v) => v,
            None => return,
        }
    } else {
        let base = base.unwrap_or("");
        if base.is_empty() { rel.to_string() } else { format!("{base}/{rel}") }
    };
    out.push(Target::Path { path: resolved, git });
}

/// `cd D` 等更新執行目錄（與 GitEnv::chdir 同邏輯，此處用於 -C 串接）。
fn chdir_path(base: Option<&str>, rel: &str, git_env: &GitEnv) -> String {
    if rel.starts_with('/') { return rel.to_string(); }
    if rel.starts_with('$') || rel.starts_with("${") {
        return git_env.expand(rel).unwrap_or_else(|| rel.to_string());
    }
    if let Some(rest) = rel.strip_prefix('~') {
        return match env::var("HOME") {
            Ok(home) if !home.is_empty() && (rest.is_empty() || rest.starts_with('/')) => {
                format!("{home}{rest}")
            }
            _ => rel.to_string(),
        };
    }
    let base = base.unwrap_or("");
    if base.is_empty() { return rel.to_string(); }
    format!("{base}/{rel}")
}

/// `$HOME` / `${HOME}` 展開為 `$HOME` 路徑；HOME 未設定或無法確定時回傳 `Dynamic`（fail-closed，FR-189-24）。
pub(super) fn home_target(w: &Word, rest: &str) -> Option<Target> {
    match env::var("HOME") {
        Ok(home) if !home.is_empty() => {
            let path = if rest.is_empty() {
                home
            } else if rest.starts_with('/') {
                format!("{home}{rest}")
            } else {
                return Some(Target::Dynamic(w.text.clone()));
            };
            Some(Target::Path { path, git: false })
        }
        _ => Some(Target::Dynamic(w.text.clone())),
    }
}

/// `dir` 是否等於原目錄（未切換時的 cwd）。`dir == ""` 視為原目錄。
fn is_original_dir(cwd: &Cwd, dir: &str) -> bool {
    dir.is_empty() && matches!(cwd, Cwd::Original)
}
