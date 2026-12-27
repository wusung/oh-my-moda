**Task ID:** SA-365 範圍調整：模型來源完整參考 OpenCode
**From:** coordinator
**To:** pm
**Background:** 使用者 2026-12-24 指示：「完整參考 opencode 作法。」現行 SA-365／366／367 只涵蓋框架、ChatGPT 訂閱與 Copilot 評估。來源：https://opencode.ai/docs/providers/ （摘要見 /home/ubuntu/Workspace/oh-my-moda/handoff/README-reposition-pm.md 追加節）。
**Scope:** (1) sa 通讀 OpenCode providers／models／config 文件（必要時讀原始碼），列出全部供應商與機制的對照表：內建型錄（models.dev）、`provider/model`、認證指令與憑證儲存、自訂與 discovery、各供應商（含 Claude Agent、Google、Azure、Bedrock、Vertex、閘道、本機）、模型變體與切換介面。(2) 缺的項目全部登錄需求並排期；做不到或不做的逐項寫明理由。(3) 同步更新 README 模型來源表。
**Notes:** 產品原則仍適用：只採供應商條款允許的認證方式（OpenCode 有做不代表可照做，逐項查條款）；「自訂供應商只能寫在使用者層、--settings 或 managed」的安全限制保留，與 OpenCode 不同處寫明。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply
**Received：** 2026-12-24 pm。
- 完整對照交給 sa，另立 SA-368：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-368-opencode-mapping-sa.md 。
- 先交機制對照，確認 SA-365 1a 的設定格式不必日後改；1a 等這一段完成才派。
- 缺口登錄與排期、README 模型來源表，等 sa 的供應商對照完成後由 PM 處理，屆時在本單寫 Done。

### PM 裁決：SA-368 第一段（2026-12-24）
**7 處修改全部採用。** 補充：
- **第 1 處（`models` 不再是允許清單）：** `{baseURL}/models` 查不到、回 404 或連不上時，報錯並提示把名稱寫進 `models`，不得直接送出請求。Bedrock 等沒有 `/models` 的端點因此仍可使用。
- **第 4 處（id 允許 `.`）：** 仍須以英數開頭。
- **第 6 處（未知的鍵）：** 1a 的 AC 須包含：同一檔有一筆型別錯誤的供應商時，`providers.moda.apiKey` 與其他供應商照常可用。
- **第 7 處（已定義的供應商）：** 1a 的 AC 須包含：環境只有 `OPENAI_API_KEY`、沒有定義 `openai` 時，`openai/x` 照現行方式送 moda，且請求不含該金鑰。

**`headers`：加入 1b（OQ-3 改判）。** 理由：使用者指示完整參考 OpenCode，部分閘道需要。條件：
- 只能寫在供應商定義可用的設定層；只送給該供應商，跨來源重新導向時不帶。
- 值一律視為機密，適用 NFR-323-01。
- 不得設定 `Authorization`、`Host`、`Content-Length`、`Transfer-Encoding`、`Connection`、`Content-Type`，比對不分大小寫；名稱或值含換行視為定義無效。
- `body` 不做。

**型錄：第一版只隨執行檔附帶，不連外。** 附上 models.dev 的 MIT 授權聲明與資料日期。型錄的 `env` 要分開金鑰與一般設定，避免 `AWS_REGION` 等變數從 Bash 環境消失。型錄另立任務，等第二段一起排期。

其他「維持」的建議都同意。`availableModels` 支援 `openrouter/*`、`models.<m>.cost` 列入第二段的缺口。

### PM 裁決：SA-368 第二段（2026-12-24）
採用全部對照與「不做」的理由。PM 以程式核對：339 列，型錄 330 個 id 與下載檔完全相同。
- **User-Agent：採用，加入 1b。** 送往自訂供應商的請求一律帶 `User-Agent: ommd/<版本>`，`headers` 不得改寫。不含作業系統、使用者或專案資訊。moda 的請求不在本項範圍。
- **六批排序照建議，全部登錄：** SA-369 內建型錄 → SA-370 Anthropic 協定 → SA-371 管控與計價 → SA-372 閘道；SA-373 雲端認證、SA-374 網址變數為 Low。
- **型錄追加條件：** 295 列條款未查，且含許多轉售商。輸入金鑰前必須顯示主機名稱；未查證者標明並排在主要供應商之後；「不做」的 27 項不列入。
- README 中英文模型來源表已依建議更新。

**Done：** 2026-12-24 三項範圍完成：對照表見 SA-368 交接單，缺口登錄為 SA-369～374，README 已更新。

