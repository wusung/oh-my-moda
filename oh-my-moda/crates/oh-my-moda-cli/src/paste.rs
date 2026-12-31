//! Paste collapsing (REQ-201).
//!
//! 在互動輸入中偵測貼上（優先 bracketed paste DECSET 2004，`ESC[200~ … ESC[201~`；
//! 無該模式則退回至單次讀取塊的啟發式），將超過閾值（800 字元或 3 行）的貼上折疊
//! 為單行佔位符 `[Pasted text #N +M lines]`，完整內容以內容定址方式存於 paste
//! cache（`~/.moda/paste-cache/<sha256>`，檔 0600／目錄 0700），提交時還原完整內容
//! 送給模型；佔位符在輸入框中為一般可編輯文字，可與一般文字混排、整段刪除。
//!
//! 編號（NFR-201-03）：每次貼上作業配發一個新的 N（程序內單調遞增、唯一）。原始 stdin 讀到的
//! `ESC[200~` 在讀入時改寫為 `ESC[200;N~`（[`canonical_bytes`]），之後所有內部位元組都攜帶 N，
//! 輸入列重繪重播位元組時不會重新配號。
//!
//! 此模組只負責純邏輯與快取；終端偵測與輸入迴圈整合由 `interactive.rs` 負責。

pub mod mark;

use std::collections::HashMap;
use std::fs;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use dirs;
use sha2::{Digest, Sha256};

/// 折疊閾值：字元數（OQ-1：沿用 Claude Code 的 800）。
pub const PASTE_FOLD_CHARS: usize = 800;
/// 折疊閾值：行數（OQ-1：沿用 Claude Code 的 3 行）。
pub const PASTE_FOLD_LINES: usize = 3;

/// Bracketed paste 起始／結束標記（DECSET 2004）。
pub const BRACKETED_PASTE_START: &str = "\x1b[200~";
pub const BRACKETED_PASTE_END: &str = "\x1b[201~";

/// 佔位符前綴：`[Pasted text #`。
const PLACEHOLDER_PREFIX: &str = "[Pasted text #";

/// 內部標記前綴：`ESC[200;` 之後為編號，以 `~` 結束。
const TAGGED_START_PREFIX: &str = "\x1b[200;";

/// 預設 paste cache 根目錄：`~/.moda/paste-cache`（OQ-2；與 ~/.moda/plans、~/.moda/sessions 同一慣例）。
pub fn default_cache_dir() -> PathBuf {
    dirs::home_dir()
        .map(|home| home.join(".moda/paste-cache"))
        .unwrap_or_else(|| PathBuf::from(".moda/paste-cache"))
}

/// 程序內的貼上編號計數器（NFR-201-03：N 單調遞增、session 內唯一）。
static PASTE_N: AtomicUsize = AtomicUsize::new(1);

/// 配發下一個貼上編號。每次貼上作業只呼叫一次。
pub fn next_paste_n() -> usize {
    PASTE_N.fetch_add(1, Ordering::SeqCst)
}

/// 內部開始標記：`ESC[200;N~`，攜帶第 N 次貼上的編號。
pub fn tagged_start(id: usize) -> String {
    format!("{TAGGED_START_PREFIX}{id}~")
}

