# SA-199：檔案檢查點與 `/rewind`（REQ-199）

作者：architect，2026-12-31。基準：main `cdb94e9fe`。
依據：讀程式，以及 Claude Code（CC）2.1.357 對本機 stub 的 17 個情境（`probe.py`、`run.sh`、`cc-2.1.357/`）。**沒有編譯 Rust。**
路徑省略 `oh-my-moda/crates/oh-my-moda-` 前綴。

## 1. 結論

- 分兩張 PR，各 4 個 commit。PR-A：檢查點、還原程式碼與對話、選單、雙 Esc。PR-B：兩種摘要、`/clear` 之前的會話、說明文件。
- PR-A 等 **SA-396** 合入，兩者都改 `cli/src/interactive/bar_input.rs`。REQ-310 的壓縮流程已在 main，可以直接使用。
- 對話的還原點由會話紀錄推得，檔案快照另存；快照遺失時，仍可還原對話。
- 會話檔只追加、不改寫，做法與壓縮相同。

條文有一處過期：REQ-199 說 ommd 沒有任何檢查點，但 REQ-074 已有 `ommd checkpoint` 子命令與 `checkpoint` 設定。兩者都與會話無關，設定也沒有作用。本設計不改它們。

## 2. CC 實測

| 情境 | 結果 | 證據 |
|---|---|---|
| 清單 | 由舊到新，最後是 `(current)`，游標停在這裡。每則下方顯示 `a.txt +1 -1`、`2 files changed +2 -1`、`No code changes` 或 `⚠ No code restore` | `code`、`midturn` |
| 動作 | 1～6 依條文順序；沒有自己檢查點的訊息只有對話、兩種摘要與取消。`Never mind` 與 Esc 回到清單 | `code`、`midturn`、`never` |
| 還原的內容 | 回到**送出該訊息之前**。檔案整個換回，包括之後由 shell 或其他程式改的部分 | `bash` |
| 當時還不存在的檔案 | **刪除**；建立的目錄留下 | `deleted` |
| 被 shell 刪掉的檔案 | 重新建立 | `deleted` |
| 選了較早的訊息，而檔案在之後才第一次編輯 | 還原成第一次編輯之前的內容 | `deleted` |
| 只由 shell 改的檔案 | 不變 | `bash` |
| 快照不見 | `No files were restored: 2 files failed (backup missing, or the file could not be updated)`；檔案不變 | `nosnap` |
| 還原對話 | 畫面重畫，原訊息放回輸入列；下一個請求不含之後的訊息 | `conversation` |
| 還原對話後直接離開再恢復 | **被還原掉的訊息會回來**（文件也這樣寫） | `exit` |
| 壓縮之後還原到壓縮之前 | 可以，送出的是原文，不是摘要 | `compact` |
| Summarize from here | 摘要請求送出**全部**對話，指示只摘要後段；前段保留原文，摘要接在後面；原訊息放回輸入列 | `from` |
| Summarize up to here | 摘要請求只送前段；摘要在最前面，後段保留原文；輸入列為空 | `upto` |
| 摘要說明 | 游標在該列時直接打字 | `context` |
| `/clear` 後 | 最上面多一列 `/resume <id> (previous session)` | `clear` |
| 雙 Esc | 空白時開啟選單；有文字時第一次提示 `esc again to clear`，第二次清空；相隔 1.8 秒不算 | `esc` |
| 沒有訊息 | `Nothing to rewind to yet.` | `empty` |
| `-p` | `/rewind isn't available in this environment.`；不建立快照 | `print` |

沒有測：第 101 個檢查點、`--fork-session`、還原到目前壓縮起點之前再摘要。

## 3. 資料

### 會話檔：兩種新的行

```json
{"type":"checkpoint","id":"<uuid>","prompt":"<輸入列的原文，與送出內容不同時才寫>"}
{"type":"rewind","keep":12,"checkpoint":"<uuid 或 null>"}
```

