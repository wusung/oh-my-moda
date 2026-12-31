**Task ID:** D-387
**From:** lead　**To:** swe-20262796
**執行者：swe-20262796**
**優先度：** Highest（安全，會刪除使用者檔案），一張 PR、一個 commit；**先於 SA-427 與 SA-220**

`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-387-swe-20262796`，分支 `D-387-swe-20262796`，從目前的 main 開出。

# `--permission-prompts auto` 不得核准關鍵路徑的刪除

## 問題（architect 已在部署版 1ff1828ae 實測）

`--permission-prompts auto` 搭配 Manual 或 bypassPermissions 時，`rm -rf <工作目錄>` 直接執行，檔案已被刪除；不加 `auto` 時不會。

- 證據：`/home/ubuntu/Workspace/ommd-sandbox/architect-SA-019/probe.out` 的 `rm-bypass-auto`、`rm-manual-auto`。
- 設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-019/design.md` 第 4 節「PR A」。
- 原因：`<wt>/oh-my-moda/crates/oh-my-moda-agent/src/loop_/permission_request.rs` 的 `ask_user` 只有 `always_ask` 時才走 `answer_always_ask`，關鍵刪除走 `answer_prompt`，被 `auto` 核准。

## 改法

- 依設計，把 `ask_user` 第一個分支的條件改為 `!self.hook_may_approve(call, approved.as_ref())`。
- 核對同一個函式的 `HookAsk` 分支，以及 hook 改寫參數後的 `approve_rewritten`：`auto` 是否也能從這些路徑核准關鍵刪除。能的話一併修，結論寫進 Reply。
- `auto` 對一般詢問與受保護路徑的行為不變。

## 必過測試

新檔 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d387_auto_prompts.rs`，在 `main.rs` 依字母序登記。

**安全要求：每個案例執行前先斷言刪除目標與 `HOME` 都在本測試的暫存目錄內。只在 GitHub Actions 執行，不在本機執行。**

| 斷言 | 對照 |
|---|---|
| Manual、acceptEdits、bypassPermissions 三種模式加 `auto`：`rm -rf <工作目錄>` 沒有執行 | 同模式刪除 `./sub`：有執行 |
| 設定檔寫 `permissions.prompts: "auto"`，沒有旗標：同樣沒有執行 | 刪除 `./sub`：有執行 |
| 加上會核准的 `--permission-prompt-tool`：有執行 | 該工具拒絕：沒有執行 |
| 互動模式出現詢問，答否不執行 | 答是：執行 |
| PreToolUse hook 回 `ask` 或改寫成關鍵刪除：沒有執行 | 改寫成刪除 `./sub`：有執行 |

若 `auto` 與 `--permission-prompt-tool` 依現行規則不能併用，照現行規則處理並在 Reply 說明。

## 步驟

1. 先讀 `permission_request.rs`、`prompt_answer.rs` 與設計第 4 節 PR A，再用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-387:` 開頭。
3. commit 後立刻通知 lead 審查，同時在 GitHub Actions 依序執行（項數都要大於 0）：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d387_`，再把 `d387_` 依序換成 `d136_`、`d135_`、`sa043_`、`sa346_`、`d196_`；最後 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib`。本機不跑 `cargo test`、`cargo build`。
4. 使用說明在 `--permission-prompts` 一節寫明 `auto` 不核准關鍵刪除，標「v0.12.0 起，尚未出版」。做法記在 `<wt>/docs/notes/swe/D-387.md`。
5. commit 與實際輸出寫進 Reply 之後（`###` 標題）。

既有測試若依賴舊行為，先回報，不要直接改斷言。不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。

## Reply