/// 把原始 `ESC[200~` 改寫為 `ESC[200;N~`，每個開始標記配發一個新編號；已攜帶編號者不動（冪等）。
/// 只在位元組第一次從終端讀入時呼叫，之後重播不得再呼叫。
pub fn canonical_bytes(bytes: &[u8]) -> Vec<u8> {
    let plain = BRACKETED_PASTE_START.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() + 8);
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(plain) {
            out.extend_from_slice(tagged_start(next_paste_n()).as_bytes());
            i += plain.len();
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

/// 字串版本的 [`canonical_bytes`]（輸入為合法 UTF-8 時結果也是）。
pub fn canonical(text: &str) -> String {
    String::from_utf8_lossy(&canonical_bytes(text.as_bytes())).into_owned()
}

/// 找出第一個開始標記：`(位置, 長度, 編號)`。原始 `ESC[200~` 會在此配發新編號；`ESC[200;N~` 直接取 N。
pub fn find_paste_start(text: &str) -> Option<(usize, usize, usize)> {
    let plain = text.find(BRACKETED_PASTE_START);
    let tagged = text.find(TAGGED_START_PREFIX).and_then(|at| {
        let rest = &text[at + TAGGED_START_PREFIX.len()..];
        let end = rest.find('~')?;
        let id = rest[..end].parse::<usize>().ok()?;
        Some((at, TAGGED_START_PREFIX.len() + end + 1, id))
    });
    match (plain, tagged) {
        (Some(p), Some(t)) if p < t.0 => Some((p, BRACKETED_PASTE_START.len(), next_paste_n())),
        (Some(_), Some(t)) => Some(t),
        (Some(p), None) => Some((p, BRACKETED_PASTE_START.len(), next_paste_n())),
        (None, Some(t)) => Some(t),
        (None, None) => None,
    }
}

/// 本 session 的貼上內容。`clone` 共用同一份快取：回合中送出的訊息由另一處折疊（D-199）。
#[derive(Debug, Clone, Default)]
pub struct PasteState(Arc<Mutex<Pastes>>);

/// 待還原的貼上內容（快取內鍵為 id，值為完整文字）。
#[derive(Debug, Default)]
struct Pastes {
    /// id → 完整貼上文字（快取未過期前保留，供歷史回取重複還原）。
    cache: HashMap<usize, String>,
    /// paste cache 根目錄。
    dir: PathBuf,
}

impl PasteState {
    /// 建立 paste state，並確保 cache 目錄存在（0700）。
    /// 目錄建立／權限失敗不靜默忽略：印出通知，session 仍可使用記憶體內快取。
    pub fn new(dir: PathBuf) -> Self {
        if let Err(e) = fs::create_dir_all(&dir) {
            eprintln!("ommd: notice: paste cache 目錄建立失敗 {dir:?}: {e}");
        } else {
            // Windows 無 POSIX 權限位元，略過 chmod（D-040）。
            #[cfg(unix)]
            if let Err(e) = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)) {
                eprintln!("ommd: notice: paste cache 目錄權限設定失敗 {dir:?}: {e}");
            }
        }
        Self(Arc::new(Mutex::new(Pastes { cache: HashMap::new(), dir })))
    }

    fn pastes(&self) -> MutexGuard<'_, Pastes> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// 以編號 `id` 存入貼上文字，見 [`Pastes::store`]。
    pub fn store(&mut self, id: usize, text: &str) -> usize {
        self.pastes().store(id, text)
    }

    /// 取得 id 對應的完整文字（不消除；供歷史回取重複還原）。
    pub fn text_for(&self, id: usize) -> Option<String> {
        self.pastes().cache.get(&id).cloned()
    }
}

impl Pastes {
    /// 快取檔路徑（內容定址：<sha256>）。
    fn cache_path(&self, sha: &str) -> PathBuf {
        self.dir.join(sha)
    }

    /// 以編號 `id` 存入貼上文字（編號由 [`next_paste_n`] 或攜帶的標記取得）。
    /// 不依內容去重：同內容兩次貼上是兩個編號（SA-303 續做）。檔案權限 0600（NFR-201-01）。同編號重複存入不覆寫。
    fn store(&mut self, id: usize, text: &str) -> usize {
        if self.cache.contains_key(&id) {
            return id;
        }
        let sha = sha256_hex(text);
        let path = self.cache_path(&sha);
        match fs::File::create(&path) {
            Ok(mut f) => {
                #[cfg(unix)]
                if let Err(e) = f.set_permissions(fs::Permissions::from_mode(0o600)) {
                    eprintln!("ommd: notice: paste cache 檔案權限設定失敗 {path:?}: {e}");
                }
                if let Err(e) = f.write_all(text.as_bytes()) {
                    eprintln!("ommd: notice: paste cache 檔案寫入失敗 {path:?}: {e}");
                }
            }
            Err(e) => eprintln!("ommd: notice: paste cache 檔案建立失敗 {path:?}: {e}"),
        }
        self.cache.insert(id, text.to_string());
        id
    }
}

/// 貼上是否應折疊：超過 800 字元或 3 行（FR-201-01）。
pub fn is_oversized(text: &str) -> bool {
    text.chars().count() > PASTE_FOLD_CHARS || text.lines().count() > PASTE_FOLD_LINES
}