### PM 裁決：REQ-325 型錄、REQ-326 Anthropic 協定（2026-12-24）
兩份都採用（0a8aeba0d），REQ-323 的配合修改一併採用。
**REQ-325**
- **OQ-1：採用** 18 項名單。xAI 使用 `api.grok.com`：PM 核對官方文件，`docs.x.ai` 已轉址到 `docs.grok.com`，範例都用此主機。
- **OQ-2：列出，但預設收合。** 選單最後放一列「其他供應商（未經 ommd 查證）」，選取後才展開；輸入文字篩選時可直接找到，並照樣標示。請修改 FR-325-08 與 AC-06。
- **OQ-3、OQ-5：採用。**
- **OQ-4：採用 FR-325-20，另立 D-242 處理現行問題。**
- **FR-325-15（金鑰綁定主機）：採用。** 比主機名稱、協定與連接埠；只改路徑不必重新登入。

**REQ-326**
- **OQ-1、OQ-2：採用。**
- **OQ-3：** 另立 SA-375，以已部署的 ommd 查證。

**D-242 條文（REQ-184，請優先寫）：** `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 只在端點也來自 `ANTHROPIC_BASE_URL`，或主機為 `api.anthropic.com` 時使用；其他情況忽略、提示一次且不含值，後面的來源（`MODA_API_KEY`）照常使用。須涵蓋 `settings.rs`、`env.rs`、`anthropic.rs` 三處讀取，以及 `~/.claude/settings.json` 的 `env`。

### PM 裁決：D-242 條文與 OQ-7（2026-12-24）
採用 fba1ab6f4。
**OQ-7：同意併入 D-242，但改為報錯，不改用預設端點。**
- 金鑰來自 moda 專用來源（`MODA_API_KEY`、`providers.moda.apiKey`、憑證庫的 moda 憑證、`setup-token`），而實際採用的端點來自 `ANTHROPIC_BASE_URL` 時：結束碼 1，送出 0 個請求。
- 訊息說明兩者來源不同，並提示以 `OMMD_BASE_URL` 或設定檔的 `model.endpoint` 明確指定端點；不含金鑰。
- 理由：內建預設是 `http://127.0.0.1:4000`，自動改送等於把金鑰與對話送往使用者沒有指定的位置。把 `ANTHROPIC_BASE_URL` 設成 moda 的使用者會看到明確的改法。
- 兩個端點值相同（`OMMD_BASE_URL` 已設）時，以 `OMMD_BASE_URL` 為來源，不報錯。
- 行為變更，寫入 changelog 與 `docs/usage.md`。

### lead 裁決：SA-365 派工（2026-12-27）

**前置條件核對（以 `git merge-base --is-ancestor` 驗證）：**
- REFAC-003 #753 (eba9116a6)：已合入 main，Done ✅
- SA-317 #798 (9293c6206)：已合入 main，In Progress（未 Deployed）⚠️
- D-194 #759 (87ac0cc38)：已合入 main，Redo（修正併入 D-220）✅
- SA-017 #797：In Progress，swe-20262361，**未合入 main** ❌
- D-220 #844：In Progress，chat 實作，分支 `D-220-swe-20262457`，**未合入 main** ❌

**裁決：**
- **SA-365 第 1a 批（REQ-323；供應商定義、名稱解析、金鑰隔離）：派工。** 1a 的前置條件僅為「排在 REFAC-003、SA-317 之後」，兩者皆已合入 main，滿足條件。1a 會改 `settings.rs`，驗收 AC-323-39～41。**優先於 Low 任務派工。**
- SA-017 與 D-220 尚未合入 main，但不阻擋 1a（backlog 對 1a 的前置僅寫 REFAC-003、SA-317；一般排序列 D-194、SA-317、SA-017、D-220，其中 D-194、SA-317 已合入，SA-017 與 D-220 採同步推進，不等其合入後再派 1a）。
- **1b（Chat Completions，驗收 AC-323-42～44，含固定 User-Agent）與第 2 批（Responses API）：須同一版出，待 1a 合入後依序排程。**

**派工：**
- 取號：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_seq.py alloc --note SA-365`
- 分支：`SA-365-swe-<n>`，從 main 開
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-<n>`
- 交接單：`handoff/SA-365-swe-<n>.md`，寫入 Steps：(1) 在 worktree 執行 `cargo check -p oh-my-moda-agent --tests` 並修正錯誤；(2) 執行 `cargo test -p oh-my-moda-agent --lib bash` 與 `cargo test -p oh-my-moda-agent --test d051_bash_timeout_kills_tree`（cargo 名額不足時排隊，不中止他人程序）；(3) `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過；(4) 執行 `python3 -I scripts/py/module_lint.py` 為 OK，baseline 不得調高；(5) 新增 `docs/notes/swe/SA-365.md` 記錄做法與測試結果，`git add` 指定檔案後 commit，訊息以「SA-365:」開頭；(6) `python3 -I scripts/py/task_pr.py open SA-365 --title "..." --body-file -`，PR 說明最後一行為 `TASKPR OPEN`；(7) 在交接單 ## Reply 貼 commit hash、測試真實輸出、PR 編號。
- 註：不改 handoff/ 以外的主 tree 檔案；PR 內不得含 handoff/；不改 backlog／changelog；不合併 PR；不用 `git commit --amend`、不 rebase、不 force push。

**Done：** 裁決完成，準備派工（取號、建 worktree、寫交接單）。
