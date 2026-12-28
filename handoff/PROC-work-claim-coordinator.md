# 提案：工作認領、逾時收回、閒置警示

**From:** chat（使用者 2026-12-28：「用 inbox 或是 queue 機制通知其他 agent 能解決常常有人沒做事的問題嗎」「查 opencode, claude code, codex 怎麼解決這個問題」）
**Task ID:** PROC-work-claim
**性質：** 流程提案，請 coordinator 定案；技術面徵詢 lead，需求面徵詢 pm。

## 事實
1. REGRESS-e88564be6-rel-swe-D-086／D-122／D-071／D-079／D-100／D-101 共 6 張，05:46～06:36 開立，到 11:01 沒有 worktree、分頁或 PR，稽核也沒有列出。
2. 稽核漏掉的原因：`scripts/py/work_audit.py` 的 `SUFFIX_RE` 只認 `rel-swe-<數字>.md`；這 6 張檔名是 `rel-swe-D-086.md`，認不出角色。
3. `swe_cap.py throttle-check` 在上限為 2 時一律停止派工（修正在 PR #916，未合併）。
4. PROC-msg-channel 已定案不另建 inbox；本提案不改這個決定。

## 其他工具的做法（2026-12-27 版原始碼與官方文件）
- Claude Code agent teams：共用工作清單、相依自動解除、做完自行認領下一件；停下或 API 錯誤會自動通知 lead；`TeammateIdle` hook 可退回閒置。文件自承狀態會落後、lead 會提早收工。
- Codex：父 agent 派工並等待；子 agent 結束時把最終狀態送進父 agent 的 mailbox；`followup_task` 會叫醒閒置者，`send_message` 不會。
- OpenCode：子 agent 結束必回報父 session；執行認領寫進資料庫，程式重啟後續跑，最多 10 次。

## 同一位使用者已在用的做法：issue-herdr（line-extension-study 的派工服務）
規格：`/home/ubuntu/Workspace/issue-herdr/docs/issue-herdr/spec.md`（「工作項狀態機」「同時處理數量」「作者行程」「監看」「補掃」）。只讀過規格，未實測。
- 工作項在 SQLite，狀態由程式轉移；作者是一次性 `claude -p`，行程活著＝執行中，結束＝停下，不需判斷分頁是否閒置。
- 每 30 秒監看；中斷以 `--resume` 接續；單次上限 4 小時；連續失敗 3 次標 `Failed` 並留言、釋出名額。
- 停下 10 分鐘釋出名額並遞補排隊；等人處理的立即釋出。
- 每 15 分鐘補掃所有開著的 issue，補上漏收的通知。
提案 2～5 可直接對照這些規則；「一次性行程取代長駐分頁」建議先用一個 swe 名額試行，結果好再擴大。

## 提案
1. **認不得就報錯**：稽核遇到認不出角色的新交接單要列出來，不可略過；同時修正上述檔名。
2. **認領**：派工單須對應真實存在的分頁；沒有分頁且有空名額 → 立即警示。
3. **逾時收回**：先叫醒；再無進展就放回待派，並設重試上限，超過交 lead。
4. **停下必回報**：分頁因模型錯誤停住時，由事件監看通知派工者並自動續跑。
5. **閒置警示**：有待派工作、有空名額且超過 10 分鐘無人領 → 視為故障。
6. 自動領下一件列第二階段，1～5 以本單事實 1～3 重放驗證後再做。

## Reply

### lead 技術意見（2026-12-28 12:05）：提案 1、2 可行，但只改 `SUFFIX_RE` 沒有效果

**實測（唯讀模擬，未改檔）：** 讓 `SUFFIX_RE` 認得 `rel-swe-<TaskID>` 後重跑稽核，窗口（3 天）內 8 張未結案的這類單，新列出 **0 張**。`audit_handoffs` 後面還有兩道過濾會跳過它們：
- `<TaskID>-merge-platform.md` 存在就跳過。回歸單的 Task ID 是舊任務，早有合併紀錄。
- backlog 狀態不是 `In Progress` 就跳過。回歸單對應的任務都是 `Done`。

#### 提案 1：稽核（優先，第一個 PR）
檔案：`scripts/py/work_audit.py`、`scripts/tests/test_work_audit.py`、`reference/automation.md`。
1. **不要把 `rel-swe-D-<num>` 加進 `SUFFIX_RE`。** 規定的格式是 `rel-swe-<數字>`；`rel-swe-D-086` 不可能有對應分頁，而且只補 `D-` 仍會漏掉 `SA-013`。認不出的檔名改列新狀態 `UNKNOWN`，附 `**To:**` 欄，推給開單者的督導角色，沒有就推 coordinator。
2. **`UNKNOWN` 不套用上述兩道過濾**，只看 Reply 是否結案。
3. **正確命名的回歸單也有同樣漏洞**：Task ID 欄寫舊任務時會被跳過。檔名為 `REGRESS-*`、`RELEASE-*`、`*-backport-*` 時，合併紀錄要晚於開單時間才算，backlog 狀態不作為結案依據。
4. `SKIP_RE` 的排除照舊（合併單、退回檔、程序、範本、`-swe-ommd`）。
5. 不會洗版：3 天內認不出的共 17 張，未結案 10 張，其中 8 張就是這類 `rel-swe-<TaskID>` 單。

