//! `ommd checkpoint` — 檢查點/還原管理（REQ-074 / FR-074-01～08）。
//!
//! 提供檢查點建立、列表與還原的純邏輯模組。實際的互動式 `/rewind` 選單
//! 由 ommd 會話層呼叫；本子命令供 CLI 管理與測試使用。
//! 僅追蹤檔案編輯工具修改的檔案（不追蹤 Bash 寫入，見 REQ-074 開放問題）。

use crate::*;
use clap::Args;
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// 每會話檢查點上限（FR-074-06）。
pub(crate) const MAX_CHECKPOINTS: usize = 100;

/// 單一檢查點：記錄觸發檢查點的提示詞與各檔案在該點之前的快照內容。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Checkpoint {
    pub(crate) id: String,
    pub(crate) prompt: String,
    pub(crate) files: BTreeMap<String, String>, // path -> snapshot 內容
}

/// 檢查點存放（記憶體內；持久化由 session store 負責）。
#[derive(Debug, Clone, Default)]
pub(crate) struct CheckpointStore {
    pub(crate) checkpoints: Vec<Checkpoint>,
}

impl CheckpointStore {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// FR-074-01 / FR-074-06：建立檢查點。超限時捨棄最舊，但保留每檔首份快照。
    pub(crate) fn create(&mut self, prompt: String, files: BTreeMap<String, String>) -> String {
        let id = Uuid::new_v4().to_string();
        let checkpoint = Checkpoint { id: id.clone(), prompt, files };

        if self.checkpoints.len() >= MAX_CHECKPOINTS {
            if let Some(idx) = self.find_evictable_index() {
                self.checkpoints.remove(idx);
            } else {
                // 所有檢查點都是某個檔案的首份快照，無法回收；不加入新檢查點
                return self.checkpoints[0].id.clone();
            }
        }
        self.checkpoints.push(checkpoint);
        id
    }

    /// 找出可安全回收的最舊檢查點索引（非任何檔案的首份快照）。
    fn find_evictable_index(&self) -> Option<usize> {
        for (i, cp) in self.checkpoints.iter().enumerate() {
            if !self.is_first_snapshot_for_any_file(i) {
                return Some(i);
            }
        }
        None
    }

    /// 檢查索引 i 的檢查點是否為某個檔案的「首份快照」（該檔案不在更早的檢查點中）。
    fn is_first_snapshot_for_any_file(&self, idx: usize) -> bool {
        let cp = &self.checkpoints[idx];
        for path in cp.files.keys() {
            if self
                .checkpoints
                .iter()
                .take(idx)
                .all(|earlier| !earlier.files.contains_key(path))
            {
                return true;
            }
        }
        false
    }

    /// FR-074-02：列出本會話所有檢查點（依建立時間，最新在前）。
    pub(crate) fn list(&self) -> Vec<&Checkpoint> {
        let mut v: Vec<&Checkpoint> = self.checkpoints.iter().collect();
        v.reverse();
        v
    }

    /// 依 ID 取得檢查點。
    pub(crate) fn get(&self, id: &str) -> Option<&Checkpoint> {
        self.checkpoints.iter().find(|c| c.id == id)
    }

    /// 檢查點數量。
    pub(crate) fn len(&self) -> usize {
        self.checkpoints.len()
    }
}

/// FR-074-08：還原檔案。symlink / hard link 跳過並計入 skipped。
/// 回傳 (寫入成功數, 跳過數)。任何寫入錯誤立即回傳 Err（不靜默部分成功，NFR-074-03）。
pub(crate) fn restore_files(checkpoint: &Checkpoint) -> Result<(usize, usize), String> {
    let mut restored = 0usize;
    let mut skipped = 0usize;

    for (path, content) in &checkpoint.files {
        let p = Path::new(path);
        let metadata = match std::fs::symlink_metadata(p) {
            Ok(m) => m,
            Err(_) => {
                // 路徑不存在：建立父目錄後直接寫入
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match std::fs::write(p, content) {
                    Ok(_) => restored += 1,
                    Err(e) => return Err(format!("無法寫入 {path}: {e}")),
                }
                continue;
            }
        };

        if metadata.file_type().is_symlink() {
            skipped += 1;
            continue;
        }
        // nlink > 1 表示該檔案有多個硬連結，寫入會影響其他路徑：跳過（僅 Unix）
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if metadata.nlink() > 1 {
                skipped += 1;
                continue;
            }
        }

        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        match std::fs::write(p, content) {
            Ok(_) => restored += 1,
            Err(e) => return Err(format!("無法寫入 {path}: {e}")),
        }
    }

    Ok((restored, skipped))
}

