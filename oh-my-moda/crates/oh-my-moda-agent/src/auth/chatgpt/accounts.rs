//! ChatGPT 帳號與主機識別的保存（REQ-324 FR-324-06、FR-324-13）。
//!
//! 存在 `~/.ommd/chatgpt/accounts.json`（鎖檔與暫存檔在同一目錄，沙盒隱藏整個目錄），**不放進 `.credentials.json`**：舊版 ommd 改寫
//! `.credentials.json` 時會丟掉不認得的欄位，`auth login` 以整份重寫也會蓋掉
//! 其他程序剛更新的 refresh token。每組 client ID 與身分各一筆，同一電子郵件
//! 可有多筆，不合併、不覆蓋。

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::fmt;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::fd::AsRawFd as _;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

pub(crate) const SUBDIR: &str = "chatgpt";
pub(crate) const FILE_NAME: &str = "accounts.json";
const LOCK_FILE_NAME: &str = "accounts.lock";
const TEMP_PREFIX: &str = ".tmp-";
/// `tempfile` 在前綴後附加的隨機英數字元數。
const TEMP_RANDOM_LEN: usize = 6;
const FILE_MODE: u32 = 0o600;
const DIR_MODE: u32 = 0o700;
const FORMAT_VERSION: u32 = 1;

/// 權杖內容（access／refresh／id token 皆為秘密，`Debug` 不印實值）。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    pub id_token: String,
    pub scopes: Vec<String>,
    pub expires_at: i64,
    pub earliest_refresh_at: Option<i64>,
}

/// 一組帳號：client ID 與身分（subject），可選電子郵件與權杖。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub client_id: String,
    pub subject: String,
    pub email: Option<String>,
    pub tokens: Option<Tokens>,
}

/// 本機儲存：`dir/accounts.json`，同一目錄內用 `accounts.lock` 做跨行程獨占。
#[derive(Clone)]
pub struct Store {
    dir: PathBuf,
}

/// 讀回的儲存內容。
pub struct Saved {
    version: u32,
    host_id: Option<String>,
    active: Option<(String, String)>,
    accounts: Vec<Account>,
    notice_shown: bool,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct SavedFile {
    version: u32,
    host_id: Option<String>,
    active: Option<(String, String)>,
    accounts: Vec<Account>,
    /// 訂閱額度與資料去向的說明是否已顯示過；登出不清除。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    notice_shown: bool,
}

impl Store {
    /// 開啟 `dir/chatgpt` 下的儲存；正式使用時 `dir` 為 `~/.ommd`。
    pub fn at(dir: &Path) -> Self {
        Self { dir: dir.join(SUBDIR) }
    }

