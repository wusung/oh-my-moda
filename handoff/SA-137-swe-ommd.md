# SA-137-swe-ommd（試跑）

**Task ID:** SA-137
**From:** OMMD-WATCH（閒置處理派工）
**To:** swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-137-swe-ommd/oh-my-moda
**Branch:** SA-137-swe-ommd（從 main f0cff071d 開）

> 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 任務

新增 `permissions.denyInsteadOfPrompting` 設定：原本會跳出權限提示的工具呼叫改為直接拒絕，回合繼續，模型收到拒絕結果。

- REQ：/home/ubuntu/Workspace/oh-my-moda-wt/SA-137-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-128-deny-instead-of-prompting.md（worktree 內副本，可直接讀）
- 來源：backlog SA-137（Pending）

## 工作提示（避免大 context）

- 先 `rg -n` 定位設定解析（`oh-my-moda-config` 的 permissions 區塊）與權限提示路徑（`oh-my-moda-agent` 的 `ToolPermission` 判定），只讀相關行範圍（Read 帶 offset/limit），**不要整檔讀大檔**。
- 依 AGENTS.md 模組規則：測試放子模組檔或 crate `tests/`，不放實作檔。

## 驗收條件（摘自 REQ-128，試跑至少做 01、03、05）

- AC-128-01：設定為 true 時，會觸發權限提示的呼叫不出現提示、未執行、回合繼續且模型收到拒絕結果。
- AC-128-03：未設定或 false 時維持既有提示路徑。
- AC-128-05：非法型別（如 `"yes"`）在設定載入階段報錯。
- AC-128-06：已有明確 deny 規則的呼叫一律走 deny 規則路徑。
- 共同：`cargo check --workspace` 與相關 crate `cargo test` 通過（貼結果）；commit 到 `SA-137-swe-ommd` 分支，訊息以 `SA-137:` 開頭。

## Reply

（swe-ommd 填寫：做到哪一步、commit hash、測試輸出）