- `checkpoint` 寫在該回合的第一則訊息之前。
- `rewind`：保留前 12 筆，之後的作廢。原本的行不刪。
- 讀到 `rewind` 時，先呼叫 `fill_missing_results` 再截斷，順序與 `compact_boundary` 相同，否則恢復後筆數會不一致。
- 壓縮也要一起還原：狀態回到該檢查點之前最後一次壓縮。**`usages` 不還原**，費用已經發生。
- 舊版 ommd 會略過這兩種行，等於沒有還原。

### 快照：`~/.moda/sessions/<id>/checkpoints/`

```text
manifest.json      0600，暫存檔改名取代
<sha256>           0600，檔案原文，相同內容只存一份
```

```rust
struct Manifest { version: u32, first: BTreeMap<PathBuf, Version>, points: Vec<Point> }
struct Point { id: Uuid, at: u64, files: BTreeMap<PathBuf, Version> }
enum Version { File { hash: String, size: u64, mode: u32, parent: PathBuf }, Absent { parent: PathBuf }, Skipped(Skip) }
enum Skip { Symlink, HardLink, TooLarge, Unreadable }
```

`parent` 是上層目錄解析連結後的實際路徑。`first` 是每個檔案第一次編輯之前的版本，不隨舊檢查點刪除。

裁決寫的位置是 `<id>.checkpoints/`。改放 `<id>/checkpoints/`，因為 `tool/output_limit/store.rs` 的 `OWN_DIRS` 已讓保留期清理與 `ommd purge` 處理 `<id>/` 下的目錄；在這份清單加一列，兩者都會處理快照。

## 4. PR-A

### Commit A1：建立檢查點

新檔 `agent/src/checkpoint/mod.rs`（資料與規則）、`checkpoint/store.rs`（檔案）、`checkpoint/tests.rs`。`agent/Cargo.toml` 加 `sha2 = "0.10"`，config 與 cli 已在用。

```rust
pub const MAX_POINTS: usize = 100;
pub const MAX_FILE: u64 = 32 * 1024 * 1024;
impl Checkpoints {
    pub fn open(dir: PathBuf) -> Self;                 // 只讀 manifest，不建立目錄
    pub fn begin(&mut self, id: Uuid) -> io::Result<()>;
    pub fn before_edit(&mut self, path: &Path) -> io::Result<()>;
}
```

- `begin`：對每個追蹤中的檔案，大小、修改時間與權限都沒變就沿用上一版，否則存新版。之後刪除第 101 個以前的檢查點，以及沒有人引用的快照。
- `before_edit`：這個程序還沒有 `begin` 過就不做任何事，所以 `-p` 不會建立快照。檔案已在追蹤中也不做事；否則把目前版本寫入 `first` 與目前的檢查點。
- 寫入順序：快照檔、`fsync`、再換 manifest。目錄以 `create_own_dir` 建立（0700，拒絕連結）。

| 位置 | 改動 |
|---|---|
| `agent/src/history.rs` `HistoryRecorder` | 加 `checkpoints: Option<Arc<Mutex<Checkpoints>>>` 與 `pub fn with_checkpoints(self, dir) -> Self`；`open`、`in_memory` 預設 `None`。子代理有自己的紀錄器，因此不會記錄（FR-199-08） |
| `cli/src/session_helpers.rs:118` `attach_history` | `HistoryRecorder::open(…)` 之前先取 `let dir = path.with_file_name(id.to_string()).join("checkpoints");`（`path` 之後會被移走），再接 `.with_checkpoints(dir)`。`SessionStore.dir` 是私有欄位，不必公開 |
| 新檔 `agent/src/history/rewind.rs` `pub fn mark_checkpoint(&self, typed: &str, sent: &str)` | 寫 `checkpoint` 行，再呼叫 `begin`。失敗時每個會話只警告一次，回合照常進行 |
| `cli/src/interactive/goal_loop.rs:83` `run_turn`、同檔 `command` | 取得 `guard` 後、開始回合前呼叫 `mark_checkpoint`。**不可放在 `turn`**：goal 自動接續與重試也會經過那裡 |
| `agent/src/loop_/tool_call.rs` `exec_single_tool` | `captured` 之前加一行 `self.checkpoint_before_edit(&tool_call.name, target)`；函式放在 `loop_/file_gate.rs`，只處理 `write`、`edit`、`NotebookEdit`，路徑用 `target.path()` |
| `agent/src/tool/output_limit/store.rs` `OWN_DIRS` | 加 `("checkpoints", is_own_checkpoint_file)`：只認 64 個十六進位字元、`manifest.json` 與自己的暫存檔名；陣列長度改 3 |