    /// 讀取儲存；檔案不存在回傳空的 `Saved`。內容不是有效 JSON 或版本
    /// 不是 1 回錯誤，**不可**當成空檔而覆寫。
    pub fn load(&self) -> Result<Saved> {
        let path = self.file_path();
        let data = match fs::read_to_string(&path) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Saved::new()),
            Err(e) => return Err(e.into()),
        };
        // serde_json 的錯誤文字可能含檔案內容（token），只留位置。
        let file: SavedFile = serde_json::from_str(&data).map_err(|e| {
            anyhow::anyhow!("ChatGPT account store {:?} is not valid (line {}, column {})", path.display(), e.line(), e.column())
        })?;
        if file.version != FORMAT_VERSION {
            anyhow::bail!("ChatGPT account store 版本不支援：{}", file.version);
        }
        Ok(Saved {
            version: file.version,
            host_id: file.host_id,
            active: file.active,
            accounts: file.accounts,
            notice_shown: file.notice_shown,
        })
    }

    /// 對 `accounts.lock` 取得獨占 `flock`、重新讀檔、執行 `change`，成功才
    /// 以同目錄暫存檔＋改名寫回。`change` 回錯誤時檔案逐位元不變。
    pub fn update<T>(&self, change: impl FnOnce(&mut Saved) -> Result<T>) -> Result<T> {
        self.ensure_dir()?;
        #[cfg(unix)]
        {
            let lock = self.lock_file()?;
            flock_exclusive(&lock)?;
            // 取得鎖後重新讀：另一行程可能已經寫入。
            let mut saved = self.load()?;
            let result = change(&mut saved)?;
            self.save(&saved)?;
            // 鎖隨 `lock` 離開作用域時釋放。
            drop(lock);
            Ok(result)
        }
        #[cfg(not(unix))]
        {
            let mut saved = self.load()?;
            let result = change(&mut saved)?;
            self.save(&saved)?;
            Ok(result)
        }
    }

    /// 第一次呼叫回傳 `true` 並記下，之後一律 `false`。登入成功時用來決定要不要顯示說明（FR-324-11）。
    pub fn take_notice(&self) -> Result<bool> {
        self.update(|saved| Ok(!std::mem::replace(&mut saved.notice_shown, true)))
    }

    /// 主機識別：已有就回傳；沒有就在 `update` 內產生 `urn:uuid:<UUIDv4>` 並保存，
    /// 不可由主機名稱、machine-id 或帳號推算。
    pub fn host_id(&self) -> Result<String> {
        self.update(|saved| {
            if let Some(id) = &saved.host_id {
                return Ok(id.clone());
            }
            let id = format!("urn:uuid:{}", uuid::Uuid::new_v4());
            saved.host_id = Some(id.clone());
            Ok(id)
        })
    }

    /// 儲存目錄；更新與登出的鎖放在同一處。
    pub(super) fn dir(&self) -> &Path {
        &self.dir
    }

    fn file_path(&self) -> PathBuf {
        self.dir.join(FILE_NAME)
    }

    fn lock_path(&self) -> PathBuf {
        self.dir.join(LOCK_FILE_NAME)
    }

    /// 建立目錄（0700）。目錄是符號連結時拒絕：沙盒隱藏的是這個路徑，不是連結的目標。
    pub(crate) fn ensure_dir(&self) -> Result<()> {
        if fs::symlink_metadata(&self.dir).is_ok_and(|m| m.file_type().is_symlink()) {
            anyhow::bail!("ChatGPT account directory {:?} is a symbolic link; not writing to it", self.dir.display());
        }
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, DIR_MODE);
        builder
            .create(&self.dir)
            .with_context(|| format!("create directory {:?}", self.dir.display()))?;
        #[cfg(unix)]
        {
            let meta = fs::metadata(&self.dir)?;
            let mode = meta.permissions().mode() & 0o777;
            if mode != DIR_MODE {
                fs::set_permissions(&self.dir, fs::Permissions::from_mode(DIR_MODE))?;
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    fn lock_file(&self) -> Result<fs::File> {
        let path = self.lock_path();
        let exists = path.is_file();
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .with_context(|| format!("open ChatGPT lock file {:?}", path.display()))?;
        if !exists {
            fs::set_permissions(&path, fs::Permissions::from_mode(FILE_MODE))?;
        }
        Ok(file)
    }

    /// 刪除先前行程被中斷時留下、含 token 的暫存檔。呼叫端須持有 `accounts.lock`。
    #[cfg(unix)]
    fn remove_stale_temps(&self) -> Result<()> {
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let random = name.to_str().and_then(|n| n.strip_prefix(TEMP_PREFIX));
            let ours = random.is_some_and(|r| r.len() == TEMP_RANDOM_LEN && r.bytes().all(|b| b.is_ascii_alphanumeric()));
            if ours && entry.file_type()?.is_file() {
                fs::remove_file(entry.path())
                    .with_context(|| format!("remove stale file {:?}", entry.path().display()))?;
            }
        }
        Ok(())
    }

    /// 原子寫回：同目錄暫存檔（0600）＋改名。
    fn save(&self, saved: &Saved) -> Result<()> {
        self.ensure_dir()?;
        // 非 Unix 沒有跨行程鎖，可能刪掉另一個行程正在寫的檔案，所以不清除。
        #[cfg(unix)]
        self.remove_stale_temps()?;
        let mut temp =
            tempfile::Builder::new().prefix(TEMP_PREFIX).rand_bytes(TEMP_RANDOM_LEN).tempfile_in(&self.dir)?;
        let file = SavedFile {
            version: saved.version,
            host_id: saved.host_id.clone(),
            active: saved.active.clone(),
            accounts: saved.accounts.clone(),
            notice_shown: saved.notice_shown,
        };
        serde_json::to_writer_pretty(&mut temp, &file)?;
        #[cfg(unix)]
        temp.as_file_mut().set_permissions(fs::Permissions::from_mode(FILE_MODE))?;
        temp.persist(self.file_path())
            .map_err(|e| anyhow::anyhow!("persist ChatGPT account store: {e}"))?;
        Ok(())
    }
}