/// `ommd checkpoint` 參數。
#[derive(Debug, Args)]
pub(crate) struct CheckpointArgs {
    #[command(subcommand)]
    pub(crate) command: Option<CheckpointSubCommand>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum CheckpointSubCommand {
    /// 列出檢查點。
    List {
        /// 檢查點儲存目錄（預設 ~/.moda/checkpoints）。
        #[arg(long, value_name = "DIR")]
        dir: Option<PathBuf>,
    },
    /// 還原指定檢查點的檔案。
    Restore {
        /// 檢查點 ID。
        #[arg(value_name = "ID")]
        id: String,
        /// 檢查點儲存目錄（預設 ~/.moda/checkpoints）。
        #[arg(long, value_name = "DIR")]
        dir: Option<PathBuf>,
    },
    /// 建立新檢查點並快照指定檔案。
    Create {
        /// 觸發檢查點的提示詞。
        #[arg(value_name = "PROMPT")]
        prompt: String,
        /// 要快照的檔案路徑（可重複）。
        #[arg(short = 'f', long = "file", value_name = "FILE")]
        files: Vec<String>,
    },
}

/// 執行 `ommd checkpoint` 子命令。
pub(crate) fn run(args: CheckpointArgs) {
    match args.command {
        Some(CheckpointSubCommand::List { dir }) => {
            let dir = dir.unwrap_or_else(default_checkpoint_dir);
            match list_checkpoints(&dir) {
                Ok(entries) => {
                    if entries.is_empty() {
                        println!("無檢查點。");
                    } else {
                        println!("檢查點清單（{} 個）：", entries.len());
                        for (id, prompt) in entries {
                            println!("  {id}  {prompt}");
                        }
                    }
                }
                Err(e) => eprintln!("列出檢查點失敗：{e}"),
            }
        }
        Some(CheckpointSubCommand::Restore { id, dir }) => {
            let dir = dir.unwrap_or_else(default_checkpoint_dir);
            match restore_checkpoint_from_dir(&dir, &id) {
                Ok((restored, skipped)) => {
                    if skipped > 0 {
                        println!(
                            "還原完成：{restored} 個檔案寫入，{skipped} 個 symlink/hard link 已跳過。"
                        );
                    } else {
                        println!("還原完成：{restored} 個檔案已寫入。");
                    }
                }
                Err(e) => eprintln!("還原檢查點失敗：{e}"),
            }
        }
        Some(CheckpointSubCommand::Create { prompt, files }) => {
            let mut snapshots = BTreeMap::new();
            for f in &files {
                match std::fs::read_to_string(f) {
                    Ok(content) => {
                        snapshots.insert(f.clone(), content);
                    }
                    Err(e) => eprintln!("警告：無法讀取 {f}: {e}，已略過"),
                }
            }
            let mut store = CheckpointStore::new();
            let id = store.create(prompt, snapshots);
            println!("檢查點已建立：{id}");
        }
        None => {
            println!("ommd checkpoint — 檢查點/還原管理（REQ-074）");
            println!("子命令：list, restore <id>, create <prompt> [-f <file>…]");
        }
    }
}

/// 預設檢查點儲存目錄。
fn default_checkpoint_dir() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join(".moda").join("checkpoints"))
        .unwrap_or_else(|| PathBuf::from(".moda/checkpoints"))
}

/// 從目錄列出檢查點（讀取 *.json 檔案）。
fn list_checkpoints(dir: &Path) -> Result<Vec<(String, String)>, String> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("讀取目錄失敗：{e}"))? {
        let entry = entry.map_err(|e| format!("讀取目錄項目失敗：{e}"))?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let content = std::fs::read_to_string(&path).map_err(|e| format!("讀取檢查點失敗：{e}"))?;
        let checkpoint: Checkpoint = serde_json::from_str(&content)
            .map_err(|e| format!("解析檢查點失敗：{e}"))?;
        entries.push((checkpoint.id, checkpoint.prompt));
    }
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(entries)
}

/// 從目錄還原指定檢查點。
fn restore_checkpoint_from_dir(dir: &Path, id: &str) -> Result<(usize, usize), String> {
    let path = dir.join(format!("{id}.json"));
    let content = std::fs::read_to_string(&path)
        .map_err(|e| format!("讀取檢查點 {id} 失敗：{e}"))?;
    let checkpoint: Checkpoint = serde_json::from_str(&content)
        .map_err(|e| format!("解析檢查點失敗：{e}"))?;
    restore_files(&checkpoint)
}

#[cfg(test)]
mod tests;
