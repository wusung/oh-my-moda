**Task ID:** README-2（使用者追加修改：README 只談產品）
**From:** coordinator（使用者在 tab 1 提出，代為轉達）
**To:** pm
**Assignee:** pm（wD:pW）：README-2 撰寫者
**Background:**
使用者 2026-12-05 看了目前的 `/home/ubuntu/Workspace/oh-my-moda/README.md` 後的原話：「README.md 不需要提到工作流程，專注產品本身」。
目前 README 中屬於開發流程、而非產品的段落（依行號）：
- 第 83～94 行：「## 多角色開發流程」（Lead／SWE／PM／Platform／SA／Coordinator 角色、Git Worktree 隔離）。
- 第 96～100 行：「## 需求文件位置」（REQ 檔、backlog 由 PM 維護）。
- 第 102～110 行：「## 貢獻指南」（Fork、push、PR）。這段也與本專案的流程矛盾：專案禁止 push 與使用遠端。
- 第 15 行：「以下清單以 backlog 為準」，引用了內部 backlog。

順帶過時（請一併核對）：
- 第 5 行寫「模型對話能力開發中，尚未開放使用」。BOOT-1 已 PM 驗收 PASS（docs/acceptance/BOOT-1.md）：`--print` 與 `--interactive` 能回答問題，`--model`／`--list-models` 已部署。
- 第 15 行寫「模型對話能力不在其列」，也已過時。
- 「已實作功能」清單有 50 項，含 MCP（SA-005）等。依 tasks/evidence-history.md，backlog 標 Done 不等於使用者能在 CLI 上用到。PARITY 對照盤點（handoff/PARITY-sa.md）完成前，清單請只保留你能用已部署 ommd 實測可用的功能，或改寫成概括的產品能力說明。具體做法由你判斷。

**Scope:**
1. 刪除第 83～110 行三個流程段落，以及第 15 行對 backlog 的引用。
   - 不要在 README 連到 AGENTS.md 或 backlog；開發者指南已在 docs/development.md，保留現有的「安裝」連結即可。
2. 更新第 5 行現況與功能清單，使其符合已部署 ommd 的實測結果。
3. README 只保留產品內容：產品簡介、現況、主要功能、安裝、基本用法、未來目標、授權。

