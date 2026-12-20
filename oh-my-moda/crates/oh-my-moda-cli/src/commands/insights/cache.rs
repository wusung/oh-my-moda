//! `ommd insights` 每會話分析快取（D-043）。
//!
//! `analyzed-sessions.json` 以會話 ID 為鍵，存每個會話的分析結果與會話檔（`<id>.messages.jsonl`）
//! 的大小／mtime；會話檔變動即重算該會話。報告恆涵蓋全部會話：total＝全部非佔位會話，
//! 分析對象取最近 MAX_SESSIONS 個（過短會話略過），已快取且未變動者直接沿用。
//! 舊格式（純 ID 清單）或無法解析的檔案視為無快取，下次寫回時以新格式覆寫。

use super::{analyze_session, is_short_session, SessionAnalysis, ANALYZED_STATE_NAME, MAX_SESSIONS, PLACEHOLDER_ID};
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::history::read_history;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

/// 快取格式版本；不符即視為無快取。
const CACHE_VERSION: u32 = 2;

/// 會話檔指紋：大小＋mtime，任一變動即重算。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct FileStamp {
    pub(super) size: u64,
    pub(super) mtime_secs: u64,
    pub(super) mtime_nanos: u32,
}

/// 單一會話的快取項目；`analysis` 為 `None` 表示過短會話（已判定略過）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct CachedSession {
    pub(super) stamp: FileStamp,
    pub(super) analysis: Option<SessionAnalysis>,
}

/// `analyzed-sessions.json` 內容。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(super) struct SessionCache {
    pub(super) version: u32,
    pub(super) sessions: BTreeMap<String, CachedSession>,
}

/// 一次收集的結果。
#[derive(Debug, Default)]
pub(super) struct Collected {
    /// 納入報告的會話分析（最多 MAX_SESSIONS 個，依最近使用排序）。
    pub(super) sessions: Vec<SessionAnalysis>,
    /// 全部非佔位會話數。
    pub(super) total: usize,
    /// 本次實際重算（未命中快取）的會話數。
    pub(super) recomputed: usize,
}

/// 讀取快取；不存在、舊格式（ID 清單）、版本不符或解析失敗 → 空快取。
pub(super) fn load(dir: &Path) -> SessionCache {
    let Ok(content) = fs::read_to_string(dir.join(ANALYZED_STATE_NAME)) else {
        return SessionCache::default();
    };
    match serde_json::from_str::<SessionCache>(&content) {
        Ok(c) if c.version == CACHE_VERSION => c,
        _ => SessionCache::default(),
    }
}

/// 以新格式寫回快取。
pub(super) fn save(dir: &Path, cache: &SessionCache) -> std::io::Result<()> {
    let mut out = cache.clone();
    out.version = CACHE_VERSION;
    let json = serde_json::to_string_pretty(&out).map_err(std::io::Error::other)?;
    fs::write(dir.join(ANALYZED_STATE_NAME), json)
}

/// 讀會話檔指紋。
fn stamp_of(path: &Path) -> Option<FileStamp> {
    let meta = fs::metadata(path).ok()?;
    let mtime = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(FileStamp { size: meta.len(), mtime_secs: mtime.as_secs(), mtime_nanos: mtime.subsec_nanos() })
}

/// 走訪全部會話：計 total、取最近 MAX_SESSIONS 個非過短會話，命中快取則沿用；回傳結果與新快取。
/// 新快取只保留仍存在的會話（已刪除會話的項目移除）。
pub(super) fn collect(store: &SessionStore, cache: &SessionCache) -> (Collected, SessionCache) {
    let mut out = Collected::default();
    let mut next = SessionCache { version: CACHE_VERSION, sessions: BTreeMap::new() };
    for rec in store.list_sessions() {
        if rec.id == PLACEHOLDER_ID {
            continue;
        }
        out.total += 1;
        let old = cache.sessions.get(&rec.id);
        if out.sessions.len() >= MAX_SESSIONS {
            if let Some(entry) = old {
                next.sessions.insert(rec.id.clone(), entry.clone());
            }
            continue;
        }
        let Ok(id) = uuid::Uuid::parse_str(&rec.id) else {
            continue;
        };
        let path = store.messages_path(&id);
        let Some(stamp) = stamp_of(&path) else {
            continue;
        };
        let entry = match old.filter(|e| e.stamp == stamp) {
            Some(hit) => hit.clone(),
            None => {
                let Ok(entries) = read_history(&path) else {
                    continue;
                };
                out.recomputed += 1;
                let analysis = (!is_short_session(&entries)).then(|| analyze_session(&rec.id, &entries));
                CachedSession { stamp, analysis }
            }
        };
        if let Some(a) = &entry.analysis {
            out.sessions.push(a.clone());
        }
        next.sessions.insert(rec.id.clone(), entry);
    }
    (out, next)
}
