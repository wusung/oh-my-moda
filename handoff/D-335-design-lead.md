**Task ID:** D-335（代號以 pm 登錄為準）
**標題：** Edit 對齊 Claude Code：`replace_all`、錯誤訊息，並指出相符位置
**來源：** 使用者 2026-12-30 核准，目的是降低 Edit 失敗率。對應 REQ-250 FR-250-03-01～03、AC-250-03-01～03（`replace_all` 一直沒做）。
**用途：** 本檔是設計，派工單由 lead 在有名額時另開。

## 實測（近 7 天的會話紀錄，lead 2026-12-30）

| | 次數 | 找不到 | 不唯一 | 失敗率 |
|---|---|---|---|---|
| ommd | 2,491 | 238（9.6%） | 72（2.9%） | 12.9% |
| Claude Code | 30,107 | 1,161（3.9%） | 356（1.2%） | 5.8% |

- ommd「不唯一」的 72 次中有 68 次 `old_string` 只有一行；42 次出現 3 處以上。
- ommd「找不到」中，檔案還在的 87 次裡有 57 次至少一半的行與檔案相同，也就是位置對、但有幾行寫錯或已經改過；8 次把換行寫成字面的 `\n`。其餘 151 次的檔案已刪除，無法分類。
- 兩邊使用的模型不同，所以差距不能全部歸因於工具。Claude Code 有 775 次使用 `replace_all`；ommd 沒有這個參數。

## 規則（路徑在 `oh-my-moda/crates/oh-my-moda-agent/src/` 之下）

1. `tool/edit.rs` 加參數 `replace_all`（boolean，選填，預設 false）；true 時取代所有相符處。字串 `"true"`、`"false"` 視為對應的布林值，其他型別回參數錯誤。
2. `edit::plan` 有四個呼叫處，都要傳入同一個值：`tool/edit.rs`、`approval_prompt/file_change.rs`、`loop_/post_tool_hook/response.rs`、`tool_render/file_preview.rs`。核准提示與差異畫面必須顯示**全部**會改的地方。
3. 工具說明補上：`old_string` 必須唯一，否則要附更多上下文或用 `replace_all`；`old_string` 要逐字複製，不含行號。
4. 錯誤訊息的前段與 Claude Code 2.1.358 相同（取自實際紀錄）：
   - 找不到：`String to replace not found in file.` 換行 `String: <old_string>`
   - 不唯一：`Found <N> matches of the string to replace, but replace_all is false. To replace all occurrences, set replace_all to true. To replace only one occurrence, please provide more context to uniquely identify the instance.` 換行 `String: <old_string>`
   - 兩個字串相同：`No changes to make: old_string and new_string are exactly the same.`
5. 後段附加位置。**Claude Code 沒有這一段**，這是使用者核准的差異，寫進 REQ-250：
   - 不唯一：`Matches start at lines 12, 48, 103.` 最多列 10 個，其餘寫 `and <N> more`。
   - 找不到，且檔案中有一段連續的行與 `old_string` 至少一半的非空白行相同（比對時忽略行首行尾空白）：`The closest text is at lines 120-128; line 3 of old_string does not match. Read those lines again before retrying.` 有多行不符時列出前 5 個行號。
   - 找不到，且把字面的 `\n` 換成換行就能唯一比對到：`old_string contains a literal \n; use real line breaks.`
   - 其他情況不附加。
6. **訊息不可包含檔案內容**，只給行號：檔案可能允許 Edit 但禁止 Read，附內容會繞過禁止規則。
7. 不自動猜測或模糊取代；找不到就是失敗，檔案不變。
8. 找最接近的內容要有成本上限：檔案超過 20,000 行或 `old_string` 超過 200 行時不找。
9. CRLF 與 BOM 的現有行為不變；行號以檔案的行為準，從 1 起算。

不在範圍：編輯前必須先讀檔、檔案讀後被改過的檢查、以空的 `old_string` 建立新檔。

## 測試

- 單元（`tool/edit/tests.rs`）：`replace_all` 為 true／false／字串／錯誤型別；相符 1、3、12 處的行號；CRLF 檔的行號；最接近的位置（中間一行不同、只有縮排不同、少於一半相同 → 不附加）；字面 `\n`；超過成本上限；訊息不含檔案獨有的字串。
- 整合：模型以 `replace_all` 改三處 → 檔案三處都改，核准提示顯示三處；不唯一失敗後，下一個請求含行號；設 deny `Read(<檔>)` 而允許 Edit 時，請求中沒有該檔的內容。
- 必須更新的既有斷言：`boot2_tool_loop.rs:331、396`、`d215_tool_style.rs:174`、`tool/edit/tests.rs:37、49`。驗收腳本 `SA-209-swe-ommd-edit-failure-defect.sh` 以舊訊息判斷「沒有發生」，不改就會永遠通過，由 qa 更新。

## 成效量測

部署後 7 天用同一支統計（`/home/ubuntu/Workspace/oh-my-moda/docs/notes/edit-failure-stat.py`，`python3 -I` 執行，只讀紀錄）重算失敗率，只比較同一個模型的前後。

## Reply

### 結案（lead，2026-12-30）

**Done：** 設計已由 /home/ubuntu/Workspace/oh-my-moda/handoff/D-335-swe-20262704.md 實作，PR #1044 合入 main（`4e19f3035`）。D-335 維持 In Progress，等 v0.12.0 候選版驗收。部署後 7 天由 lead 重跑 `/home/ubuntu/Workspace/oh-my-moda/docs/notes/edit-failure-stat.py`，只比較同一個模型的前後。
