**Task ID:** SA-417
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** High
**前置：** SA-416。同改 `catalog.rs`、`mod.rs`、測試 stub。

# 不合規的 MCP 工具 schema 不可讓整個請求失敗

## 正本

1. 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-287，FR-287-12～15、AC-287-14～17。
2. 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next4-20261231-triage.md` 的「SA-417 規格」一節。改點、必過測試與對照都在裡面，逐列照做。

行號或行為與規格有出入時，以程式為準並寫進 Reply。

## Lead 裁決

- D1：攤平後的 `required` 用「根∪各分支交集」；條文由 sa 修正。
- D2：子代理不收到排除說明段，但壞工具仍要過濾，stderr 照印。
- D3：`--bare` 只印 stderr。
- D4：`--permission-prompt-tool` 指向被排除的工具時仍可呼叫，走原始清單。
- 工具名稱與排除原因是第三方資料：進入模型內容或終端機之前，要去掉控制字元、跳脫 `<`、加引號並限制長度，每一項都要有測試。

## 三個 commit，各自停下等審查

1. schema 檢查、攤平、排除、接線與單元測試。
2. 模型告知段。
3. 整合測試 `cli/tests/it/sa417_mcp_schema.rs`、stub 的 `STUB_SCHEMAS`、`docs/usage.md`（標「v0.12.0 起，尚未出版」）、筆記 `<wt>/docs/notes/swe/SA-417.md`。

## 步驟

1. Read 條文、規格與規格列出的每個檔案。
2. 用 Edit／Write 修改 `<wt>` 內的檔案；新模組放 `tool/mcp/schema.rs` 與 `tool/mcp/schema/flatten.rs`，測試依字母序登記到 `tests/it/main.rs`。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-417:` 開頭。
4. commit 後以背景執行 `QUICK_POLL=40 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test …`：Commit 1、2 跑 `oh-my-moda-agent --lib`，Commit 3 跑 `oh-my-moda-cli sa417_`；確認項數大於 0。執行期間不改檔。
5. 把 commit、與規格不同之處、實際輸出寫進 Reply（用 `###` 標題），通知 lead，停下等審查。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不開 PR、不合併、不移除 worktree。
- 不放寬、不刪除既有測試；需要改時先停下回報。
- 不用 `git add -A`、`git stash`、`git reset --hard`。測試用隔離 HOME 與本機 stub，不讀任何憑證檔。

## Reply

### lead 稽核（2027-01-01）

未派。等 SA-416 合入。

### lead（2027-01-02）

**Done：** SA-416 已由 #1209 合入，派出：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-417-swe-20263103.md`。