這個位置在權限判定與核准之後，被拒絕的編輯不會留下快照。

### Commit A2：還原

`agent/src/history/rewind.rs`：

```rust
/// 記錄依發生順序排列；`at` 為當時的筆數。
enum Mark { Checkpoint { at: usize, id: Uuid, prompt: Option<String> }, Compaction { at: usize, summary: String, start: usize } }
pub struct Prompt { pub index: usize, pub checkpoint: Option<Uuid>, pub text: String, pub mid_turn: bool }

impl HistoryRecorder {
    pub fn prompts(&self) -> Vec<Prompt>;
    pub fn rewind(&self, to: &Prompt) -> io::Result<()>;
}
fn cut(entries: &mut Vec<HistoryEntry>, marks: &mut Vec<Mark>, state: &mut CompactionState, keep: usize, id: Option<Uuid>);
```

- `prompts`：由 `full_snapshot` 取使用者訊息，連續多則算一項。以 `MID_TURN_NOTE` 開頭的標為 `mid_turn`。文字優先用 `checkpoint` 行的 `prompt`。舊版或 `-p` 的會話沒有 `checkpoint` 行，仍可還原對話。
- `rewind`：先寫會話檔，成功後才改記憶體，並更新 `compacted_at`。有檢查點時，`keep` 是檢查點的位置；沒有時是訊息的位置。
- `cut` 由 `rewind` 與 `compaction.rs` `read_active_history` 共用，兩邊結果才會相同。`commit_compaction` 與 `read_active_history` 讀到摘要時都要加入 `Mark::Compaction`。
- `ActiveHistory` 加 `marks`；`attach_history` 在 `restore_compaction` 之後呼叫新的 `restore_marks(active.marks)`。**漏了這一步，恢復會話後就無法還原到壓縮之前。** `remote_control/session.rs` 換紀錄器的兩處不提供 `/rewind`，不必改。
- 兩個檢查點之間沒有訊息時（回合開始前就中斷），以較晚的檢查點為準。
- `copy_conversation_lines`（`--fork-session`）也要保留這兩種行；快照不複製，所以複製的會話只能還原對話。

`agent/src/checkpoint/restore.rs`：

```rust
pub struct Plan { pub changes: Vec<Change>, pub skipped: Vec<(PathBuf, Skip)> }
pub struct Restored { pub written: usize, pub skipped: Vec<(PathBuf, Skip)>, pub failed: Vec<(PathBuf, String)> }
impl Checkpoints {
    pub fn plan(&self, id: Uuid) -> Option<Plan>;       // 檢查點不存在時為 None
    pub fn restore(&self, plan: &Plan) -> Result<Restored, RestoreError>;
    pub fn changed_between(&self, id: Uuid) -> Option<Vec<PathBuf>>;   // 到下一個檢查點或目前為止
}
```

目標版本：檢查點有記錄就用該版本，沒有就用 `first`。與目前內容、權限都相同的不列入。

`restore` 的順序：

1. 先確認**所有**需要的快照都在，且雜湊相符。少一個就全部不還原，回報 `No files were restored`（lead 2026-12-05 裁決）。
2. 逐檔重新檢查：目前路徑是連結、硬連結數大於 1，或上層目錄的實際路徑與記錄不同，都略過。**選單開著時檔案可能被換掉，所以不能沿用 `plan` 的判斷。**
3. 寫入：同目錄暫存檔、設定權限、改名。上層目錄不存在就建立，之後再核對一次實際路徑。
4. `Absent`：只刪一般檔案，不刪目錄。
5. 某個檔案失敗時繼續處理其他檔案，最後列出失敗的路徑。

### Commit A3：`/rewind`、`/undo` 與雙 Esc

