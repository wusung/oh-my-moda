//! `ommd checkpoint` — 建立、列出與還原檔案檢查點（REQ-074）。
//!
//! 快照持久化於 `~/.moda/checkpoints/<uuid>.json`；`checkpoint create`
//! 寫入快照並回傳 UUID，`checkpoint list` 列出全部（無則顯示「無檢查點」），
//! `checkpoint restore <uuid>` 將內容寫回原路徑。symlink 與 hard link 跳過並
//! 印出 skipped 警告；寫入錯誤不靜默、結束碼非零。

use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use uuid::Uuid;

/// 檢查點儲存目錄：`~/.moda/checkpoints/`。
const CHECKPOINT_EXT: &str = ".json";
/// FR-074-06：每會話檢查點上限（超限回收最舊，首份快照保留）。
const DEFAULT_MAX_CHECKPOINTS: usize = 100;

/// `ommd checkpoint` 引數。
#[derive(Debug, Args)]
pub(crate) struct CheckpointArgs {
    #[command(subcommand)]
    command: CheckpointCommand,
}

#[derive(Debug, Subcommand)]
enum CheckpointCommand {
    /// 建立一個檔案的檢查點快照（輸出 `檢查點已建立：<UUID>`）。
    Create {
        /// 檢查點名稱，顯示於 `checkpoint list` 與 `/rewind` 選單。
        #[arg(value_name = "NAME")]
        name: String,
        /// 要快照的檔案路徑。
        #[arg(long = "file", value_name = "FILE")]
        file: PathBuf,
    },
    /// 列出所有檢查點；無檢查點時顯示「無檢查點」。
    List,
    /// 將檢查點內容還原至各檔案原路徑。
    Restore {
        /// 檢查點 UUID（`checkpoint create` 回傳值）。
        #[arg(value_name = "UUID")]
        uuid: String,
    },
}

/// 一個檢查點的持久化結構（寫入 `~/.moda/checkpoints/<uuid>.json`）。
#[derive(Debug, Serialize, Deserialize)]
struct Checkpoint {
    uuid: String,
    name: String,
    /// Unix 納秒，用於依建立時間排序與最舊回收。
    created_at: u64,
    files: Vec<CheckpointFile>,
}

/// 快照中的單一檔案。
#[derive(Debug, Serialize, Deserialize)]
struct CheckpointFile {
    /// 絕對路徑（create 時即解析，不跟隨 symlink，保留連結本身路徑）。
    path: String,
    /// 檔案內容（UTF-8；不可轉碼位元以 U+FFFD 取代）。
    content: String,
}

/// `ommd checkpoint` 入口（app.rs 分派呼叫）。
pub(crate) fn run(args: CheckpointArgs) {
    let dir = default_store_dir();
    match args.command {
        CheckpointCommand::Create { name, file } => match create_at(&dir, &name, &file) {
            Ok(uuid) => {
                println!("檢查點已建立：{uuid}");
            }
            Err(e) => {
                eprintln!("Error: 建立檢查點失敗：{e}");
                process::exit(1);
            }
        },
        CheckpointCommand::List => cmd_list(&dir),
        CheckpointCommand::Restore { uuid } => {
            if let Err(e) = restore_at(&dir, &uuid) {
                eprintln!("Error: 還原檢查點失敗：{e}");
                process::exit(1);
            }
        }
    }
}

/// 預設儲存目錄 `~/.moda/checkpoints/`（不存在則建立）。
fn default_store_dir() -> PathBuf {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = home.join(".moda").join("checkpoints");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// 將 `file` 解析為絕對路徑：相對路徑以目前工作目錄為基底；
/// 不 canonicalize，保留 symlink 路徑本身（restore 時需判斷連結）。
fn resolve_abs_path(file: &Path) -> PathBuf {
    if file.is_absolute() {
        file.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(file))
            .unwrap_or_else(|_| file.to_path_buf())
    }
}

/// 讀取檔案內容；不可轉碼位元以 U+FFFD 取代，避免二進位檔案中斷建立。
fn read_file_lossy(file: &Path) -> Result<String, String> {
    fs::read(file)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|e| format!("無法讀取 {}：{}", file.display(), e))
}

/// 建立檢查點並持久化於指定目錄，回傳 UUID。
fn create_at(dir: &Path, name: &str, file: &Path) -> Result<String, String> {
    let abs = resolve_abs_path(file);
    let content = read_file_lossy(&abs)?;
    let uuid = Uuid::new_v4().to_string();
    let ckpt = Checkpoint {
        uuid: uuid.clone(),
        name: name.to_string(),
        created_at: now_nanos(),
        files: vec![CheckpointFile {
            path: abs.display().to_string(),
            content,
        }],
    };
    let json = serde_json::to_string_pretty(&ckpt)
        .map_err(|e| format!("序列化檢查點失敗：{e}"))?;
    fs::create_dir_all(dir).map_err(|e| {
        format!("無法建立檢查點目錄 {}：{}", dir.display(), e)
    })?;
    let path = checkpoint_file_path(dir, &uuid);
    fs::write(&path, json)
        .map_err(|e| format!("無法寫入檢查點 {}：{}", path.display(), e))?;
    evict_at(dir);
    Ok(uuid)
}

