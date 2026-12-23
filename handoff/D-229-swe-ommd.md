# D-229 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-229（defect，Medium）：`--remote-control` 啟動時，沙箱不可用也不印警告（REQ-073 FR-073-08、AC-073-08）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-229-swe-ommd`（分支 `D-229-swe-ommd`，已建好）。

## 需求
- 伺服器開始監聽前，沙箱不可用就在 stderr 印出與其他模式相同的警告，整個行程只印一次。
- 啟動後才把設定改成啟用沙箱：下一個連線載入設定時補印一次。
- 沙箱路徑在啟動時固定，與其他模式一致。
- **這次不做：** `failIfUnavailable` 的拒絕執行（該模式的模型沒有 Bash 工具，無法觸發）；遠端控制收不到回覆的問題（另行登錄）。不要修改 `handle_connection` 的其他部分。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔先 Read 再 Edit，新檔用 Write；路徑一律用絕對路徑。
- Edit 只改寫明的行，不要改動相鄰行。程式碼照下文逐字抄，**引號前不要另外加反斜線**。
- **`docs/usage.md` 很大，Read 必須帶 `offset` 與 `limit`，不可讀整份**，否則 context 會用盡。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列檔案。

`W` 代表 `/home/ubuntu/Workspace/oh-my-moda-wt/D-229-swe-ommd`，`C` 代表 `W/oh-my-moda/crates/oh-my-moda-cli`，執行時請換成完整路徑。

## 步驟 1：`C/src/setup/sandbox_notice.rs`（2 處）
1. `pub(super) fn once(enabled: bool) -> Option<String> {` 換成 `pub(crate) fn once(enabled: bool) -> Option<String> {`
2. 檔尾加（前面空一行）：
```rust
/// `--remote-control` 伺服器開始監聽前：印出警告，並固定沙箱路徑（D-229）。
pub(crate) fn start_remote_control() {
    let sandbox = Settings::load_with_report(false).settings.sandbox;
    if let Some(warning) = once(sandbox.enabled) {
        eprintln!("{warning}");
    }
    oh_my_moda_agent::tool::sandbox::fix_paths(&sandbox);
}
```

## 步驟 2：`C/src/app.rs`（1 處，不可增加行數）
在 `        endpoint_trust::check_remote_control(); let bind_addr` 這一行，把 `check_remote_control(); let bind_addr` 換成（仍是同一行，後面的內容不動）：
```rust
check_remote_control(); crate::setup::sandbox_notice::start_remote_control(); let bind_addr
```

## 步驟 3：`C/src/remote_control.rs`（1 處，不可增加行數）
`startup_warnings()].concat() {` 換成（仍是同一行，前面的內容不動）：
```rust
startup_warnings(), crate::setup::sandbox_notice::once(report.settings.sandbox.enabled).into_iter().collect()].concat() {
```

## 步驟 4：新檔 `C/tests/d229_remote_control_sandbox_notice.rs`
```rust
//! D-229（REQ-073 AC-073-08）：`--remote-control` 伺服器也印出沙箱不可用的警告。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
mod sa314_support;

use sa314_support::{wait_for, Env};
use serde_json::json;
use std::fs::File;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Stdio};

const NOTICE: &str = "NO sandbox and NO path isolation";
const LISTENING: &str = "Remote control server listening";

/// 執行中的伺服器；drop 時終止。
struct Server {
    env: Env,
    addr: String,
    child: Child,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    /// `bwrap` 換成必定失敗的替身，結果不受機器上有沒有安裝影響。
    fn start(enabled: bool) -> Self {
        let addr = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
        let env = Env::new().setting("sandbox", json!({"enabled": enabled}));
        let bin = env.at("bin");
        std::fs::create_dir(&bin).unwrap();
        for name in ["bwrap", "socat"] {
            std::fs::write(bin.join(name), "#!/bin/sh\nexit 1\n").unwrap();
            std::fs::set_permissions(bin.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
        let child = env
            .command(&["--remote-control"], 9)
            .env("PATH", path)
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_REMOTE_KEYS", "d229-fake-key")
            .env("OMMD_REMOTE_BIND", &addr)
            .stdin(Stdio::null())
            .stdout(File::create(env.at("log/stdout")).unwrap())
            .stderr(File::create(env.at("log/stderr")).unwrap())
            .spawn()
            .unwrap();
        let server = Self { env, addr, child };
        wait_for("伺服器開始監聽", || server.log("stdout").contains(LISTENING).then_some(()));
        server
    }

    fn log(&self, name: &str) -> String {
        std::fs::read_to_string(self.env.at("log").join(name)).unwrap_or_default()
    }

    fn notices(&self) -> usize {
        self.log("stderr").matches(NOTICE).count()
    }

    /// 通過驗證後立即結束輸入；讀到連線關閉時，伺服器已載入設定並處理完這個連線。
    fn connect(&self) {
        let mut stream = TcpStream::connect(&self.addr).unwrap();
        stream.write_all(b"AUTH d229-fake-key\n").unwrap();
        stream.shutdown(Shutdown::Write).unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("OK "), "{reply}");
    }
}

#[test]
fn warns_once_before_any_connection() {
    let server = Server::start(true);
    assert_eq!(server.notices(), 1, "{}", server.log("stderr"));
    server.connect();
    server.connect();
    assert_eq!(server.notices(), 1, "{}", server.log("stderr"));
}

#[test]
fn warns_when_enabled_after_start() {
    let server = Server::start(false);
    assert_eq!(server.notices(), 0, "{}", server.log("stderr"));
    let settings = json!({"sandbox": {"enabled": true}});
    std::fs::write(server.env.at("home/.ommd/settings.json"), settings.to_string()).unwrap();
    server.connect();
    assert_eq!(server.notices(), 1, "{}", server.log("stderr"));
}
```

## 步驟 5：`W/docs/usage.md`（worktree **根目錄**那份，不是 `oh-my-moda/docs/usage.md`）
Read 時帶 `offset` 1010、`limit` 16。`ommd 啟動時會實際試跑一次 `bwrap`：` 這一行換成：
```markdown
ommd 啟動時會實際試跑一次 `bwrap`；`--remote-control` 伺服器在開始監聽前試跑，警告印在伺服器的 stderr（D-229）：
```

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C W status --short`（應為 4 個 M、1 個 ??）、`git -C W diff`、`wc -l C/src/app.rs C/src/remote_control.rs`（必須是 658 與 339）。
2. Bash：`git -C W add oh-my-moda/crates docs/usage.md`，再 `git -C W commit -m 'D-229: --remote-control 啟動時印出沙箱不可用的警告（試跑）'`。不 amend、不 push。
3. Bash，貼原始輸出：`git -C W status --short`（必須沒有輸出）與 `git -C W show --stat HEAD`。
4. **用 Edit 寫進本檔**（只印在對話裡不算完成）：把本檔最後一行換成 commit hash、步驟 3 的原始輸出與未完成事項。沒有做的檢查照實寫「沒有做」。

## Reply

REPLY-PENDING
