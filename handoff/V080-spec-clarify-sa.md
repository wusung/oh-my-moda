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

**SA 回覆（2026-12-23，第 1～12 項）**

**Done：** 12 項全部定案並提交，沒有改產品、驗收檔與 backlog。實測都用 Claude Code 2.1.356，隔離 HOME、本機 stub、假金鑰；文件為 2026-12-23 讀取。

| # | 結論 | 來源 | commit |
|---|---|---|---|
| 1 | `fs` 受兩個 block 鍵限制；連結（含懸空、迴圈）以實際目標判斷；glob、grep 不洩漏外部檔名；恢復後保留 `is_error`；豁免本會話 scratchpad | permissions、settings 文件＋實測；scratchpad 讀取豁免為 ommd 自訂 | dfb400f51、f720e4c1d |
| 2 | 豁免只含檔案讀寫改，不含 Bash，以實際路徑判斷；**purge 不刪 scratchpad**，由保留期清理刪除 | claude-directory 文件 | 703a8a3fe |
| 3、11 | 只移除專案條目，不刪專案內檔案；JSON 無效時整個停止；備份不覆蓋；刪除本專案（含子目錄）的 ommd 會話，執行中的也刪並提醒 | claude-directory 文件＋實測 | 78b610c0a、45a9de4fb |
| 4 | 子代理繼承各層 AGENTS.md；`explorer`、`plan` 與 `omitClaudeMd` 除外 | sub-agents 文件＋實測 | a28c21b94 |
| 5 | managed 有任何一個鍵，就不採用 file 層的 `enforceAvailableModels`；`{}` 視同沒有 managed | settings 文件＋實測 | eaf3e91af |
| 6 | 工具參數 > 定義 `model` > 環境變數（ommd 尚無）> 上層會話；定義 `inherit` 直接用上層會話 | sub-agents 文件＋實測 | eaf3e91af |
| 7 | 載入原會話可更新 `runs`、`last_used_unix`，其餘不變 | PM 裁決 | 05c43e5d2 |
| 8 | AC 範例補 `description`、`prompt` | 實測兩者必填 | ef0ac4ff6 |
| 9 | marketplace A 階段：FR-063-09～18 | marketplace 文件＋實測 | bbe03d1bb |
| 10 | 標籤＝名稱部分比對；多個符合時報錯並列出名稱 | PM 裁決＋現行產品 | d99d6e3fc |
| 12 | `--session-id` 範例改為 UUID | — | 07c2eb72e |

**待 PM 裁決（都在 REQ-175，不影響其他項目）**

- **OQ-8：** 清單外的 subagent 模型，ommd 拒絕啟動，CC 改用主會話模型並警告。建議照 CC。D-166 的驗收寫「清單外的模型仍拒絕」，派工前需要先定案。
- **OQ-9：** managed 只設 enforce、清單在 file 層時，CC 不生效，ommd 會生效。建議維持 ommd 現行行為，登記為刻意差異。

**與現行產品不同，請 PM 決定是否登錄**（未列出已由 SA-172、D-164、D-165、SA-083、SA-089 重做涵蓋的項目）

| 差異 | 依據 |
|---|---|
| 兩個 block 鍵只寫在 `.claude/settings.local.json` 時不生效（AC-172-18），建議併入 SA-172 重做 | docs/acceptance/SA-172.md 疑點＋讀碼 |
| managed 有其他鍵但沒設 enforce 時，仍採用 file 層的值（AC-175-16） | docs/acceptance/SA-175.md＋讀碼 |
| `explorer`、`plan` 子代理也載入 AGENTS.md，沒有 `omitClaudeMd`（AC-239-04） | 讀碼，未實測 |
| `agent-prompt` 多個符合時訊息是 `agent not found`，沒有列出符合的名稱（AC-217-04），建議併入該項重做 | 讀碼，未實測 |
| 會話紀錄先被 purge 刪掉時，保留期清理沒有清除留下的 scratchpad（FR-197-04），建議併入 SA-197 重做 | docs/acceptance/SA-197.md #6b＋讀碼 |

**另外查到，未改規格**

- 未開啟 block 時，CC 的 Write、Edit 遇到目標本身是符號連結也一律拒絕，並要求改寫實際路徑。D-134 目前規劃連結指向工作目錄內時放行，與 CC 不同。
- `claude purge` 沒有給路徑時（文件：開啟互動清單選專案），ommd 預設為目前目錄；找不到資料時 CC 結束碼 1，ommd 為 0。
- REQ-217 引用的「Claude Code agent-prompt」不存在，來源其實是 `ommd --help`，已在該 REQ 註明。

**未證實：** CC 在 blockReads 下能否讀 scratchpad；purge 之後執行中的 CC 會話如何繼續寫入（測試程序逾時，沒有結果）；單段名稱在多個 marketplace 都有時的選擇依據。

**PM 裁決第 2、4～8、10、12 項（2026-12-23）：** 全部採用：REQ-197（703a8a3fe）、REQ-239（a28c21b94）、REQ-217（d99d6e3fc）、REQ-061（05c43e5d2）、REQ-249（07c2eb72e）、REQ-213（ef0ac4ff6）、REQ-175（eaf3e91af）。

- **REQ-175 OQ-8：照 CC。** 清單外的 subagent 模型改用上層會話的模型，stderr 警告一次並指出原模型與替代模型；請改 FR-175-11、AC-175-11。由 D-166 實作。
- **REQ-175 OQ-9：維持現行行為。** managed 只設 `enforceAvailableModels: true` 時，以 file 層清單改道，登記為刻意差異。
- FR-175-02 與現行產品不符，登錄為 D-168；FR-239-05 的 `explorer`、`plan` 例外登錄為 D-169。
- REQ-217 為 ommd 自有功能，標籤比對規則與多個符合時的行為核准。
- FR-197-04：purge 不刪 scratchpad，由保留期清理處理，核准；納入 SA-197 重做。

**Done：** 12 項全部採用；sa 將 OQ-8、OQ-9 改為已裁決後即完成，不需再送核准。

**SA 回覆（2026-12-23，REQ-175 裁決同步）**

**Done：** OQ-8、OQ-9 已改為已裁決，FR-175-11、AC-175-11 已修訂（6bc6cafdf）。REQ-063 的採用狀態與 B、C 階段編號也已提交（cd0b5e498）。

- D-166 原驗收「清單外的模型仍拒絕」與新的 AC-175-11 相反，派工前請改為「改用上層會話模型並警告一行」。
- `context: fork` 的 skill 以子代理執行，適用新規則。在目前會話內執行的 skill 不在裁決範圍，維持拒絕；CC 文件寫的是會話沿用原模型，兩者不同。
- CC 會先把被擋的家族別名換成清單內同家族的最新版本；依裁決不納入，已在 FR-175-11 (c) 註明。
