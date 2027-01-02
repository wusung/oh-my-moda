//! Output style loading (REQ-075 / FR-075-01..07).
//!
//! An output style is a set of instructions applied to the whole session that
//! changes Claude's role, tone, and response format without changing
//! permissions or tools.
//!
//! Built-in styles: Default (no extra instruction), Proactive, Concise,
//! Explanatory, Learning. Custom styles are loaded from `*.md` files with YAML
//! frontmatter from `~/.claude/output-styles/`,
//! `./.claude/output-styles/` (nested, nearest to cwd wins), the managed
//! policy directory, and plugin `output-styles/`.

use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// 一個已載入的輸出風格。
#[derive(Debug, Clone)]
pub struct OutputStyle {
    /// 風格名稱（frontmatter `name`，或缺失時以檔名為準）。
    pub name: String,
    /// 風格描述（frontmatter `description`，可缺）。
    pub description: Option<String>,
    /// 風格指令內容（frontmatter 之後的 Markdown）。
    pub content: String,
    /// `true` 時保留內建軟體工程指令；預設 false。
    pub keep_coding_instructions: bool,
    /// plugin 專用，強制套用。
    pub force_for_plugin: bool,
    /// 風格來源。
    pub source: OutputStyleSource,
}

/// 風格來源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputStyleSource {
    Builtin,
    User,        // ~/.claude/output-styles/
    Project,     // ./.claude/output-styles/ (nested, nearest wins)
    Managed,     // managed policy directory
    Plugin,      // plugin output-styles/
}

/// frontmatter 欄位。未知欄位靜默忽略（serde default + deny none）。
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct StyleFrontmatter {
    #[serde(rename = "name")]
    name: Option<String>,
    #[serde(rename = "description")]
    description: Option<String>,
    #[serde(rename = "keep-coding-instructions")]
    keep_coding_instructions: bool,
    #[serde(rename = "force-for-plugin")]
    force_for_plugin: bool,
}

/// 內建風格名稱。
pub const BUILTIN_STYLES: &[&str] = &["Default", "Proactive", "Concise", "Explanatory", "Learning"];

/// 預設風格名稱。
pub const DEFAULT_STYLE: &str = "Default";

/// 內建風格的指令內容。
fn builtin_content(name: &str) -> &'static str {
    match name {
        "Proactive" => "You are proactive. Take initiative and make routine decisions autonomously.\n\
Before deleting data or modifying shared or production systems, ask the user for confirmation.\n\
This does not change the permission mode.",
        "Concise" => "Be concise. Lead with the result. Skip introductions and narrative.\n\
Answer a single question in 1-3 sentences. When explicitly asked, or when the\n\
information concerns safety or errors, output fully.",
        "Explanatory" => "Be explanatory. Include an `Insight` section that explains the reasoning\n\
behind your choices.",
        "Learning" => "Be a learning-oriented assistant. Include an `Insight` section and leave\n\
`TODO(human)` markers for parts of the code the user should write.",
        _ => "",
    }
}

/// 載入的風格集合，以風格名稱為 key。
#[derive(Debug, Default, Clone)]
pub struct OutputStyleSet {
    styles: HashMap<String, OutputStyle>,
    /// 目前選中的風格名稱（來自 settings outputStyle，未設定時 None）。
    pub selected: Option<String>,
}

impl OutputStyleSet {
    /// 建立一個僅含內建風格、未選擇任何風格的集合。
    pub fn builtin_only() -> Self {
        let mut styles = HashMap::new();
        for name in BUILTIN_STYLES {
            styles.insert(
                name.to_string(),
                OutputStyle {
                    name: name.to_string(),
                    description: None,
                    content: builtin_content(name).to_string(),
                    keep_coding_instructions: false,
                    force_for_plugin: false,
                    source: OutputStyleSource::Builtin,
                },
            );
        }
        Self { styles, selected: None }
    }

    /// 回傳所有風格（依名稱排序）。
    pub fn list(&self) -> Vec<&OutputStyle> {
        let mut v: Vec<&OutputStyle> = self.styles.values().collect();
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v
    }

    /// 依名稱取得風格（不分大小寫；供 `/output-style` 指令路徑使用。
    /// 設定值比對請用 `find_exact`，AC-075-02 要求設定值大小寫敏感）。
    pub fn find(&self, name: &str) -> Option<&OutputStyle> {
        self.styles
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v)
    }

    /// 依名稱取得風格（大小寫敏感；供 settings `outputStyle` 解析使用，AC-075-02）。
    pub fn find_exact(&self, name: &str) -> Option<&OutputStyle> {
        self.styles.get(name)
    }

    /// 回傳目前選中的風格（設定值必須與已載入風格名稱大小寫完全相符；
    /// 否則退回 Default，不報錯，不中斷會話）。
    pub fn selected(&self) -> Option<&OutputStyle> {
        if let Some(name) = &self.selected {
            if let Some(style) = self.find_exact(name) {
                return Some(style);
            }
        }
        // 退回 Default（不得報錯中斷）。
        self.find_exact(DEFAULT_STYLE)
    }

    /// 加入或覆蓋一個風格。
    pub fn insert(&mut self, style: OutputStyle) {
        self.styles.insert(style.name.clone(), style);
    }

    /// 設定目前選中的風格名稱。
    pub fn set_selected(&mut self, name: Option<String>) {
        self.selected = name;
    }

    /// 載入所有風格（內建 + 自訂）。自訂風格若與內建同名，以後載入的覆蓋
    /// 較早的；專案巢狀中最接近 cwd 的優先。safe mode 只有內建風格（REQ-051 D7）。
    pub fn load_output_styles(cwd: &Path, plugin_dirs: &[PathBuf]) -> OutputStyleSet {
        let mut set = OutputStyleSet::builtin_only();
        if crate::safe_mode::active() {
            return set;
        }
        // 載入順序：使用者、專案巢狀、managed、plugin。同名以後載入的覆蓋較早的。
        // `--restricted` 只留內建、managed 與 `--plugin-dir`（SA-050）。
        if !crate::restricted::active() {
            for style in load_user_dir().into_iter().chain(load_project_nested(cwd)) {
                set.insert(style);
            }
        }
        for style in load_managed_dir() {
            set.insert(style);
        }
        for style in load_plugin_dirs(plugin_dirs) {
            set.insert(style);
        }
        set
    }
}

