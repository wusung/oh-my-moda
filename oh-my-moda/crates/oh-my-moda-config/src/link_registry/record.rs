//! 登記檔的內容與格式。

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const VERSION: u32 = 1;

/// 執行中的沙箱命令。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    /// 執行命令的 ommd；`0` 代表它已放棄收尾，只看沙箱內的行程是否結束。
    pub pid: u32,
    /// 行程的啟動時間（`/proc/<pid>/stat` 第 22 欄），與 `boot` 一起分辨重複使用的行程編號。
    pub start: u64,
    pub boot: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// 預期目標（連結的內容，未解析）；`None` 代表這個位置不得是連結。
    pub target: Option<PathBuf>,
    /// 使用中的 [`Record::runs`]。
    pub runs: BTreeSet<String>,
}

/// 一份登記檔。`links` 的鍵是連結自身的實際位置。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    pub links: BTreeMap<PathBuf, Link>,
    pub runs: BTreeMap<String, Run>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileFormat {
    version: u32,
    runs: BTreeMap<String, Run>,
    links: Vec<LinkFormat>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkFormat {
    path: String,
    target: Option<String>,
    runs: BTreeSet<String>,
}

impl Record {
    pub fn parse(content: &[u8]) -> Result<Self, String> {
        let file: FileFormat = serde_json::from_slice(content).map_err(|e| e.to_string())?;
        if file.version != VERSION {
            return Err(format!("不支援的版本 {}", file.version));
        }
        let mut links = BTreeMap::new();
        for link in file.links {
            let path = decode(&link.path).filter(|p| p.is_absolute()).ok_or("連結路徑不正確")?;
            let target = link.target.map(|t| decode(&t).ok_or("連結目標不正確")).transpose()?;
            if link.runs.is_empty() || !link.runs.iter().all(|run| file.runs.contains_key(run)) {
                return Err("連結沒有對應的命令".to_string());
            }
            links.insert(path, Link { target, runs: link.runs });
        }
        Ok(Self { links, runs: file.runs })
    }

    pub fn to_json(&self) -> String {
        let link = |(path, link): (&PathBuf, &Link)| LinkFormat {
            path: encode(path),
            target: link.target.as_deref().map(encode),
            runs: link.runs.clone(),
        };
        let file = FileFormat { version: VERSION, runs: self.runs.clone(), links: self.links.iter().map(link).collect() };
        serde_json::to_string_pretty(&file).unwrap_or_default()
    }
}

/// 路徑不一定是 UTF-8：無法表示的位元組與 `%` 寫成 `%XX`。
fn encode(path: &Path) -> String {
    let mut out = String::new();
    for chunk in path.as_os_str().as_encoded_bytes().utf8_chunks() {
        out.push_str(&chunk.valid().replace('%', "%25"));
        chunk.invalid().iter().for_each(|b| out.push_str(&format!("%{b:02X}")));
    }
    out
}

fn decode(text: &str) -> Option<PathBuf> {
    let mut parts = text.split('%');
    let mut out = parts.next()?.as_bytes().to_vec();
    for part in parts {
        out.push(u8::from_str_radix(part.get(..2)?, 16).ok()?);
        out.extend_from_slice(&part.as_bytes()[2..]);
    }
    (!out.is_empty() && !out.contains(&0)).then(|| to_path(out)).flatten()
}

#[cfg(unix)]
fn to_path(bytes: Vec<u8>) -> Option<PathBuf> {
    Some(PathBuf::from(<std::ffi::OsString as std::os::unix::ffi::OsStringExt>::from_vec(bytes)))
}

#[cfg(not(unix))]
fn to_path(bytes: Vec<u8>) -> Option<PathBuf> {
    String::from_utf8(bytes).ok().map(PathBuf::from)
}
