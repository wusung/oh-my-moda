# D-228 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-228（defect，Medium，安全）：`EnterWorktree` 只比對路徑文字，`.claude/worktrees/` 內的符號連結可把工作目錄切到專案外。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd`（分支 `D-228-swe-ommd`，已建好）。

## 需求（REQ-189 FR-189-16、AC-189-13）
- `path` 與 `.claude/worktrees/` 都先解析符號連結，再判斷是否位於其中。
- 連結指向該目錄外：視為外部 worktree，互動時詢問，`-p` 一律拒絕，工作目錄不變。
- 檢查與進入使用同一個解析後的路徑。`.claude/worktrees/` 內真實的 worktree 照常進入。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔先 Read 再 Edit，新檔用 Write；路徑一律用絕對路徑。
- Edit 只改寫明的行，不要改動相鄰行。程式碼照下文逐字抄，引號前不要另外加反斜線。
- **`docs/usage.md` 很大，Read 必須帶 `offset` 與 `limit`，不可讀整份**，否則 context 會用盡。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 4 個檔案，另加 1 個新檔。

## 步驟 1：`/home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs`（2 處）
1. 第 49～71 行（從 `/// 判斷路徑是否位於` 那行到該函式結尾的 `    }`）整個換成：
```rust
    /// 判斷路徑是否位於 `.claude/worktrees/` 目錄內；`path` 須已解析符號連結（FR-189-16）。
    fn is_inside_worktrees_dir(&self, path: &Path) -> bool {
        let root = env::current_dir().and_then(|cwd| fs::canonicalize(cwd.join(Self::WORKTREES_DIR)));
        root.is_ok_and(|root| path.starts_with(root))
    }
```
2. `            let abs_path = self.resolve_path(&p)?;` 的下一行加：
```rust
            // FR-189-16：檢查與進入都用解析符號連結後的路徑；不存在的路徑由下一步回報錯誤
            let abs_path = fs::canonicalize(&abs_path).unwrap_or(abs_path);
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d114_support/stub.rs`（2 處）
1. `pub const ENTER_WORKTREE: &str = "D114-ENTER-WORKTREE";` 的下一行加：
```rust
/// 提示含「此字串＋路徑＋`;`」時，stub 要求以 `EnterWorktreeTool` 進入該路徑。
pub const ENTER_PATH: &str = "D228-ENTER-PATH=";
```
2. `        Some(("EnterWorktreeTool", serde_json::json!({"name": "x"})))` 的下一行加：
```rust
    } else if let Some((path, _)) = request.split_once(ENTER_PATH).and_then(|(_, rest)| rest.split_once(';')) {
        Some(("EnterWorktreeTool", serde_json::json!({"path": path})))
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d114_support/mod.rs`（1 處）
`pub use stub::{ENTER_WORKTREE, RUN_MKDIR, SLOW};` 換成：
```rust
pub use stub::{ENTER_PATH, ENTER_WORKTREE, RUN_MKDIR, SLOW};
```

## 步驟 4：新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d228_worktree_symlink.rs`
```rust
//! D-228（REQ-189 FR-189-16、AC-189-13）：`EnterWorktree` 以解析符號連結後的路徑判斷是否在 `.claude/worktrees/` 內。
#![cfg(unix)]

mod d114_support;

use d114_support::{Sandbox, ENTER_PATH};
use std::os::unix::fs::symlink;

const REFUSED: &str = "Entering worktree outside .claude/worktrees/ not allowed";
const ENTERED: &str = "Switched to existing worktree";

/// `proj` 內有真實的 worktree `legit`；專案外有 worktree `outside`，`evil` 是指向它的連結。
fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    sb.repo("proj");
    sb.trust(&["proj"]);
    sb.git("proj", &["worktree", "add", "-q", "-b", "legit", ".claude/worktrees/legit"]);
    sb.git("proj", &["worktree", "add", "-q", "-b", "outside", "../outside"]);
    symlink(sb.path("outside"), sb.path("proj/.claude/worktrees/evil")).unwrap();
    sb
}

/// 以 `-p` 進入 `path`；回傳輸出與記錄下來的目前 worktree。
fn enter(sb: &Sandbox, path: &str) -> (String, Option<String>) {
    let prompt = format!("{ENTER_PATH}{path};");
    let run = sb.run(&["-p", &prompt, "--permission-mode", "bypassPermissions", "--output-format", "stream-json"]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    let state = std::fs::read_to_string(sb.path("proj/.claude/worktrees/.enter_worktree_state.json")).ok();
    let state = state.map(|text| serde_json::from_str::<serde_json::Value>(&text).unwrap());
    (run.stdout, state.map(|state| state["current_worktree"].as_str().unwrap().to_string()))
}

#[track_caller]
fn assert_refused(sb: &Sandbox, path: &str) {
    let (stdout, current) = enter(sb, path);
    assert!(stdout.contains(REFUSED) && !stdout.contains(ENTERED), "{path}：{stdout}");
    assert_eq!(current, None, "{path}");
}

#[test]
fn link_to_an_outside_worktree_is_refused() {
    let sb = sandbox();
    assert_refused(&sb, ".claude/worktrees/evil");
    assert_refused(&sb, sb.path("proj/.claude/worktrees/evil").to_str().unwrap());
    // 對照：直接寫外部 worktree 的路徑也一樣拒絕。
    assert_refused(&sb, sb.path("outside").to_str().unwrap());
}

#[test]
fn real_worktree_is_entered() {
    let sb = sandbox();
    let (stdout, current) = enter(&sb, ".claude/worktrees/legit");
    assert!(stdout.contains(ENTERED) && !stdout.contains(REFUSED), "{stdout}");
    assert_eq!(current.as_deref(), sb.path("proj/.claude/worktrees/legit").to_str());
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd/docs/usage.md`
Read 帶 `offset` 1605、`limit` 12。在 `已知限制（v0.10.0 以前（含））：設定檔沒有 `worktree` 區段時` 那一行之後、`（對應 SA-213）` 之前，加一段（前後各留一個空行）：
```
v0.11.0 起（尚未出版），`EnterWorktree` 的 `path` 會先解析符號連結再判斷位置（D-228）。`.claude/worktrees/` 內的連結若指向該目錄外，視為外部 worktree：互動時先詢問，`-p` 一律拒絕。v0.10.0 以前（含）只比對路徑文字，這類連結可把工作目錄切到專案外。
```

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd diff`。應為 4 個檔（新檔不在內）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd add oh-my-moda/crates docs/usage.md`，再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd commit -m 'D-228: EnterWorktree 以解析符號連結後的路徑判斷位置（試跑）'`。
3. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-ommd show --stat HEAD`（應為 5 個檔）。
4. 用 Edit 把本檔最後一行換成 commit hash、步驟 3 的原始輸出，以及沒有做的事（未跑測試）。只印在對話裡不算完成。

## Reply
（OMMD-WATCH 代填：ommd 兩次都沒有寫入，第二次沒呼叫 Edit 卻回報已寫入。）
commit：e6802bf710637fb270e3317cd29f3acb78d5a4b3，5 個檔，67 insertions、22 deletions；工作區乾淨。
OMMD-WATCH 核對：內容與本單逐字相同；cargo check（agent、cli，含測試）rc=0；module lint OK 888。沒有跑 cargo test。
