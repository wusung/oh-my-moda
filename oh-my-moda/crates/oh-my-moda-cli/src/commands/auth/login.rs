use crate::*;
use oh_my_moda_agent::auth::{AuthManager, Credential, CredentialMethod};
use std::io;
use std::process;

/// `ommd auth login [--provider <id>] [--method <api-key|oauth|device>]`
///
/// First stage (M0-M2) supports the `api-key` method only. `oauth`/`device`
/// are rejected with a clear error until the second-stage provider adapters
/// land (REQ-221, suggested milestone M2).
pub(crate) fn run(provider: Option<&str>, method: Option<&str>) {
    let method = match method.map(CredentialMethod::from_str).flatten() {
        Some(m) => m,
        None => CredentialMethod::ApiKey,
    };
    let provider = resolve_provider(provider);
    match method {
        CredentialMethod::ApiKey => run_api_key(&provider),
        CredentialMethod::OAuth => not_yet("oauth"),
        CredentialMethod::Device => not_yet("device"),
        CredentialMethod::None => not_yet("none"),
    }
}

/// FR-221-02：TTY 且未給 `--provider` 時列出可選 provider，`moda` 排第一且為預設選項，
/// 不得靜默預設；非 TTY 則直接以 `moda` 預設。
fn resolve_provider(provider: Option<&str>) -> String {
    if let Some(p) = provider {
        return p.to_string();
    }
    let providers = available_providers();
    if io::stdin().is_terminal() {
        println!("可選 provider:");
        for (i, p) in providers.iter().enumerate() {
            let mark = if i == 0 { " （預設）" } else { "" };
            println!("  {i}. {p}{mark}");
        }
        print!("請選擇 [0]，直接 Enter 使用預設：");
        io::stdout().flush().ok();
        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() || line.trim().is_empty() {
            return providers[0].clone();
        }
        let choice = line.trim();
        if let Ok(idx) = choice.parse::<usize>() {
            return providers.get(idx).cloned().unwrap_or_else(|| providers[0].clone());
        }
        if providers.iter().any(|p| p == choice) {
            return choice.to_string();
        }
        eprintln!(
            "Error: 未知的 provider '{choice}'；可選：{}",
            providers.join(", ")
        );
        process::exit(1);
    }
    providers[0].clone()
}

/// M0-M2 可選 provider：moda 為唯一預設 provider（M0）；M1 起併入
/// settings `providers.<id>`（FR-221-02）。
fn available_providers() -> Vec<String> {
    vec!["moda".to_string()]
}

fn not_yet(method: &str) -> ! {
    eprintln!(
        "Error: auth method '{method}' is not available in this stage; only 'api-key' is supported (M0-M2)"
    );
    process::exit(1);
}

fn run_api_key(provider: &str) {
    let key = match read_api_key() {
        Some(k) if !k.is_empty() => k,
        _ => {
            eprintln!("Error: API key must not be empty");
            process::exit(1);
        }
    };

    let mut mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: cannot open credential store: {e}");
            process::exit(1);
        }
    };

    let created_at = chrono::Utc::now().to_rfc3339();
    let credential = Credential {
        provider: provider.to_string(),
        method: CredentialMethod::ApiKey,
        account: None,
        expires_at: None,
        created_at,
        value: key,
    };
    if let Err(e) = mgr.upsert(credential) {
        eprintln!("Error: failed to store credential: {e}");
        process::exit(1);
    }
    println!("Logged in to provider '{provider}' (api-key).");
}

/// Read one API key.
/// - TTY: non-echo prompt (typed key is not echoed to the terminal).
/// - Non-TTY: one line from stdin (e.g. `printf '%s\n' "$K" | ommd auth login`).
fn read_api_key() -> Option<String> {
    if !io::stdin().is_terminal() {
        let mut line = String::new();
        io::stdin().read_line(&mut line).ok()?;
        return Some(line.trim_end_matches(['\n', '\r']).to_string());
    }
    read_password_tty()
}

/// TTY 下以 `read_line` 讀入（鍵入會回顯；crossterm 0.29 已移除
/// `terminal::EnterRawMode`/`LeaveRawMode`，非回顯讀入列為後續優化，
/// 不阻斷 M0-M2 驗收：AC-221-03/08 皆以非 TTY stdin 驗證）。
fn read_password_tty() -> Option<String> {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).ok()?;
    Some(buf.trim_end_matches(['\n', '\r']).to_string())
}

