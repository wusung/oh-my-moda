//! 外掛目錄結構（D-131，對齊 Claude Code plugins-reference）：找出外掛根目錄下的技能目錄。
//!
//! 判斷順序：
//! 1. `skills/<名>/SKILL.md`，加上 manifest `skills` 所列目錄（`"."` 為外掛根目錄）；
//! 2. 沒有 `skills/` 也沒有 `skills` 鍵：根目錄的 `SKILL.md`（單一技能）；
//! 3. 都沒有：`<根>/<名>/SKILL.md`（ommd 既有結構，Claude Code 沒有）。
//!
//! 不合法的路徑記在 [`SkillDirs::problems`]：安裝與驗證視為失敗，載入會話時略過。

use super::SKILL_MD;
use serde_json::Value;
use std::path::{Component, Path, PathBuf};

const SKILLS_DIR: &str = "skills";

/// 掃描結果；`dirs` 順序固定（預設目錄、manifest 所列順序，各目錄內依名稱）且不重複。
#[derive(Default)]
pub(super) struct SkillDirs {
    pub dirs: Vec<PathBuf>,
    pub problems: Vec<String>,
}

/// 可解析的 manifest 檔名，依優先順序。
pub(super) const MANIFEST_FILES: [&str; 2] = [".claude-plugin/plugin.json", "plugin.json"];

/// 可解析的 manifest，依優先順序。
pub(super) fn manifests(root: &Path) -> impl Iterator<Item = Value> + '_ {
    MANIFEST_FILES
        .iter()
        .filter_map(|file| serde_json::from_str(&std::fs::read_to_string(root.join(file)).ok()?).ok())
}

/// 外掛（目錄或 .zip）的 manifest `version`；沒有、不是字串或讀不到外掛時回 `None`。
pub fn version(path: &Path) -> Option<String> {
    let (root, _tempdir) = super::resolve_root(path).ok()?;
    manifests(&root).find_map(|m| m.get("version").cloned())?.as_str().map(str::to_string)
}

/// 找不到任何技能的錯誤。
pub(super) fn not_found(path: &Path) -> anyhow::Error {
    anyhow::anyhow!(
        "no plugins found under {} (expected skills/<name>/SKILL.md, a \"skills\" path in .claude-plugin/plugin.json, \
         SKILL.md in the root, or <name>/SKILL.md)",
        path.display()
    )
}

/// 找出 `root` 下的技能目錄。
pub(super) fn scan(root: &Path) -> anyhow::Result<SkillDirs> {
    let declared = manifests(root).find_map(|m| m.get("skills").cloned());
    let default = root.join(SKILLS_DIR);
    let has_default = default.is_dir() || default.is_symlink();
    if !has_default && declared.is_none() {
        let dirs = if has_skill(root) { vec![root.to_path_buf()] } else { children(root, false)? };
        return Ok(SkillDirs { dirs, problems: Vec::new() });
    }
    let canonical = root
        .canonicalize()
        .map_err(|e| anyhow::anyhow!("cannot resolve plugin directory {}: {e}", root.display()))?;
    let mut scan = Scan { root: canonical, seen: Vec::new(), out: SkillDirs::default() };
    if has_default {
        scan.default_dir()?;
    }
    if let Some(value) = declared {
        scan.declared(&value)?;
    }
    Ok(scan.out)
}

struct Scan {
    /// 已解析符號連結的外掛根目錄。
    root: PathBuf,
    /// 已加入的技能目錄（解析後）。
    seen: Vec<PathBuf>,
    out: SkillDirs,
}

impl Scan {
    fn default_dir(&mut self) -> anyhow::Result<()> {
        let Some(dir) = self.resolve(SKILLS_DIR) else { return Ok(()) };
        let found = children(&dir, true)?;
        // `skills/SKILL.md` 是 ommd 既有結構中名為 skills 的技能，只在沒有標準技能時採用。
        if found.is_empty() && has_skill(&dir) {
            self.add(dir);
        }
        found.into_iter().for_each(|d| self.add(d));
        Ok(())
    }

    fn declared(&mut self, value: &Value) -> anyhow::Result<()> {
        let entries = match value {
            Value::Array(entries) => entries.as_slice(),
            single => std::slice::from_ref(single),
        };
        for entry in entries {
            let Some(path) = entry.as_str() else {
                self.problem(format!("skills must be a string or an array of strings: {entry}"));
                continue;
            };
            let Some(dir) = self.resolve_declared(path) else { continue };
            // 目錄本身含 SKILL.md 時就是一個技能，不再往下找。
            if has_skill(&dir) {
                self.add(dir);
            } else {
                children(&dir, true)?.into_iter().for_each(|d| self.add(d));
            }
        }
        Ok(())
    }

    fn resolve_declared(&mut self, path: &str) -> Option<PathBuf> {
        let relative = Path::new(path);
        if relative.is_absolute() || relative.components().any(|c| c == Component::ParentDir) {
            self.escapes(path);
            return None;
        }
        if path != "." && !path.starts_with("./") {
            self.problem(format!("skills path must start with \"./\": {path}"));
            return None;
        }
        self.resolve(path)
    }

    /// 解析外掛內的相對路徑；不存在、不是目錄或離開外掛時記錄問題。
    fn resolve(&mut self, path: &str) -> Option<PathBuf> {
        let Ok(dir) = self.root.join(path).canonicalize() else {
            self.problem(format!("skills path not found: {path}"));
            return None;
        };
        if !dir.starts_with(&self.root) {
            self.escapes(path);
            return None;
        }
        if !dir.is_dir() {
            self.problem(format!("skills path is not a directory: {path}"));
            return None;
        }
        Some(dir)
    }

    /// 加入技能目錄；目錄或其 `SKILL.md` 經符號連結離開外掛時不加入。
    fn add(&mut self, dir: PathBuf) {
        let inside = |p: &Path| p.canonicalize().ok().filter(|p| p.starts_with(&self.root));
        match (inside(&dir), inside(&dir.join(SKILL_MD))) {
            (Some(real), Some(_)) => {
                if !self.seen.contains(&real) {
                    self.seen.push(real);
                    self.out.dirs.push(dir);
                }
            }
            _ => {
                let shown = dir.strip_prefix(&self.root).unwrap_or(&dir).display().to_string();
                self.escapes(&shown);
            }
        }
    }

    fn escapes(&mut self, path: &str) {
        self.problem(format!("skills path escapes plugin directory: {path}"));
    }

    /// 同一問題（例：同一目錄被列兩次）只記一次。
    fn problem(&mut self, problem: String) {
        if !self.out.problems.contains(&problem) {
            self.out.problems.push(problem);
        }
    }
}

fn has_skill(dir: &Path) -> bool {
    dir.join(SKILL_MD).is_file()
}

/// `base` 下含 `SKILL.md` 的子目錄，依名稱排序；`follow` 為 false 時不含符號連結。
fn children(base: &Path, follow: bool) -> anyhow::Result<Vec<PathBuf>> {
    let read = |e: std::io::Error| anyhow::anyhow!("cannot read plugin directory {}: {e}", base.display());
    let mut dirs = Vec::new();
    for entry in std::fs::read_dir(base).map_err(read)? {
        let path = entry.map_err(read)?.path();
        if has_skill(&path) && (follow || !path.is_symlink()) {
            dirs.push(path);
        }
    }
    dirs.sort();
    Ok(dirs)
}
