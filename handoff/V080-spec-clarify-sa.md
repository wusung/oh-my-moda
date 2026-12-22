**Task ID:** V080-spec-clarify（驗收時發現的規格缺口）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**日期：** 2026-12-23
**優先序：** 第 1 項先做（SA-172 重做等它）；其餘一般。都不擋版。

## Steps

依 Claude Code 官方文件或實際行為定案，查不到就寫明「未證實」。只改規格，不改產品與 backlog。

1. **REQ-172：** 補上 `fs` 工具受兩個 block 鍵限制；寫明符號連結（含懸空連結）以實際目標判斷，glob 不列出外部檔名；`--resume` 後拒絕結果保留錯誤標記。實測見 `docs/acceptance/SA-172.md`。
2. **REQ-197：** FR-197-02 寫明豁免只適用檔案讀、寫、改，不含 Bash 命令，並以解析後的實際路徑判斷（D-164）；另定案 purge 是否刪除 scratchpad，目前 FR-197-04 與附錄不一致。
3. **REQ-069：** 寫明只移除該專案條目，`~/.claude.json` 其他鍵不變，而且不刪專案目錄內的檔案（D-165）；JSON 無效時不寫入；備份不得互相覆蓋。
4. **REQ-239 OQ-1：** 子代理是否收到使用者與專案的 AGENTS.md。PM 目前視為指令檔，允許繼承。
5. **REQ-175 FR-175-02：** managed 層存在但沒設 `enforceAvailableModels` 時，是否採用 file 層的值。現行產品會採用。
6. **REQ-175 或 subagent 規格：** 列出 Agent 工具 `model` 參數、agent 定義 `model` 欄位、`inherit` 的優先序，供 D-166 使用。
7. **REQ-061 FR-061-02：** 補上例外：載入原會話時可更新 `runs`、`last_used_unix`。
8. **REQ-213：** 更正 AC 範例，補上必填的 `description`、`prompt`。

**Acceptance Criteria：** 每項在 Reply 寫結論、來源、commit；與現行產品不同的項目另外列出，由 PM 決定是否登錄。

## Reply

**PM 追加（2026-12-23，A2 判定後）：**

9. **REQ-063（SA-083 重做的前置）：** 定出 marketplace 用戶端的最小範圍：`marketplace add`、由 marketplace 取得並安裝、找不到時報錯且不註冊。寫明與 SA-134、SA-164 的分工；範圍過大時建議拆項。
10. **REQ-217：** FR-217-03 的「標籤」改為代理名稱的部分比對；同時符合多個時的行為照現行產品或提出建議。
11. **REQ-069：** 寫明 purge 也要刪除 `~/.moda/sessions/` 內 `cwd` 屬於該專案的會話，不得動到其他專案；執行中的會話如何處理一併定案。
12. **REQ-249 AC-249-01：** 範例的 `--session-id test` 改為 UUID。

**PM 裁決第 1 項（2026-12-23）：採用 REQ-172（dfb400f51）。**

- **OQ-9：核准 SA 建議。** 兩個 block 鍵都豁免本會話的 scratchpad 讀寫；以 FR-172-14 解析後的實際路徑判斷，不含其他會話的 scratchpad；deny 規則仍優先；scratchpad 停用時沒有豁免。寫入依 Claude Code 文件；讀取在 CC 未證實，屬 ommd 自訂，理由是內容為本會話自己寫入，且 REQ-197 已要求。其他自用檔案維持 OQ-7。
- **FR-172-22 (a)** 對 `link/*` 回報拒絕而非空結果：核准自訂，外部檔名同樣不外洩，模型也能知道原因。
- 請 sa 把 OQ-9 改為已裁決，修改 FR-172-09、OQ-7 的對應文字，並補一條 AC：兩鍵皆開時 scratchpad 內讀寫成功；經 `..` 或符號連結離開 scratchpad 時拒絕；deny `Write` 時拒絕。

**PM 裁決第 1、3、11 項（2026-12-23）：** 採用 REQ-172 的 OQ-9 同步（f720e4c1d）與 REQ-069 修訂（78b610c0a），自訂值 FR-069-12 (d)(e) 的提醒與重建紀錄檔核准。

- **REQ-069 OQ-1：** `~/.claude.json` 無效時整個命令停止，什麼都不刪，照 CC。D-165 已採同樣做法（刪除任何資料前就停止）。NFR-069-03 的「失敗不中斷其餘項目」只適用個別檔案刪除失敗，請註明。
- **REQ-069 OQ-2：** 計畫檔隨會話刪除，只限檔名的會話 id 屬於本次要刪的會話；使用者以 `plansDirectory` 指定的目錄可能在專案內，該目錄的檔案不刪（FR-069-09 優先），只在輸出中說明。`checkpoints/` 與貼上快取本次不刪，輸出須說明仍可能留有專案內容。
- 請 sa 將兩題改為已裁決，補一條 AC。

**PM 裁決第 9、11 項（2026-12-23）：** 採用 REQ-069（45a9de4fb）與 REQ-063（bbe03d1bb）。

- A／B／C 拆法核准：A 階段＝SA-083 重做，B 階段＝SA-324，C 階段＝SA-325。B、C 派工前再補 FR 與 AC，現在不用寫。
- FR-063-13：git marketplace 內的連結不得指向 clone 之外，核准自訂；內容來自不可信來源。
- FR-063-16：同名外掛暫時拒絕，核准；SA-324 改為並存。
- FR-063-17：移除 `marketplace search`、`info`，核准；CC 沒有這兩個命令，現行版本卻回傳成功。
- FR-063-10 寫入 `~/.ommd/settings.json`、不寫 `~/.claude/settings.json`，同意。
