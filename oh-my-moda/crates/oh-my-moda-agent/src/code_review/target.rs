//! `/code-review` target 解析與 diff 取得（REQ-276 FR-276-03／04、NFR-276-01／02）。
//!
//! - 無 target 與路徑：`/code-review` 比到工作樹（含未提交的已追蹤改動，[`collect_for_review`]）；
//!   ultrareview 只看已提交變更（[`collect`]）。
//! - PR／MR（`123`、`#123`、URL）：`gh pr diff`／`glab mr diff`；失敗即停止，不改審當前分支。
//! - git 範圍（`a...b`／`a..b`），可加 `plus uncommitted changes`。
//! - 分支名：該分支相對預設分支的已提交變更（只讀 git 物件，不 checkout）。

use super::git::ReviewEnv;

const PLUS_UNCOMMITTED: &str = "plus uncommitted changes";

/// 程式碼託管平台。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Host {
    GitHub,
    GitLab,
}

/// PR／MR 參照；`id` 為使用者給的編號（去掉 `#`）或 URL。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrRef {
    pub host: Host,
    pub id: String,
}

/// 解析後的 target。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    DefaultBranch,
    Pr(PrRef),
    Branch(String),
    /// `range` 為空字串時表示「預設分支...HEAD」。
    Range { range: String, uncommitted: bool },
    Path(String),
}

/// 審查輸入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewDiff {
    /// 範圍說明（顯示在輸出標頭）。
    pub description: String,
    pub diff: String,
    /// target 本身是 PR／MR 時填入（`--comment` 直接用）。
    pub pr: Option<PrRef>,
    /// 路徑 target：findings 只保留此路徑內者。
    pub path_filter: Option<String>,
}

/// target 錯誤；都會停止審查。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetError {
    PrRead(String),
    MergeBase(String),
    NotFound(String),
    Git(String),
}

impl std::fmt::Display for TargetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TargetError::PrRead(m) | TargetError::MergeBase(m) | TargetError::NotFound(m) => f.write_str(m),
            TargetError::Git(m) => write!(f, "git error: {m}"),
        }
    }
}

impl std::error::Error for TargetError {}

/// 依 `origin` remote URL 判斷平台（含 `gitlab` 即 GitLab）。
pub fn remote_host(env: &ReviewEnv) -> Host {
    match env.git(&["remote", "get-url", "origin"]) {
        Ok(url) if url.to_ascii_lowercase().contains("gitlab") => Host::GitLab,
        _ => Host::GitHub,
    }
}

fn url_host(url: &str) -> Option<Host> {
    let lower = url.to_ascii_lowercase();
    if lower.contains("/-/merge_requests/") || lower.contains("gitlab") {
        Some(Host::GitLab)
    } else if lower.contains("/pull/") {
        Some(Host::GitHub)
    } else {
        None
    }
}

/// target 原文 → [`Target`]。
pub fn classify(env: &ReviewEnv, raw: Option<&str>) -> Result<Target, TargetError> {
    let raw = raw.map(str::trim).unwrap_or("");
    if raw.is_empty() {
        return Ok(Target::DefaultBranch);
    }
    let lower = raw.to_ascii_lowercase();
    if let Some(rest) = lower.strip_suffix(PLUS_UNCOMMITTED) {
        let range = raw[..rest.len()].trim().to_string();
        return Ok(Target::Range { range, uncommitted: true });
    }
    let number = raw.strip_prefix('#').unwrap_or(raw);
    if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) {
        return Ok(Target::Pr(PrRef { host: remote_host(env), id: number.to_string() }));
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return match url_host(raw) {
            Some(host) => Ok(Target::Pr(PrRef { host, id: raw.to_string() })),
            None => Err(TargetError::NotFound(format!("not a pull request / merge request URL: {raw}"))),
        };
    }
    if raw.contains("..") {
        return Ok(Target::Range { range: raw.to_string(), uncommitted: false });
    }
    if env.repo.join(raw).exists() {
        return Ok(Target::Path(raw.trim_end_matches('/').to_string()));
    }
    if env.rev_exists(raw) {
        return Ok(Target::Branch(raw.to_string()));
    }
    Err(TargetError::NotFound(format!(
        "target not found: `{raw}` (expected a PR/MR number or URL, a branch, a git range, or a path)"
    )))
}

