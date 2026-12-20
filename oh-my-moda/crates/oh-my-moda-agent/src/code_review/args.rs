//! `/code-review [<level>] [<target>] [flags]` 參數解析（REQ-276 FR-276-02／07／10）。

use super::level::Level;

/// 有效旗標（FR-276-10：拼錯時列出）。
pub const VALID_FLAGS: &[&str] = &[
    "--comment",
    "--fix",
    "--include-nits",
    "--include-pre-existing",
    "--max-findings <n>|all|default",
];

/// `--max-findings` 的值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaxFindings {
    Count(usize),
    All,
    /// 回到 level 預設並清除會話沿用值。
    Default,
}

/// 解析後的參數。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReviewArgs {
    pub level: Option<Level>,
    /// `/code-review ultra`（本機多代理審查，REQ-060；見 `code_review::ultra`）。
    pub ultra: bool,
    /// target 原文（多個 token 以空白接回，支援 `origin/main...HEAD plus uncommitted changes`）。
    pub target: Option<String>,
    pub comment: bool,
    pub fix: bool,
    pub include_nits: bool,
    pub include_pre_existing: bool,
    pub max_findings: Option<MaxFindings>,
}

/// 參數錯誤。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgsError {
    UnknownFlag(String),
    MissingMaxFindings,
    BadMaxFindings(String),
}

impl std::fmt::Display for ArgsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let valid = VALID_FLAGS.join(", ");
        match self {
            ArgsError::UnknownFlag(flag) => {
                write!(f, "Unknown flag `{flag}` for /code-review. Valid flags: {valid}")
            }
            ArgsError::MissingMaxFindings => {
                write!(f, "`--max-findings` needs a value: <n>, all, or default")
            }
            ArgsError::BadMaxFindings(v) => {
                write!(f, "Invalid `--max-findings` value `{v}`: expected a positive number, all, or default")
            }
        }
    }
}

impl std::error::Error for ArgsError {}

fn parse_max(v: &str) -> Result<MaxFindings, ArgsError> {
    match v {
        "all" => Ok(MaxFindings::All),
        "default" => Ok(MaxFindings::Default),
        _ => match v.parse::<usize>() {
            Ok(n) if n > 0 => Ok(MaxFindings::Count(n)),
            _ => Err(ArgsError::BadMaxFindings(v.to_string())),
        },
    }
}

/// 解析命令名之後的 token。
pub fn parse(tokens: &[&str]) -> Result<ReviewArgs, ArgsError> {
    let mut args = ReviewArgs::default();
    let mut target: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i];
        i += 1;
        if tok.len() > 1 && tok.starts_with('-') {
            match tok {
                "--comment" => args.comment = true,
                "--fix" => args.fix = true,
                "--include-nits" => args.include_nits = true,
                "--include-pre-existing" => args.include_pre_existing = true,
                "--max-findings" => {
                    let v = tokens.get(i).ok_or(ArgsError::MissingMaxFindings)?;
                    i += 1;
                    args.max_findings = Some(parse_max(v)?);
                }
                _ => match tok.strip_prefix("--max-findings=") {
                    Some(v) => args.max_findings = Some(parse_max(v)?),
                    None => return Err(ArgsError::UnknownFlag(tok.to_string())),
                },
            }
            continue;
        }
        let leading = target.is_empty() && !args.ultra;
        if leading && args.level.is_none() {
            if let Some(level) = Level::parse(tok) {
                args.level = Some(level);
                continue;
            }
        }
        if leading && tok == "ultra" {
            args.ultra = true;
            continue;
        }
        target.push(tok);
    }
    if !target.is_empty() {
        args.target = Some(target.join(" "));
    }
    Ok(args)
}
