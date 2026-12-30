//! 指示檔的 `@路徑` 匯入（REQ-312）。
//!
//! 上層檔案的原文不變；每個被匯入的檔案另成一個區塊，緊接在上層檔案之後。
//! 專案層與 local 層只載入專案內的檔案，其他位置要列在 `trustedExternalRules`。
//! 不確定是不是匯入的情況（檔案不存在、目錄、不支援的類型）只寫 debug log，因為 `@名稱` 也可能是提及某人。

use super::{render_layer, ClaudeMdInjection, LoadedFile};
use oh_my_moda_config::path_rules::normalize::absolute;
use oh_my_moda_config::path_rules::{self, AccessKind, FileAccess, Roots};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::trusted_rules::{self, TrustedRules};
use std::collections::HashSet;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

mod syntax;

/// 最多幾層：指示檔直接匯入的是第一層。
const MAX_DEPTH: usize = 4;
/// 單一檔案的上限（位元組）。
const MAX_BYTES: u64 = 4 << 20;
/// 內容即使是文字也不載入的類型（Claude Code 2.1.357 實測）。
const SKIPPED_TYPES: [&str; 5] = ["png", "pdf", "svg", "docx", "ipynb"];

/// 上層指示檔的類別與範圍，匯入的檔案沿用。
pub(super) struct Scope<'a> {
    /// `user`、`project`、`local` 或 `add-dir`。
    pub class: &'a str,
    /// 不需核准的範圍（已解析符號連結）；`None` 為不限。
    pub root: Option<&'a Path>,
}

/// 不載入的原因。
enum Skip {
    /// 可能不是匯入，或依設定不載入：只寫 debug log。
    Quiet(String),
    /// 使用者預期會載入：stderr 警告一行。
    Warn(String),
}

fn quiet<T>(reason: impl Into<String>) -> Result<T, Skip> {
    Err(Skip::Quiet(reason.into()))
}

fn warn<T>(reason: impl Into<String>) -> Result<T, Skip> {
    Err(Skip::Warn(reason.into()))
}

/// 一次載入共用的狀態；重複的判斷跨所有指示檔。
pub(super) struct Importer<'a> {
    settings: &'a Settings,
    cwd: &'a Path,
    home: &'a Path,
    roots: Roots,
    trusted: Option<TrustedRules>,
    /// 已載入的指示檔與匯入檔（解析符號連結後）。
    layers: HashSet<PathBuf>,
    imported: HashSet<PathBuf>,
}

impl<'a> Importer<'a> {
    pub fn new(settings: &'a Settings, cwd: &'a Path, home: &'a Path) -> Self {
        let roots = Roots::current(cwd, Some(home));
        Self { settings, cwd, home, roots, trusted: None, layers: HashSet::new(), imported: HashSet::new() }
    }

    /// 這個指示檔已經由較前面的檔案匯入。
    pub fn already_imported(&self, layer: &Path) -> bool {
        layer.canonicalize().is_ok_and(|real| self.imported.contains(&real))
    }

    /// `real`（解析符號連結後）已載入，不論是指示檔、規則檔或匯入的檔案。
    pub fn already_loaded(&self, real: &Path) -> bool {
        self.layers.contains(real) || self.imported.contains(real)
    }

    pub fn mark_loaded(&mut self, real: &Path) {
        self.layers.insert(real.to_path_buf());
    }

    /// 從目前的狀態另外展開；結果不影響 `self` 的重複判斷。
    pub fn separate(&self) -> Self {
        let (layers, imported) = (self.layers.clone(), self.imported.clone());
        Self { settings: self.settings, cwd: self.cwd, home: self.home, roots: self.roots.clone(), trusted: None, layers, imported }
    }

    /// 展開一個剛載入的指示檔。
    pub fn expand_layer(&mut self, path: &Path, content: &str, scope: &Scope, out: &mut ClaudeMdInjection, blocks: &mut Vec<String>) {
        self.layers.extend(path.canonicalize());
        self.expand(path, content, scope, 1, out, blocks);
    }