/// 產生佔位符：`[Pasted text #N +M lines]`（FR-201-01）。
pub fn placeholder(id: usize, lines: usize) -> String {
    format!("[Pasted text #{id} +{lines} lines]")
}

/// 將輸入字串中的佔位符還原為快取中的完整文字。
/// 快取已遺失的佔位符：移除佔位符、將其餘文字保留、並印出一行通知（FR-201-06 一般提示語路徑）。
/// 佔位符本身永不出現在回傳內容中（FR-201-03）。
pub fn expand_placeholders(state: &PasteState, input: &str) -> String {
    segments(state, input).into_iter().map(|(_, text)| text).collect()
}

/// 同 [`expand_placeholders`]，但分出哪些段落來自折疊的貼上（D-425）。
pub fn segments(state: &PasteState, input: &str) -> Vec<mark::Segment> {
    let mut out = String::with_capacity(input.len());
    let mut done = Vec::new();
    let mut i = 0;
    let bytes = input.as_bytes();
    while i < bytes.len() {
        // 以位元組索引掃描，避免切壞多位元組字元（placeholder 純 ASCII，安全）。
        let rest = &input[i..];
        match rest.find(PLACEHOLDER_PREFIX) {
            None => {
                out.push_str(rest);
                break;
            }
            Some(rel) => {
                out.push_str(&rest[..rel]);
                let after = &rest[rel + PLACEHOLDER_PREFIX.len()..];
                // 內容形如 `123 +45 lines`，以 `]` 結束。
                if let Some(end) = after.find(']') {
                    let inner = &after[..end];
                    let id = inner.split_whitespace().next().and_then(|t| t.trim_start_matches('#').parse::<usize>().ok());
                    if let Some(id) = id {
                        match state.text_for(id) {
                            Some(full) => {
                                done.push((false, std::mem::take(&mut out)));
                                done.push((true, full));
                            }
                            None => {
                                eprintln!(
                                    "ommd: notice: paste cache lost for [Pasted text #{id}]; placeholder removed"
                                );
                                // 移除佔位符（不輸出任何文字）
                            }
                        }
                        i = i + rel + PLACEHOLDER_PREFIX.len() + end + 1;
                        continue;
                    }
                }
                // 不是合法佔位符格式：將前綴原樣保留，繼續往後掃描。
                out.push_str(PLACEHOLDER_PREFIX);
                i = i + rel + PLACEHOLDER_PREFIX.len();
            }
        }
    }
    done.push((false, out));
    done
}

/// 輸入中是否含快取已遺失的佔位符（FR-201-06 的判斷依據）。
pub fn has_lost_placeholder(state: &PasteState, input: &str) -> bool {
    input.match_indices(PLACEHOLDER_PREFIX).any(|(at, _)| {
        let after = &input[at + PLACEHOLDER_PREFIX.len()..];
        let Some(end) = after.find(']') else { return false };
        let id = after[..end].split_whitespace().next().and_then(|t| t.parse::<usize>().ok());
        matches!(id, Some(id) if state.text_for(id).is_none())
    })
}

/// 移除貼上內容中的不可見 Unicode（零寬字元等），提交時執行（FR-201-07，與 CC 一致）。
pub fn strip_zero_width(text: &str) -> String {
    text.chars().filter(|c| !is_zero_width(*c)).collect()
}

/// 零寬／不可見格式字元（U+200B‒U+200D 零寬空間／非連字／連字、U+FEFF BOM、U+2060‒U+206F 格式字元）。
fn is_zero_width(c: char) -> bool {
    matches!(c,
        '\u{200B}'..='\u{200D}'
        | '\u{FEFF}'
        | '\u{2060}'..='\u{2063}'
        | '\u{206A}'..='\u{206F}'
    )
}

/// 內容定址雜湊（sha256 hex）。
fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// 將一次貼上內容決定為「折疊為佔位符」或「保留原文」，回傳輸入框中應顯示的文字。
/// `id`：此次貼上的編號（[`next_paste_n`] 或攜帶的標記）。保留原文時不存入快取。
pub fn fold_paste(state: &mut PasteState, id: usize, text: &str) -> String {
    if is_oversized(text) {
        let lines = text.lines().count();
        state.store(id, text);
        placeholder(id, lines)
    } else {
        text.to_string()
    }
}

#[cfg(test)]
mod tests;