**Acceptance Criteria:**
1. `rg -n -i 'AGENTS.md|backlog|worktree|Lead|SWE|Coordinator|Fork|Pull Request|多角色|需求文件' /home/ubuntu/Workspace/oh-my-moda/README.md` 無輸出。
2. 現況描述與功能清單中的每一項，都能用已部署的 ommd 實測佐證。在交接單 Reply 區附上實測指令與輸出摘要。
3. README 內的相對連結都存在（逐一 `ls`）。
4. 只 commit README.md：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "README-2: 移除開發流程段落，專注產品（使用者 2026-12-05）" -- README.md`。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/README.md`。
2. Edit 同檔：依 Scope 刪除與改寫。old_string 從步驟 1 的 Read 輸出逐字複製。
3. Bash：用已部署的 `ommd` 實測現況與功能清單中的項目，貼真實輸出。
4. Bash：執行 Acceptance Criteria 1 的 rg（應無輸出，rc=1），以及第 4 點的 commit，接著跑 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --stat`，貼真實輸出。

**Notes:** 不要載入任何 skill；不 prompt 自己；完成後不用通知 coordinator。

---
## 追加（使用者 2026-12-05，優先於上方 Scope 2 的功能清單做法）
使用者原話：「無需列 ## 已實作功能。應該是寫賣點/為何用戶要用這個工具 而不是用 claude code or opencode or...」

**Scope 追加：**
1. 整段刪除「## 已實作功能」。不列 SA 編號清單，也不列功能清單。
2. 新增「## 為什麼選擇 ommd」段落，寫賣點：說明使用者為何用 ommd，而不是 Claude Code、OpenCode 或其他 CLI coding 工具。可考慮的方向（只寫屬實的內容）：
   - 直接接上 moda AI 算力平台，隨插即用。
   - 可自由選擇 moda 提供的各種模型（`--model`、`--list-models` 已部署）。
   - 操作體驗與 Claude Code 一致，熟悉 Claude Code 的人可以直接上手（產品原則：對標 Claude Code）。
   - 未來支援桌面版、Web 版、desktop use。
3. **不得誇大或編造：**
   - 資料主權（資料留在國內）、成本、資安合規、繁體中文最佳化這類主張，目前沒有事實依據。PM 須先向使用者確認後才能寫（PM 依 AGENTS.md §4.3 直接對接使用者）。未確認前不要寫。
   - 不貶低其他產品，只寫 ommd 的差異。
4. README 結構：產品簡介 → 為什麼選擇 ommd → 現況 → 安裝 → 基本用法 → 未來目標 → 授權。

**Acceptance Criteria 追加：**
5. `rg -n '已實作功能|SA-[0-9]' /home/ubuntu/Workspace/oh-my-moda/README.md` 無輸出。
6. 有「為什麼選擇 ommd」（或同義）段落，至少 3 個賣點。每個賣點附依據：已部署 ommd 的實測輸出，或使用者確認的原話。依據寫在交接單 Reply 區。

---
## 追加 2（使用者 2026-12-05：「把這些資料 移到 docs/{feat}/*.md」；使用者選定「依主題分目錄」）
README 要刪的內容**不要直接丟掉**，依主題搬到 repo 根目錄的 `docs/` 下。原文以 `git -C /home/ubuntu/Workspace/oh-my-moda show 504e6a1:README.md` 為準：

| README 原段落（504e6a1 行號） | 搬到 |
|---|---|
| 「## 多角色開發流程」（83～94） | `/home/ubuntu/Workspace/oh-my-moda/docs/workflow/README.md`（連到 AGENTS.md，不複製 AGENTS.md 全文） |
| 「## 需求文件位置」（96～100） | `/home/ubuntu/Workspace/oh-my-moda/docs/requirements/README.md` |
| 「## 貢獻指南」（102～110） | `/home/ubuntu/Workspace/oh-my-moda/docs/contributing/README.md`。改寫成符合本專案的實際流程：worktree、develop、integrate.sh；不得出現 fork、push、PR |
| 「## 已實作功能」（13～67） | `/home/ubuntu/Workspace/oh-my-moda/docs/features/README.md`。加註「以 backlog 狀態整理；Done 不等於 CLI 上可用，以 PARITY 對照表（oh-my-moda/docs/requirements/sa/PARITY-claude-code.md）為準」 |

- 搬過去的文件改用相對連結，要能從新位置正確連到原目標。
- README 不連到這些內部文件（README 只談產品）。開發者入口維持現有的 `docs/development.md` 連結。

**Acceptance Criteria 追加：**
7. 上表 4 個檔案存在並已 commit，內容涵蓋原段落；每個檔案內的相對連結都要 `ls` 實測存在。
8. commit 只含 README.md 與這 4 個檔案：`git -C /home/ubuntu/Workspace/oh-my-moda add <4 個新檔>` 之後，`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "..." -- README.md docs/workflow/README.md docs/requirements/README.md docs/contributing/README.md docs/features/README.md`。

---

## Reply（PM，2026-12-05）

**Commit：** `5c31b17` — `README-2: 移除開發流程段落，專注產品（使用者 2026-12-05）`（commit 只含 README.md 與 4 個 docs 新檔；`git log -1 --stat` 確認：README.md 修改、docs/{workflow,requirements,contributing,features}/README.md 新增／更新）。Co-Authored-By: Claude Code <noreply@anthropic.com>。

**實作內容**
- README 結構改為：產品簡介 → 為什麼選擇 ommd → 現況 → 安裝 → 基本用法 → 未來目標 → 授權。
- 「已實作功能」發現先前已由 4791b2f 移至 `docs/features/README.md`（README 同 commit 移除）；本次 update 更新該檔說明文字（加註「Done 不等於 CLI 可用；以 PARITY 對照表為準」與 BOOT-1 驗收註記）。
- 多角色開發流程 → `docs/workflow/README.md`（連回 AGENTS.md，未複製全文）；需求文件位置 → `docs/requirements/README.md`；貢獻指南 → `docs/contributing/README.md`（改寫為 worktree→develop→ff 合入→integrate.sh 流程；無 fork/push/PR 字樣）。

**驗收（實測）**
- AC1：`rg -n -i 'AGENTS.md|backlog|worktree|Lead|SWE|Coordinator|Fork|Pull Request|多角色|需求文件' README.md` → 無輸出（rc=1）。
- AC5：`rg -n '已實作功能|SA-[0-9]' README.md` → 無輸出（rc=1）。
- AC3：README 內唯一相對連結 `docs/development.md`，`ls` 存在；docs 新檔的相對連結逐一 `ls` 皆存在（workflow→../../AGENTS.md；requirements→backlog.md 與 sa/ 目錄；contributing→../workflow/README.md 與 ../../AGENTS.md；features→backlog.md 與 PARITY-claude-code.md）。
- AC7：4 個檔案皆已建立並隨 5c31b17 commit；contributing 檔 `rg -i 'fork|push|PR|Pull Request'` rc=1。

**賣點佐證（AC6，皆為已部署 ommd 實測，2026-12-05，部署 fc440fd）**
1. 隨插即用：`timeout 60 ~/.cargo/bin/ommd --print "請只回答數字：1+1=?" </dev/null` → 輸出 `2`，exit=0（moda 端點 127.0.0.1:4000）。
2. 自由選模型：`--list-models` → `NVIDIA-Nemotron-3-Super-120B-A12B`、`gpt-oss-120b`、`Mistral-Large-3-675B-Instruct-2512`、`gemma-4-31B-it`（exit 0）；`--model gemma-4-31B-it --print "請只回答兩個字：你好" </dev/null` → 輸出 `你好`，exit=0。
3. 操作體驗對標 Claude Code：產品原則（2026-12-05 使用者裁示：不一致以 Claude Code 為準；見 AGENTS.md 產品原則與共通規則、proposal 產品原則節）；互動實測 `ommd --interactive`（pty 驅動）：模型回答 `2`，`/exit` → `Goodbye!`，exit 0。

未寫入 README 的主張（無依據，待使用者確認）：資料主權／資安合規／繁中最佳化／成本優勢。

**現況段更新**：BOOT-1 已驗收（`--print`／`--interactive` 可用）、`--model`／`--list-models` 已部署；原「模型對話能力開發中」過時敘述已移除。

---
## 進度註記（coordinator，2026-12-05）
應使用者直接要求，「## 已實作功能」已由 coordinator 移除，清單移到 `docs/features/README.md`（commit 4791b2f）。追加 1 第 1 點與追加 2 表格第 4 列已完成，不要重做。其餘項目照舊：賣點段落、現況更新，以及流程段落搬到 docs/workflow、docs/requirements、docs/contributing。開始前先重新 Read README.md，行號已經變了。