/// 預設分支的比較基準（優先 `origin/HEAD` 所指，其次 origin/main、origin/master、main、master）。
pub fn default_base(env: &ReviewEnv) -> Result<String, TargetError> {
    if let Ok(r) = env.git(&["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"]) {
        let r = r.trim().trim_start_matches("refs/remotes/").to_string();
        if !r.is_empty() && env.rev_exists(&r) {
            return Ok(r);
        }
    }
    for cand in ["origin/main", "origin/master", "main", "master"] {
        if env.rev_exists(cand) {
            return Ok(cand.to_string());
        }
    }
    Err(TargetError::NotFound(
        "cannot determine the default branch (no origin/HEAD, main or master); pass an explicit range such as `<base>...HEAD`".into(),
    ))
}

/// merge-base；無法解析時說明 shallow clone 的處理（NFR-276-01）。
pub fn merge_base(env: &ReviewEnv, a: &str, b: &str) -> Result<String, TargetError> {
    match env.git(&["merge-base", a, b]) {
        Ok(s) if !s.trim().is_empty() => Ok(s.trim().to_string()),
        _ => {
            let shallow = env
                .git(&["rev-parse", "--is-shallow-repository"])
                .map(|s| s.trim() == "true")
                .unwrap_or(false);
            let hint = if shallow { " (this is a shallow clone)" } else { "" };
            Err(TargetError::MergeBase(format!(
                "cannot resolve the merge-base of `{a}` and `{b}`{hint}; run `git fetch --unshallow` or pass an explicit base range such as `{a}...{b}`"
            )))
        }
    }
}

fn git_diff(env: &ReviewEnv, args: &[&str]) -> Result<String, TargetError> {
    let mut full = vec!["diff", "--no-color", "--no-ext-diff", "--no-textconv", "--src-prefix=a/", "--dst-prefix=b/"];
    full.extend_from_slice(args);
    env.git(&full).map_err(TargetError::Git)
}

/// 未追蹤檔案的 diff（`plus uncommitted changes`）。
fn untracked_diff(env: &ReviewEnv) -> Result<String, TargetError> {
    let list = env.git(&["ls-files", "--others", "--exclude-standard", "-z"]).map_err(TargetError::Git)?;
    let mut out = String::new();
    for file in list.split('\0').filter(|f| !f.is_empty()) {
        let r = env.run("git", &["diff", "--no-color", "--no-ext-diff", "--no-textconv", "--no-index", "--", "/dev/null", file]).map_err(TargetError::Git)?;
        out.push_str(&r.stdout);
    }
    Ok(out)
}

pub(super) fn read_pr(env: &ReviewEnv, pr: &PrRef) -> Result<String, TargetError> {
    let (program, args) = match pr.host {
        Host::GitHub => ("gh", ["pr", "diff", pr.id.as_str()]),
        Host::GitLab => ("glab", ["mr", "diff", pr.id.as_str()]),
    };
    let shown = format!("{program} {}", args.join(" "));
    let stop = "review stopped; the checked-out branch was not reviewed";
    let out = env
        .run(program, &args)
        .map_err(|e| TargetError::PrRead(format!("cannot read {}: `{shown}` failed ({e}); {stop}", pr.id)))?;
    if !out.ok {
        let code = out.code.map(|c| c.to_string()).unwrap_or_else(|| "signal".into());
        return Err(TargetError::PrRead(format!(
            "cannot read {}: `{shown}` exited {code}: {}; {stop}",
            pr.id, out.stderr
        )));
    }
    Ok(out.stdout)
}