/// 依建立時間舊→新讀取全部檢查點（損毀檔案略過）。
fn list_at(dir: &Path) -> Vec<Checkpoint> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<Checkpoint> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        if let Ok(ckpt) = serde_json::from_str::<Checkpoint>(&text) {
            out.push(ckpt);
        }
    }
    out.sort_by_key(|c| c.created_at);
    out
}

/// 列印 `checkpoint list` 輸出。
fn cmd_list(dir: &Path) {
    let ckpts = list_at(dir);
    if ckpts.is_empty() {
        println!("無檢查點");
        return;
    }
    for ck in &ckpts {
        println!("{}  {}  {} 個檔案", ck.uuid, ck.name, ck.files.len());
    }
}

/// FR-074-06：超過上限時回收最舊檢查點；同一檔案路徑的首份快照永久保留。
fn evict_at(dir: &Path) {
    let max = DEFAULT_MAX_CHECKPOINTS;
    let ckpts = list_at(dir);
    if ckpts.len() <= max {
        return;
    }
    // 每個檔案路徑出現的最早檢查點索引＝首份快照，受保護不回收。
    let mut first_index: HashMap<String, usize> = HashMap::new();
    for (i, ck) in ckpts.iter().enumerate() {
        for f in &ck.files {
            first_index.entry(f.path.clone()).or_insert(i);
        }
    }
    let protected: HashSet<usize> = first_index.values().cloned().collect();
    let need = ckpts.len() - max;
    let mut removed = 0usize;
    for (i, ck) in ckpts.iter().enumerate() {
        if removed >= need {
            break;
        }
        if protected.contains(&i) {
            continue;
        }
        let _ = fs::remove_file(checkpoint_file_path(dir, &ck.uuid));
        removed += 1;
    }
}

/// 還原檢查點至各檔案原路徑。
fn restore_at(dir: &Path, uuid: &str) -> Result<RestoreReport, String> {
    let path = checkpoint_file_path(dir, uuid);
    if !path.exists() {
        return Err(format!(
            "讀取檢查點 {uuid} 失敗：No such file or directory (os error 2)"
        ));
    }
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("讀取檢查點 {uuid} 失敗：{e}"))?;
    let ckpt: Checkpoint = serde_json::from_str(&text)
        .map_err(|e| format!("讀取檢查點 {uuid} 失敗：{e}"))?;
    let mut report = RestoreReport::default();
    for f in &ckpt.files {
        let p = Path::new(&f.path);
        let meta = match p.symlink_metadata() {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                // 路徑不存在：fs::write 會建立新檔（新路徑建立）。
                match fs::write(p, &f.content) {
                    Ok(()) => report.restored += 1,
                    Err(e) => report.errors.push(format!("{}：{}", f.path, e)),
                }
                continue;
            }
            Err(e) => {
                report.errors.push(format!("{}：{}", f.path, e));
                continue;
            }
        };
        let ft = meta.file_type();
        if ft.is_symlink() {
            report.skipped += 1;
            println!("skipped: {}（symlink，未寫入）", f.path);
            continue;
        }
        if ft.is_file() {
            #[cfg(unix)]
            if meta.nlink() > 1 {
                report.skipped += 1;
                println!("skipped: {}（hard link，未寫入）", f.path);
                continue;
            }
        }
        match fs::write(p, &f.content) {
            Ok(()) => report.restored += 1,
            Err(e) => report.errors.push(format!("{}：{}", f.path, e)),
        }
    }
    if report.skipped > 0 {
        println!(
            "skipped {} 個檔案（symlink/hard link，未寫入）",
            report.skipped
        );
    }
    println!("已還原 {} 個檔案", report.restored);
    if !report.errors.is_empty() {
        Err(format!(
            "還原完成但 {} 個檔案寫入失敗",
            report.errors.len()
        ))
    } else {
        Ok(report)
    }
}

fn checkpoint_file_path(dir: &Path, uuid: &str) -> PathBuf {
    dir.join(format!("{uuid}{CHECKPOINT_EXT}"))
}

fn now_nanos() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// `restore_at` 的執行結果。
#[derive(Debug, Default)]
struct RestoreReport {
    restored: usize,
    skipped: usize,
    errors: Vec<String>,
}

#[cfg(test)]
mod tests;
