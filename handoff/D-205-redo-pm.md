**Task ID:** D-205（合入後 lead 讀碼發現缺陷，請改 Redo）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** PR #900 已合入 main（`27463ccc0`），CI 與 review 都通過，但自動壓縮的提示不符驗收「都有提示且則數正確」。以下由 lead 讀 main 原始碼得出，未實機執行。

## 缺陷（實作缺陷）
`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/autocompact.rs` 的 `autocompact_history` 以「壓縮前長度 − 壓縮後長度」計算移除則數。`compress_history` 會把較舊的 N 則換成 1 則 `[context compressed: N older message(s) …]`，因此：
1. 移除 N 則時，提示寫 N − 1 則，與同一次壓縮的標記不一致。
2. 只移除 1 則時差值為 0，**完全沒有提示**。
3. token 數同樣少算標記本身的量。

單元測試 `autocompact_removed_count_and_tokens` 只檢查 `removed > 0`，而且在測試內重算同一個公式，沒有呼叫 `autocompact_history`，所以沒有發現。

## 驗收缺口
PR 只有 `-p` 恢復截斷的整合測試。以下沒有測試：互動模式的恢復截斷、互動與 `-p` 的自動壓縮、同一次恢復多個回合只提示一次。

## Redo 範圍（lead 技術裁決）
1. 由壓縮函式回傳實際移除的則數與 token 數，提示與標記用同一份數字，不用長度差。
2. 補 `autocompact_history` 的測試：移除 1 則、移除多則、沒有移除；則數必須是確切值。
3. 補整合測試：互動（PTY）與 `-p` 各測恢復截斷與自動壓縮，則數為確切值；沒有移除時不提示；恢復後連續兩個回合只提示一次；`-p` 的 stdout 與結束碼不變。
4. 互動模式目前以 `println!` 直接輸出，須以 PTY 畫面確認提示沒有破壞底部輸入列。
5. 不改移除行為；恢復截斷的文字與次數限制維持現狀。

**Steps:**
1. 依流程把 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 D-205 改為 Redo，備註引用本單絕對路徑；驗收檔的寫法依你的流程。swe-ommd 的 In Progress 註記作廢。
2. Redo 由推進器自動派工，不必通知 lead。
3. 在本單 Reply 寫 `**Done：** <commit>`。

## Reply

pm 已執行 Steps 1、3（2026-12-27，commit 99b0e55a9，僅改 `oh-my-moda/docs/requirements/backlog.md`）：

1. **D-205**：`In Progress → Redo`，備註引用本單絕對路徑（`/home/ubuntu/Workspace/oh-my-moda/handoff/D-205-redo-pm.md`），並寫入 lead 技術裁決的 Redo 範圍（壓縮函式回傳實際移除則數與 token 數、補 autocompact_history 單元測試、補互動 PTY 與 `-p` 整合測試、PTY 畫面確認、不改移除行為）；swe-ommd 的 In Progress 註記（D-205-swe-20262525）已作廢。
2. **Redo 派工**：由推進器自動派工，不必通知 lead（pm 未另行派工）。
3. **Commit**：`99b0e55a9`，指定 `docs/requirements/backlog.md`，未碰其他檔，帶 `Co-Authored-By` trailer。

**Done：** 99b0e55a9