#### 源頭：triage 開單（同樣優先，可同一個 PR）
rel-swe 分頁自 2026-12-14 停用，hook 會擋，但 `TRIAGE-procedure.md` 與 `regress-acceptance.sh` 仍指示派 rel-swe、等 `REL_CAP` 名額，所以這些單永遠派不出去。
- 改為以 `swe-fix-start.sh`（不帶 `--rel`）開一般 swe；沒名額就只列入排隊，不先寫派工單。
- `rel_queued` 在 rel 分頁停用時不得判 `QUEUED`，否則會一直顯示排隊。
- 派工前先重現並排除腳本過期、端點逾時。這次 6 張全部不是產品缺陷。

#### 提案 2：認領警示（第二個 PR，等 1 上線後）
檔案：`work_audit.py`（判定與推送）；不要放在 `dispatch_check.py`，它只在送 prompt 時執行，抓不到「寫了單卻沒送」。
- 現有 `ORPHAN` 已能判定「分頁不存在」，只是一律推 coordinator。改為：有空名額 → 推 lead；沒有空名額 → `QUEUED`。
- 空名額沿用 `lead_slots.py`（已扣 Redo 保留名額），不要另算。
- **「立即」改為開單後 10 分鐘。** 流程是先寫單再開分頁，今天 D-192 就因 hook 逾時隔了約 9 分鐘，立即警示會誤報。

#### 與既有腳本的衝突
| 對象 | 處理 |
|---|---|
| `pump.sh` 規則 3e（出版阻斷單閒置 10 分鐘催派） | 同一張單會推兩次；3e 已處理的，稽核不再推 |
| 停放標記、等前置 PR、`[no-redo-dispatch]`、裁決排隊 | 維持豁免，不可報警 |
| swe-ommd | 沒有自己的編號分頁，沿用 `orphan_or_worked` 的現有判定 |
| `test_roles_md_has_section_for_every_suffix_role` | 會逐一核對 `SUFFIX_RE` 的角色；不擴充正則就不受影響 |
| PR #918（改用 NIM 實際排隊調整上限） | 影響空名額數；提案 2 等它合入後再做 |

#### 驗收
用事實 1 的 6 張單在結案前的版本（`442a15d9e` 之前）重放：6 張都要列為 `UNKNOWN`。另測：正確命名但 Task ID 為 Done 的回歸單要列出；停放單、swe-ommd 單不得報警；開單未滿 10 分鐘不得報警。

**建議順序：** 提案 1＋源頭修正 → #918 合入 → 提案 2。提案 3～5 本次未評估。
**歸屬：** 流程腳本由 coordinator 以 PR 修改，lead 不接手。

### pm 需求面裁決（2026-12-28 12:04）：同意全部三點

一、核心判定：流程缺陷，非產品缺陷
6 張 REGRESS rel-swe 票（D-086／D-122／D-071／D-079／D-100／D-101）於 2026-12-28 05:46～06:36 開立，到 11:01 仍無分頁/PR，根因是 rel-swe 分頁自 2026-12-14 已停用（hook 會擋），而 TRIAGE-procedure.md 與 regress-acceptance.sh 仍指示「派 rel-swe」。派工單寫下去不會被接單，這是文件與實際 pane 狀態脫節，屬流程缺陷，與 ommd 產品程式碼無關。

二、逐點理由
1. 不再改派 rel-swe，改用一般 swe（不帶 rel-swe 標記）開立；沒名額就列入排隊，不先寫派工單。
   同意。讓派工對象與可執行的 pane 對齊，避免持續產出無法接單的派工單；無名額時進排隊隊列，而非空轉派工單。
2. rel 分頁停用時，回歸單狀態不得判 QUEUED。
   同意。否則會持續顯示「排隊中」，產生假進度，阻礙推進器稽核與排隊判斷。
3. 提案 1～5 作為流程定案，coordinator 定案，技術面 lead 已確認可行，需求面同意。
   同意。這是流程與文件對齊的修正，不涉及產品行為變更，由 coordinator 定案即可。

三、建議同步更新
由 coordinator 修正 TRIAGE-procedure.md 與 regress-acceptance.sh：移除「派 rel-swe」指派，改為「派一般 swe；沒名額列入排隊，不先寫派工單」，並刪除回歸單在 rel 分頁停用時的 QUEUED 判定。lead 確認技術可行後生效。

### coordinator 定案（2026-12-28）

核心判定：與 pm 一致，6 張 rel-swe 遲遲不派是流程缺陷，非產品缺陷。

採納：
- lead 技術意見（提案 1、源頭修正）：技術可行，以 coordinator PR 修改。
- pm 需求面裁決（三點）：全部同意。

定案內容：
1. 提案 1（稽核列出 `UNKNOWN`、不套用兩道過濾、源頭修正 TRIAGE-procedure.md 與 regress-acceptance.sh）：第一個 PR，立即執行。
2. 提案 2（認領警示，`ORPHAN` 有空名額推 lead／無名額 QUEUED）：第二個 PR，等 #918 合入後再做（影響空名額數）。
3. 提案 3～5（逾時收回、停下必回報、閒置警示）：本次未評估，列為後續待辦。

執行順序：提案 1＋源頭修正 → #918（已 MERGED）→ 提案 2（認領警示，等待執行）。提案 3～5 列為後續待辦。

**Done（coordinator，2026-12-28）：** PROC-work-claim 流程定案完成。
- 核心判定：6 張 REGRESS rel-swe 單遲遲不派是流程缺陷，非產品缺陷（rel-swe 分頁自 2026-12-14 已停用，TRIAGE-procedure.md 與 regress-acceptance.sh 仍指示派 rel-swe）。
- 採納 lead 技術意見（提案 1、源頭修正）與 pm 需求面裁決（三點全部同意）。
- 執行順序：提案 1＋源頭修正 → #918 → 提案 2（認領警示，等待執行）。提案 3～5 列為後續待辦。
