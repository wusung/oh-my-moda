# D-260（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-260（defect，Low，測試缺陷）：6 處測試先綁定 `:0` 再釋放，之後假設該埠沒有人使用。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd`（分支 `D-260-swe-ommd`，已建好）。

## 需求
- 期待連線被拒的 4 處改用埠 1。
- 交給 ommd 監聽的 2 處改用本測試行程專用的 loopback 位址，由新檔 `tests/common/loopback.rs` 提供。
- 只改測試，不改產品碼；斷言不變。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 7 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/common/loopback.rs`
```
//! D-260：交給 ommd 監聽的本機位址，不必先綁定再釋放。

/// 本測試行程專用的 loopback 位址，由行程編號決定；同一行程內以不同的 `n` 區分。
/// 其他測試只使用 `127.0.0.1`，而且埠 15000 起的範圍不會由 `:0` 配到，因此不會相撞。
pub fn own_address(n: u16) -> String {
    let [_, a, b, c] = std::process::id().to_be_bytes();
    format!("127.{}.{b}.{c}:{}", 64 + a % 64, 15000 + n)
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd/oh-my-moda/crates/oh-my-moda-hooks/src/http/tests.rs`（1 處，用 Edit）

1. 舊：
```
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
```
新：
```
    // 埠 1 沒有程式監聽，也不會由 `:0` 配給並行的測試（D-260）。
    let closed = 1;
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/remote_control_client.rs`（1 處，用 Edit）

1. 舊：
```
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
```
新：
```
    // 埠 1 沒有程式監聽，也不會由 `:0` 配給並行的測試（D-260）。
    let port = 1;
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d123_update.rs`（1 處，用 Edit）

1. 舊：
```
    // 取得一個沒有人監聽的埠。
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
```
新：
```
    // 埠 1 沒有程式監聽，也不會由 `:0` 配給並行的測試（D-260）。
    let port = 1;
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d216_mode_row_api_error.rs`（1 處，用 Edit）

1. 舊：
```
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
```
新：
```
    // 埠 1 沒有程式監聽，也不會由 `:0` 配給並行的測試（D-260）。
    let port = 1;
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d242_key_endpoint/request_paths.rs`（3 處，用 Edit）

1. 舊：
```
use std::net::{TcpListener, TcpStream};
```
新：
```
use std::net::TcpStream;
```

2. 舊：
```
use crate::support::{count,
```
新：
```
#[path = "../common/loopback.rs"]
mod loopback;

use crate::support::{count,
```

3. 舊：
```
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let bind = format!("127.0.0.1:{port}");
```
新：
```
        let bind = loopback::own_address(with_moda.into());
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/session_name.rs`（5 處，用 Edit）

1. 舊：
```
use std::net::{TcpListener, TcpStream};
```
新：
```
use std::net::TcpStream;
```

2. 舊：
```
use std::io::{BufRead, BufReader, Read, Write};
```
新：
```
#[path = "common/loopback.rs"]
mod loopback;

use std::io::{BufRead, BufReader, Read, Write};
```

3. 舊：
```
    // Reserve an ephemeral port, then release it for the server to bind.
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("bind ephemeral port")
        .local_addr()
        .expect("local addr")
        .port();
```
新：
```
    let bind = loopback::own_address(0);
```

4. 舊：
```
.env("OMMD_REMOTE_BIND", format!("127.0.0.1:{port}"))
```
新：
```
.env("OMMD_REMOTE_BIND", &bind)
```

5. 舊：
```
TcpStream::connect(("127.0.0.1", port))?
```
新：
```
TcpStream::connect(&bind)?
```

## 步驟 8：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd status --short`（應為 6 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd commit -m 'D-260: 測試不再先釋放埠再假設沒有人使用（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-260-swe-ommd show --stat HEAD`（應為 7 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-260-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
127d24321e1926f2c283e8cb197d9d8cf1e625ef
git status --short：無輸出（工作乾淨）。
git show --stat HEAD：7 個檔（loopback.rs 新檔，d123_update.rs、d216_mode_row_api_error.rs、d242_key_endpoint/request_paths.rs、remote_control_client.rs、session_name.rs、http/tests.rs 修改）。
未跑測試。