fn range_with_uncommitted(env: &ReviewEnv, range: &str) -> Result<(String, String), TargetError> {
    let range = if range.is_empty() { format!("{}...HEAD", default_base(env)?) } else { range.to_string() };
    let (left, right, symmetric) = match range.split_once("...") {
        Some((l, r)) => (l.to_string(), r.to_string(), true),
        None => match range.split_once("..") {
            Some((l, r)) => (l.to_string(), r.to_string(), false),
            None => (range.clone(), "HEAD".to_string(), true),
        },
    };
    if !(right.is_empty() || right == "HEAD") {
        return Err(TargetError::NotFound(format!(
            "`plus uncommitted changes` needs a range ending at HEAD, got `{range}`"
        )));
    }
    let point = if symmetric { merge_base(env, &left, "HEAD")? } else { left };
    let mut diff = git_diff(env, &[&point])?;
    diff.push_str(&untracked_diff(env)?);
    Ok((format!("{range} plus uncommitted changes"), diff))
}

/// `/code-review` 的審查範圍：無 target 與路徑 target 用 `git diff <merge-base>`（比到工作樹），
/// 其他同 [`collect`]。受限的 repo 由 `repo_git` 拒絕，錯誤往上傳，不退回只審已提交。
pub fn collect_for_review(env: &ReviewEnv, target: &Target) -> Result<ReviewDiff, TargetError> {
    let path = match target {
        Target::DefaultBranch => None,
        Target::Path(p) => Some(p.clone()),
        _ => return collect(env, target),
    };
    let base = default_base(env)?;
    let mb = merge_base(env, &base, "HEAD")?;
    let mut args = vec![mb.as_str()];
    if let Some(p) = &path {
        args.extend(["--", p]);
    }
    let diff = git_diff(env, &args)?;
    let mut description = format!("HEAD vs {base} (changes since {}, including uncommitted)", &mb[..mb.len().min(12)]);
    if let Some(p) = &path {
        description = format!("{p} in {description}");
    }
    Ok(ReviewDiff { description, diff, pr: None, path_filter: path })
}

/// 依 target 取得 diff。
pub fn collect(env: &ReviewEnv, target: &Target) -> Result<ReviewDiff, TargetError> {
    let mut out = ReviewDiff { description: String::new(), diff: String::new(), pr: None, path_filter: None };
    match target {
        Target::Pr(pr) => {
            out.diff = read_pr(env, pr)?;
            out.description = format!("pull request {}", pr.id);
            out.pr = Some(pr.clone());
        }
        Target::Range { range, uncommitted: true } => {
            (out.description, out.diff) = range_with_uncommitted(env, range)?;
        }
        Target::Range { range, uncommitted: false } => {
            out.diff = git_diff(env, &[range])?;
            out.description = range.clone();
        }
        Target::DefaultBranch | Target::Branch(_) | Target::Path(_) => {
            let base = default_base(env)?;
            let tip = match target {
                Target::Branch(b) => b.as_str(),
                _ => "HEAD",
            };
            let mb = merge_base(env, &base, tip)?;
            let short = &mb[..mb.len().min(12)];
            out.description = format!("{tip} vs {base} (committed changes since {short})");
            out.diff = match target {
                Target::Path(p) => {
                    out.path_filter = Some(p.clone());
                    out.description = format!("{p} in {}", out.description);
                    git_diff(env, &[&mb, "HEAD", "--", p])?
                }
                _ => git_diff(env, &[&mb, tip])?,
            };
        }
    }
    Ok(out)
}

/// 路徑 target：finding 檔案是否在該路徑內。
pub fn in_path(file: &str, path: &str) -> bool {
    let file = file.trim_start_matches("./");
    let path = path.trim_start_matches("./").trim_end_matches('/');
    path.is_empty() || path == "." || file == path || file.starts_with(&format!("{path}/"))
}
