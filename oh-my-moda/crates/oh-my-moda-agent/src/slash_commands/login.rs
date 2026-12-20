//! REQ-221 AC-221-09：互動 `/login [provider]`（對應 Claude Code `/login`）。
//!
//! 列出可選 provider（`moda` 排第一、Enter 預設）→ 不回顯讀入 API 金鑰 → 寫入憑證庫
//! `~/.ommd/.credentials.json`。模型每次請求重新解析金鑰，故同一 session 立即生效。
//! 金鑰不出現在輸入列、歷史或任何輸出（NFR-221-01）。

use crate::auth::{AuthManager, Credential, CredentialMethod, DEFAULT_AUTH_PROVIDER};
use std::io::{self, BufRead, IsTerminal, Write};

/// 第一階段可登入的 provider（`moda` 排第一且為預設）。
pub const PROVIDERS: &[&str] = &[DEFAULT_AUTH_PROVIDER];

/// `/login` 進入點：從終端機讀取選擇與金鑰，寫入憑證庫。
pub fn handle(parts: &[&str]) -> String {
    let stdin = io::stdin();
    let hide = stdin.is_terminal();
    let mut input = stdin.lock();
    let mut out = io::stdout();
    run(parts.get(1).copied(), &mut input, hide, &mut out, |c| {
        AuthManager::new()?.upsert(c)
    })
}

/// 可測試核心：`input` 提供選擇與金鑰，`save` 寫入憑證（測試注入，不碰真實檔案）。
pub fn run(
    provider_arg: Option<&str>,
    input: &mut dyn BufRead,
    hide: bool,
    out: &mut dyn Write,
    save: impl FnOnce(Credential) -> anyhow::Result<()>,
) -> String {
    let provider = match provider_arg {
        Some(p) if PROVIDERS.contains(&p) => p.to_string(),
        Some(p) => return format!("登入取消：未知的提供者 '{p}'（可用：{}）", PROVIDERS.join(", ")),
        None => {
            let _ = writeln!(out, "可用的登入提供者：");
            for (i, p) in PROVIDERS.iter().enumerate() {
                let mark = if *p == DEFAULT_AUTH_PROVIDER { "（預設）" } else { "" };
                let _ = writeln!(out, "  {}. {p}{mark}", i + 1);
            }
            let _ = write!(out, "選擇提供者 [1]: ");
            let _ = out.flush();
            match parse_selection(&read_line(input, false)) {
                Some(p) => p.to_string(),
                None => return "登入取消：無效的提供者選擇，未儲存任何憑證".to_string(),
            }
        }
    };
    let _ = write!(out, "貼上 {provider} 的 API 金鑰（輸入不會顯示，Enter 送出）：");
    let _ = out.flush();
    let key = read_line(input, hide);
    if hide {
        let _ = writeln!(out);
    }
    if key.is_empty() {
        return "登入取消：未輸入 API 金鑰，未儲存任何憑證".to_string();
    }
    let credential = Credential {
        provider: provider.clone(),
        method: CredentialMethod::ApiKey,
        account: None,
        expires_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
        value: key,
    };
    match save(credential) {
        Ok(()) => format!("已登入提供者 '{provider}'（方式：api-key）；本 session 之後的請求立即使用此憑證"),
        Err(e) => format!("登入失敗：儲存憑證失敗：{e}"),
    }
}

/// 空白＝預設；數字＝清單序號；或直接輸入 provider id。
pub fn parse_selection(input: &str) -> Option<&'static str> {
    let t = input.trim();
    if t.is_empty() {
        return Some(DEFAULT_AUTH_PROVIDER);
    }
    if let Ok(n) = t.parse::<usize>() {
        return n.checked_sub(1).and_then(|i| PROVIDERS.get(i)).copied();
    }
    PROVIDERS.iter().find(|p| **p == t).copied()
}

/// 讀一行（去除換行）；`hide` 時在 TTY 關閉回顯。
fn read_line(input: &mut dyn BufRead, hide: bool) -> String {
    let mut buf = String::new();
    let mut read = |buf: &mut String| input.read_line(buf).map(|_| ()).unwrap_or(());
    if hide {
        with_echo_disabled(|| read(&mut buf));
    } else {
        read(&mut buf);
    }
    buf.trim_end_matches(['\n', '\r']).to_string()
}

#[cfg(unix)]
fn with_echo_disabled(f: impl FnOnce()) {
    // SAFETY: termios 為純資料結構；tcgetattr／tcsetattr 只讀寫該結構與 fd 屬性。
    unsafe {
        let mut old: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(libc::STDIN_FILENO, &mut old) != 0 {
            return f();
        }
        let mut new = old;
        new.c_lflag &= !libc::ECHO;
        libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &new);
        f();
        libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &old);
    }
}

#[cfg(not(unix))]
fn with_echo_disabled(f: impl FnOnce()) {
    f()
}

#[cfg(test)]
mod tests;
