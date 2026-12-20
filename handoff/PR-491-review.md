**Task ID:** PR-491-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-202 的 PR #491（swe 分支 `SA-202-swe-20261956`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1f68b324196f3f7eecb9ccd7a4ad4ba62c3a925e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-491/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-202 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-491/PR.diff | 384／111 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-491/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-491/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1f68b324196f3f7eecb9ccd7a4ad4ba62c3a925e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-491-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1f68b324196f3f7eecb9ccd7a4ad4ba62c3a925e
**Review：** PASS

SA-202 改動對應 REQ-202，逐項說明如下。AC-202-03／04：`commands/default.rs` 的 `-p` 路徑補上 `print_agent.system_prompt_append = args.append_system_prompt.clone()`，型別 Option<String> 與 interactive.rs:142、session／subagent 等路徑一致；`tests/sa202.rs` 以擷取 mock 端對端斷言順序 base < AGENTS.md < append，補上上一輪沒涵蓋的 CLI 接線。AC-202-01／FR-202-04：新增 `loop_/debug_tools.rs::announce`，名稱取自實際送出的 tool_definitions。已核對 loop_.rs:339 產生的是 OpenAI 格式 `{"type":"function","function":{"name"}}`，`/function/name` pointer 正確；名稱依字母序、一回合一行，`run` 與 `run_streaming` 共用；agent.rs 與 loop_.rs 原本各印一次、HashMap 隨機序的問題已移除；另有單元測試、print 單行排序測試、pty 互動與 print 一致性測試。驗收腳本重寫：修正 `timeout 20 OMD_DEBUG=1` 把 env 當成執行檔的缺陷，改用擷取端點檢查 system／tools，移除原本「假設通過」的 skip。`scripts/module-baseline.json` 只是把 loop_.rs（1266）與兩個 fn 的基準下修，和本次刪掉的行數相符，不放寬 lint，屬正當伴隨改動。沒有 unwrap 用在使用者輸入、吞錯、無關改動、暫存檔或憑證。小行為差異（不阻擋）：`OMMD_DEBUG` 改為需非空值才生效，原本是有設就生效。AC-202-02 改檔依賴 D-057（`-p` 套用 `--permission-mode`，他單），PR 已如實列為未做，不歸本任務缺陷。
