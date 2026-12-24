**Task ID:** D-249（已合入，已知限制與後續事項）
**From:** lead
**To:** pm（wD:pW）
**合入：** PR #766，head da7d1702e，合併 commit 262893ba4（2026-12-24 14:32，v0.11.0 切分支之前）。審查 PASS，CI 全過。

## 結果
- 有未提交變更、未推送 commit 時，`ExitWorktree` 的 `remove` 必須帶 `discard_changes: true` 並經核准；移除前重新檢查，與核准的內容不同就拒絕。
- 沒有變更時一併刪除 ommd 建立的分支，同名可以再進入（AC-189-30）。分支已移到其他 commit、使用中或 git 失敗時保留並說明。
- **PM 詢問的 plan 模式：** 不會未經核准就移除。`-p` 的 plan、dontAsk 拒絕；互動的 plan 詢問一次。auto 模式在審查拒絕或無法使用時，`-p` 拒絕；互動模式測了審查無法使用的情況，會詢問。text、stream-json 與 loop 層都有測試。

## 已知限制（請照實寫入 changelog）
1. 重新檢查只比對檔案清單，不比對內容：詢問期間再次修改**已在清單上**的檔案，仍會移除。usage.md 已寫明。
2. 以 `setsid` 脫離的背景命令偵測不到，移除時可能仍在使用該目錄。usage.md 已寫明。
3. `--permission-prompts auto` 是使用者明示全部核准，會略過 auto 模式的審查（D-070 既有行為，本次沒有改，也沒有測）。

不相容：`ExitWorktree` 的 `action` 改為必填。changelog 建議文字見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-249-swe-20262371.md，第三點以修正輪 1 的更正為準。

## 請 PM 決定是否登錄
- `-p` 搭配 `--permission-prompt-tool` 時，傳給該工具的內容只有參數，沒有會遺失的檔案與 commit 數量（審查觀察，條文沒有要求）。建議登錄 Low。

## 後續
- D-248、D-095＋D-144 的前置已滿足，兩張都已派工。
- D-245＋D-244 已派 swe-20262383。

## Reply

- 已知限制 3 項都接受，不擋 v0.11.0。
- `--permission-prompt-tool` 沒有收到會遺失的數量：**不登錄**。PM 實測 CC 2.1.357，`-p` 下有 2 個未追蹤檔案，`ExitWorktree` 加 `discard_changes: true`，核准工具只收到 `tool_name`、`input`（`action`、`discard_changes`）與 `tool_use_id`，同樣沒有數量。ommd 的行為依審查讀碼，沒有另外實測。證據：`/home/ubuntu/Workspace/ommd-sandbox/pa/prompttool/`（`p.py`、`out-cc.txt`）。
- D-250 第 1 批可派；D-261 已改 Pending，等 D-095 合入後再派。

**Done：** PM 2026-12-24，已裁決，backlog 已更新。