新檔 `cli/src/interactive/rewind.rs`（流程）與 `interactive/rewind/view.rs`（文字）。

| 位置 | 改動 |
|---|---|
| `interactive.rs` 呼叫 `session_switch::command` 的那一行 | 改為 `if rewind::command(input, &mut switch).await \|\| session_switch::command(input, &mut switch) {`。`interactive_loop` 已在 197 行上限，不可加行 |
| `slash_commands/registry.rs` | 加 `/rewind`、`/undo`（`Unavailable`）；從 `unsupported.rs` 刪除 `/rewind` |
| `slash_commands.rs:638` 附近 | `/help` 加一行 |
| `ui/src/stdin_gate/menu.rs` `Menu` | 加 `start: usize`（游標起點）與 `hint: Option<String>`；預設值維持核准選單的行為 |
| `cli/src/bottom_bar/menu.rs` `View::rows` | 有 `hint` 時取代 `HINT` |
| `interactive/bar_input.rs` `Waiter` | 加 `esc_at: Option<Instant>`；`run` 在 `asking.press` 之後處理。只有 Esc 的位元組才計數，800 ms 內兩次：空白時回 `Read::Raw("/rewind\n")`；有文字時第一次提示 `esc again to clear`，第二次清空。一次送達兩個 Esc 也算兩次 |

流程：

1. 沒有訊息 → `Nothing to rewind to yet.`
2. 持有 `bottom_bar::begin_turn()` 的期間以 `spawn_blocking` 呼叫 `ask_menu`；它只在底部區為忙碌狀態時可用。
3. 清單每項一列：`<訊息第一行> · a.txt`、`· 2 files changed`、`· No code changes` 或 `· No code restore`。游標在 `(current)`。超過高度時，既有選單會顯示 `↑ N more lines`。
4. 動作：問題列出要還原的檔名與 `+N -M`，並說明檔案會整個換回。沒有可還原的檔案時，不顯示兩個程式碼選項。`Never mind` 與 Esc 回到清單。
5. 沒有底部區時，`ask_menu` 回 `None`，改用 `select_menu::select`，只列最近 9 項。
6. 還原對話後：清除畫面、`replay::show`、`restore_input::put_back`；放不回去時印出原訊息。
7. **兩者都還原時先還原程式碼**；被拒絕或有檔案失敗，就不動對話。

文字放進畫面前都要經過 `agent/src/prompt_text.rs:106` `visible_inline`：訊息與檔名可能含控制字元。它目前是 `pub(crate)`，要改成 `pub`。

### Commit A4：測試與說明

`docs/usage.md` 的 `/rewind` 一節（FR-199-10）：上限 100、單檔 32 MiB、快照含檔案原文、不追蹤的情況、與 git 的分工。

## 5. PR-B

### Commit B1：指定範圍的摘要

`agent/src/agent/compact_entry.rs`：`compact` 的內容移到 `async fn compact_scope(&self, scope: Scope, instructions: Option<&str>)`，`compact` 以 `Scope::All` 呼叫。

```rust
pub enum Scope { All, UpTo(Prompt), From(Prompt) }
```

| | `UpTo` | `From` |
|---|---|---|
| 送出的對話 | 該訊息之前 | 該訊息之前，加上之後的全部原文 |
| 指示 | 沿用 `summary_request` | 新函式 `summary_request_from(prompt, instructions)`：引用該訊息開頭，說明只摘要從它開始的部分，前面會保留 |
| 寫入 | `commit_summary`，`keep` 為該訊息之後的筆數 | 新函式 `HistoryRecorder::commit_rewind_summary`：`rewind` 行、摘要的 `Injected` 行與摘要用量，**一次寫入** |
| 即時狀態 | 不附 | 沿用 `carried`，接在摘要後 |

- 「該訊息之前」用 `cut` 對複本計算，因此目標在目前的壓縮之前也正確。
- 失敗、中斷、被 `PreCompact` hook 擋下時，對話與會話檔都不變。
- 摘要的用量要計入 `usages`，否則花費會少算。`From` 不寫 `compact_boundary`，所以用量另外寫入既有的 `request_usage` 行。