#[cfg(unix)]
fn flock_exclusive(file: &fs::File) -> Result<()> {
    loop {
        // SAFETY: fd 在 `file` 存活期間有效。
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0 {
            return Ok(());
        }
        let e = std::io::Error::last_os_error();
        if e.kind() != std::io::ErrorKind::Interrupted {
            return Err(e.into());
        }
    }
}

impl Saved {
    pub(crate) fn new() -> Self {
        Saved {
            version: FORMAT_VERSION,
            host_id: None,
            active: None,
            accounts: Vec::new(),
            notice_shown: false,
        }
    }

    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    pub fn active(&self) -> Option<&Account> {
        let Some((client_id, subject)) = &self.active else { return None };
        self.accounts
            .iter()
            .find(|a| &a.client_id == client_id && &a.subject == subject)
    }

    /// 同一組 (client_id, subject) 取代，否則附加；並設為使用中。
    pub fn sign_in(&mut self, account: Account) {
        let key = (account.client_id.clone(), account.subject.clone());
        if let Some(pos) = self
            .accounts
            .iter()
            .position(|a| a.client_id == key.0 && a.subject == key.1)
        {
            self.accounts[pos] = account;
        } else {
            self.accounts.push(account);
        }
        self.active = Some(key);
    }

    /// 記住身分供下次登入沿用 client ID：沒有同一組時才附加，不改變使用中的帳號。
    pub fn remember(&mut self, account: Account) {
        if self
            .accounts
            .iter()
            .any(|a| a.client_id == account.client_id && a.subject == account.subject)
        {
            return;
        }
        self.accounts.push(account);
    }

    /// 這組帳號目前的 refresh token 仍是 `sent` 時才換成 `tokens`（`None` 為清除）。
    /// 等待伺服器期間可能已登出或重新登入，那時不可覆寫。回傳處理後的帳號。
    pub(super) fn replace_tokens(&mut self, client_id: &str, subject: &str, sent: &str, tokens: Option<Tokens>) -> Option<&Account> {
        let account = self.accounts.iter_mut().find(|a| a.client_id == client_id && a.subject == subject)?;
        if account.tokens.as_ref().is_some_and(|t| t.refresh_token == sent) {
            account.tokens = tokens;
        }
        Some(account)
    }

    /// 只清 token，保留 client_id 與身分；找不到該帳號回傳 false。
    pub fn clear_tokens(&mut self, client_id: &str, subject: &str) -> bool {
        if let Some(account) = self
            .accounts
            .iter_mut()
            .find(|a| a.client_id == client_id && a.subject == subject)
        {
            account.tokens = None;
            true
        } else {
            false
        }
    }

    /// 切換使用中的帳號；不存在或沒有 token 時不變並回 `false`。
    pub fn activate(&mut self, client_id: &str, subject: &str) -> bool {
        let usable = self
            .accounts
            .iter()
            .any(|a| a.client_id == client_id && a.subject == subject && a.tokens.is_some());
        if usable {
            self.active = Some((client_id.to_string(), subject.to_string()));
        }
        usable
    }
}

// Tokens、Account 含 access_token／refresh_token／id_token，Debug 必須不印出實值。
impl fmt::Debug for Tokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tokens")
            .field("access_token", &"<secret>")
            .field("refresh_token", &"<secret>")
            .field("id_token", &"<secret>")
            .field("scopes", &self.scopes)
            .field("expires_at", &self.expires_at)
            .field("earliest_refresh_at", &self.earliest_refresh_at)
            .finish()
    }
}

impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account")
            .field("client_id", &self.client_id)
            .field("subject", &self.subject)
            .field("email", &self.email)
            .field("tokens", &self.tokens.as_ref().map(|_| "<secret>"))
            .finish()
    }
}

#[cfg(test)]
mod tests;