/// frontmatter 與內容的分隔標記。
const FRONTMATTER_DELIM: &str = "---\n";

/// 解析單一風格檔。YAML 解析失敗時以檔名為名、欄位全空、內容為全文，
/// 不傳回錯誤（FR-075-04）。
fn parse_style_file(path: &Path, source: OutputStyleSource) -> OutputStyle {
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("style")
        .to_string();
    // 去掉副檔名作為預設名稱。
    let default_name = Path::new(&file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(&file_name)
        .to_string();

    let content = crate::link_registry::read_to_string(path).unwrap_or_default();

    // 嘗試分割 frontmatter：以 `---\n` 開頭，再找下一個 `\n---\n` 或 `\n---` 結尾。
    if let Some(rest) = content.strip_prefix(FRONTMATTER_DELIM) {
        if let Some(end) = rest.find("\n---") {
            let yaml_part = &rest[..end];
            let body = &rest[end + 4..]; // skip "\n---"
            match serde_yaml::from_str::<StyleFrontmatter>(yaml_part) {
                Ok(fm) => {
                    let name = fm.name.unwrap_or(default_name);
                    return OutputStyle {
                        name,
                        description: fm.description,
                        content: body.trim_start().to_string(),
                        keep_coding_instructions: fm.keep_coding_instructions,
                        force_for_plugin: fm.force_for_plugin,
                        source,
                    };
                }
                Err(_) => {
                    // YAML 解析失敗：以檔名載入，欄位全空，內容為全文，不中斷。
                    return OutputStyle {
                        name: default_name,
                        description: None,
                        content,
                        keep_coding_instructions: false,
                        force_for_plugin: false,
                        source,
                    };
                }
            }
        }
    }

    // 無 frontmatter：以檔名為名，內容為全文。
    OutputStyle {
        name: default_name,
        description: None,
        content,
        keep_coding_instructions: false,
        force_for_plugin: false,
        source,
    }
}

/// 從一個目錄遞迴載入所有 `*.md` 風格檔（使用 std::fs，避免額外依賴）。
fn load_dir(dir: &Path, source: OutputStyleSource) -> Vec<OutputStyle> {
    let dir = &crate::link_registry::locate(dir);
    let mut out = Vec::new();
    if !dir.is_dir() {
        return out;
    }
    collect_md_files(dir, &mut out, source);
    out
}

fn collect_md_files(dir: &Path, out: &mut Vec<OutputStyle>, source: OutputStyleSource) {
    let Ok(read_dir) = std::fs::read_dir(dir) else { return };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_md_files(&path, out, source.clone());
        } else if path.extension().map(|e| e == "md").unwrap_or(false) {
            out.push(parse_style_file(&path, source.clone()));
        }
    }
}

/// 專案層巢狀 `.claude/output-styles/`：從 cwd 往上走訪父目錄，最接近 cwd
/// 的同名風格優先（從最遠的祖先開始插入，讓最接近 cwd 的最後插入並覆蓋較遠的）。
fn load_project_nested(cwd: &Path) -> Vec<OutputStyle> {
    let mut layers: Vec<Vec<OutputStyle>> = Vec::new();
    let mut dir = cwd.to_path_buf();
    loop {
        let styles_dir = dir.join(".claude").join("output-styles");
        layers.push(load_dir(&styles_dir, OutputStyleSource::Project));
        if !dir.pop() {
            break;
        }
    }
    let mut out = Vec::new();
    for layer in layers.into_iter().rev() {
        for style in layer {
            out.push(style);
        }
    }
    out
}

/// 使用者層 `~/.claude/output-styles/`。
fn load_user_dir() -> Vec<OutputStyle> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    load_dir(&home.join(".claude").join("output-styles"), OutputStyleSource::User)
}

/// Managed policy 目錄下的 `output-styles/`。
fn load_managed_dir() -> Vec<OutputStyle> {
    let dir = Path::new("/etc/oh-my-moda/output-styles");
    load_dir(dir, OutputStyleSource::Managed)
}

/// Plugin `output-styles/` 子目錄（來自 `--plugin-dir` 載入的 plugin 根目錄）。
fn load_plugin_dirs(plugin_dirs: &[PathBuf]) -> Vec<OutputStyle> {
    let mut out = Vec::new();
    for d in plugin_dirs {
        out.extend(load_dir(&d.join("output-styles"), OutputStyleSource::Plugin));
    }
    out
}


#[cfg(test)]
mod tests;