    fn expand(&mut self, from: &Path, content: &str, scope: &Scope, depth: usize, out: &mut ClaudeMdInjection, blocks: &mut Vec<String>) {
        let Some(dir) = from.parent().filter(|_| depth <= MAX_DEPTH) else { return };
        for written in syntax::find(content) {
            let path = absolute(&written, dir, Some(self.home));
            match self.load(&path, scope) {
                Ok(body) => {
                    let tag = format!("{} import", scope.class);
                    blocks.push(render_layer(&tag, &path, &body));
                    out.files.push(LoadedFile::new(&tag, &path, &body));
                    self.expand(&path, &body, scope, depth + 1, out, blocks);
                }
                Err(Skip::Quiet(reason)) => {
                    oh_my_moda_config::debug::log("imports", one_line(&format!("skipped {}: {reason}", path.display())));
                }
                Err(Skip::Warn(reason)) => {
                    let line = format!("ommd: warning: {} imported by {} was not loaded: {reason}", path.display(), from.display());
                    out.warnings.push(one_line(&line));
                }
            }
        }
    }

    fn load(&mut self, path: &Path, scope: &Scope) -> Result<String, Skip> {
        // 先看寫法：連網路路徑是否存在都不查。
        if trusted_rules::is_network(path) {
            return warn("network paths are never loaded");
        }
        let real = path.canonicalize().or_else(unreadable)?;
        if self.already_loaded(&real) {
            return quiet("already loaded");
        }
        if self.denied(path) || self.denied(&real) {
            return quiet("denied by permission rules");
        }
        // 先看種類再開檔：FIFO 開啟後會卡住。
        if !std::fs::metadata(&real).or_else(unreadable)?.is_file() {
            return quiet("not a regular file");
        }
        let kind = real.extension().and_then(|ext| ext.to_str()).unwrap_or_default().to_ascii_lowercase();
        if SKIPPED_TYPES.contains(&kind.as_str()) {
            return quiet("unsupported file type");
        }
        if trusted_rules::is_network(&real) {
            return warn("network paths are never loaded");
        }
        if scope.root.is_some_and(|root| !real.starts_with(root)) && !self.trusted(&real) {
            return warn(format!("it is outside the project; to allow it, add {} to {} in your user settings", real.display(), trusted_rules::KEY));
        }
        let text = read(&real)?;
        self.imported.insert(real);
        let markdown = matches!(kind.as_str(), "md" | "markdown");
        Ok(if markdown { without_frontmatter(&text).to_string() } else { text })
    }

    fn trusted(&mut self, real: &Path) -> bool {
        self.trusted.get_or_insert_with(trusted_rules::load).allows(real)
    }

    /// `Read` 的 deny 規則。舊規則比對文字，所以絕對路徑與相對於目前目錄的寫法都要判斷。
    /// 權限設定損毀時無法得知有哪些 deny，一律不載入。
    fn denied(&self, path: &Path) -> bool {
        let relative = path.strip_prefix(self.cwd).ok();
        self.settings.permissions_fail_closed
            || std::iter::once(path).chain(relative).map(Path::to_string_lossy).any(|raw| {
                let access = FileAccess { kind: AccessKind::Read, raw: &raw, path };
                let decision = path_rules::evaluate(&self.settings.permissions, "Read", &access, &self.roots);
                matches!(decision, RuleDecision::Deny(_))
            })
    }
}

/// 不存在或不可能是檔名時不警告。
fn unreadable<T>(error: std::io::Error) -> Result<T, Skip> {
    let missing = matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
    if missing || error.raw_os_error() == Some(libc::ENAMETOOLONG) {
        return quiet("no such file");
    }
    warn(error.to_string())
}

/// `real` 是解析後的路徑；開檔前被換成連結或 FIFO 時不跟隨，也不會卡住。
fn read(real: &Path) -> Result<String, Skip> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = options.open(real).or_else(unreadable)?;
    if !file.metadata().or_else(unreadable)?.is_file() {
        return quiet("not a regular file");
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).or_else(unreadable)?;
    if bytes.len() as u64 > MAX_BYTES {
        return warn(format!("it is larger than {} MiB", MAX_BYTES >> 20));
    }
    match String::from_utf8(bytes) {
        Ok(text) if !text.contains('\0') => Ok(text),
        _ => quiet("not a text file"),
    }
}

/// 移除開頭的 frontmatter；沒有結尾的 `---` 時原樣傳回。
fn without_frontmatter(text: &str) -> &str {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next().filter(|line| line.trim_end() == "---") else { return text };
    let mut end = first.len();
    for line in lines {
        end += line.len();
        if line.trim_end() == "---" {
            return &text[end..];
        }
    }
    text
}

/// 路徑來自檔案內容，控制字元不得送到終端機。
fn one_line(text: &str) -> String {
    text.replace(char::is_control, "?")
}

#[cfg(all(test, unix))]
mod tests;