### Commit B2：選單的摘要選項

- 兩個選項用 `Input::Rule`，游標在該列時可以直接打字，與 CC 相同；檢查函式一律通過。前置文字：`Summarize from here (type to add context): `。
- `DISABLE_COMPACT` 開啟時不顯示。
- 完成後顯示 `● Summarized conversation` 與 `Summarized N messages from this point`／`up to this point`。`From` 把原訊息放回輸入列。
- 執行走 `compact_run`，可以用 Esc 或 Ctrl+C 中斷。

### Commit B3：`/clear` 之前的會話

`session_switch.rs` `Current` 加 `previous: Option<Uuid>`：`clear` 成功後設為原會話；`switch_to` 的其他呼叫者清為 `None`。清單最上面加一列，選取後呼叫 `ctx.load(id)`。清除後還沒有訊息時，也要顯示這一列。

### Commit B4：測試與說明

## 6. 測試

新檔 `cli/tests/it/sa199_{restore,conversation,menu,store}.rs`（PR-A）與 `sa199_summarize.rs`（PR-B），沿用 `d217_support`（PTY、`screen()`、stub）。

| # | AC | 測試 | 對照（只差一個條件） |
|---|---|---|---|
| T1 | 01 | 兩個編輯回合 → 清單有兩項與檔名 | 沒有訊息 → `Nothing to rewind to yet.` |
| T2 | 02 | 還原程式碼 → 內容與權限（0640）都回到當時；下一個請求仍含全部對話 | 選 `Never mind` → 檔案不變 |
| T3 | 02 | 當時不存在的檔案 → 刪除；被 shell 刪掉的 → 重建 | 當時已存在的 → 留下 |
| T4 | 03 | 還原對話 → 下一個請求不含之後的訊息；檔案不變；輸入列是原訊息 | 不還原 → 請求含之後的訊息 |
| T5 | 04 | 兩者 → 都還原 | — |
| T6 | 06 | `--resume` 後還原程式碼 | — |
| T6b | 06 | 壓縮、離開、`--resume`、還原到壓縮前 → 請求是原文 | 沒有還原 → 有摘要 |
| T7 | — | 還原對話、離開、`--resume` → 請求不含被還原掉的訊息 | 沒有還原 → 含 |
| T8 | — | 有**缺少工具結果**的會話：恢復、還原、再恢復 → 兩次的請求內容相同 | — |
| T9 | — | 壓縮後還原到壓縮前 → 請求是原文、沒有摘要；`/cost` 仍含摘要用量 | 還原到壓縮後 → 有摘要 |
| T10 | 07 | 101 個檢查點 → 最舊的獨佔快照已刪，`first` 仍在 | 100 個 → 都在 |
| T11 | 08 | 保留期清理與 `ommd purge` → 目錄不存在；放入其他檔案時該檔留下 | 未到期 → 仍在 |
| T12 | 09 | 編輯後把檔案換成連結 → 連結目標不變、有警告與路徑、其他檔案已還原 | 沒有換 → 已還原 |
| T13 | 09 | 硬連結；**上層目錄換成指到別處的連結** → 別處沒有寫入 | 同上 |
| T14 | 10 | 只由 shell 改的檔案 → 不變 | 先用 edit 改過 → 還原 |
| T15 | — | 刪掉一個快照 → 全部檔案不變並報錯；選「兩者」時對話也不變 | 快照都在 → 還原 |
| T16 | 11 | 工作中送出的訊息 → `No code restore`，沒有程式碼選項 | 一般訊息 → 有 |
| T17 | — | 子代理編輯新檔 → 還原後仍在 | 主對話編輯 → 刪除 |
| T18 | — | `-p` 編輯檔案 → 沒有 `checkpoints` 目錄；`-p "/rewind"` → 不可用 | 互動模式 → 有 |
| T19 | — | 拒絕核准的編輯 → 沒有該檔的快照 | 核准 → 有 |
| T20 | — | 目錄 0700、檔案 0600；`OMMD_DEBUG` 輸出不含檔案內容 | — |
| T21 | — | 33 MiB 的檔案 → 略過並警告，其他檔案已還原 | 1 MiB → 還原 |
| T22 | 12 | 雙 Esc：空白 → 開啟；有文字 → 清空；相隔 1 秒 → 不開啟 | — |
| T23（PR-B） | 05 | from：下一個請求依序為前段原文、摘要；沒有後段原文 | 還原對話 → 沒有摘要 |
| T24（PR-B） | 05 | up to：摘要請求不含後段；下一個請求為摘要、後段原文 | — |
| T25（PR-B） | — | 摘要失敗與中斷 → 會話檔逐位元不變 | 成功 → 有新的行 |
| T26（PR-B） | — | 輸入的說明出現在摘要請求 | 直接按 Enter → 沒有 |
| T27（PR-B） | — | `/clear` 後選最上面一列 → 回到原會話 | `/resume` 其他會話後 → 沒有這一列 |

建議 swe 跑的既有測試：`sa347_*`、`sa335_replay_history`、`d217_*`、`sa089_purge_sessions`、`sa314_*`、`sa355_*`，以及 `history`、`stdin_gate`、`bottom_bar` 的單元測試。

## 7. 安全條文對照

| 條文 | 負責的程式 | 測試 |
|---|---|---|
| 快照權限 0600／0700（NFR-199-02） | `store.rs`，目錄用 `create_own_dir` | T20 |
| 內容不進 log（NFR-199-02） | 錯誤只含路徑與原因 | T20 |
| 不寫入連結與硬連結（FR-199-05） | `restore` 第 2 步 | T12、T13 |
| 不寫到別的目錄 | `parent` 比對，建立目錄後再核對 | T13 |
| 不動未追蹤的檔案（FR-199-05） | 只處理 `first` 內的路徑 | T14 |
| 中斷時沒有寫到一半的檔案（NFR-199-03） | 暫存檔改名；快照先全部驗證 | T15 |
| 快照隨會話刪除（FR-199-03） | `OWN_DIRS` | T11 |

## 8. 會改變的既有行為

- 互動模式會在 `~/.moda/sessions/<id>/checkpoints/` 保存被編輯檔案的原文，**包含 `.env` 之類的檔案**。`ommd purge` 與保留期清理會刪除。
- 有文字時按兩次 Esc 會清空輸入列；現在沒有作用。

## 9. 排除的方案

| 方案 | 理由 |
|---|---|
| 以 git 保存快照 | 專案不一定是 git；也會影響使用者的索引與物件庫 |
| 還原時改寫會話檔 | 與「只追加」的原則衝突，中斷會損壞紀錄 |
| 共用 `ommd checkpoint` 的儲存 | 它把內容轉成 UTF-8，二進位檔會損壞；也不分會話 |
| 用 `select_menu` 做全部選單 | 100 項會超出畫面，也不能輸入說明 |
| `From` 只送後段給模型 | 缺少前文；而且過長時會先丟掉要摘要的部分，送全部則先丟會保留原文的前段 |

## 10. 需要 lead 決定

1. **還原對話後立即寫入會話檔。** CC 要等下一則訊息，先離開的話，被還原掉的訊息會回來；文件把它列為限制。預設立即寫入，與 CC 不同，請轉 pm 確認。
2. **快照位置改為 `<id>/checkpoints/`**，與 2026-12-05 的裁決不同，理由見第 3 節。預設照本設計。
3. **關閉快照的開關。** `fileCheckpointingEnabled` 與 `CLAUDE_CODE_DISABLE_FILE_CHECKPOINTING` 屬 SA-402（Low、Pending）。這項功能會保存檔案原文，建議把這兩項併入 PR-A 的 A1。預設併入。
4. **「清空的文字可按 ↑ 取回」（AC-074-07）等 SA-397。** 輸入歷史還沒有實作。
5. **REQ-074 與 REQ-199 重複**，`checkpoint` 設定也沒有作用，請轉 pm 決定去留。預設不動。
6. **清單與 CC 的小差異：** 每項一列並帶編號，`+N -M` 只在下一步顯示。預設接受，可沿用既有選單。
