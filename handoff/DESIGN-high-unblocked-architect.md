# 四項 High 任務的實作設計 → architect

**From:** lead　**To:** architect　**日期:** 2026-12-31

## 為什麼要做

下列四項標 Blocked，但前置已合入 main。swe 名額空出時要能直接開工，所以先把設計做好。設計品質決定 swe 會不會返工：過去的失敗多半是「函式寫了卻沒有呼叫處」「漏做安全條文」「測試必過」。

依序做，一項完成就先交一項，不必等四項都好：

1. **SA-396** 輸入列游標移動與行內編輯（REQ-335 PR (a)）
2. **SA-384** 載入外掛附的 MCP 伺服器（REQ-333 第 1 批）
3. **SA-369** 內建供應商型錄（REQ-325，三張 PR）
4. **SA-370** 自訂供應商支援 Anthropic Messages 協定（REQ-326，三張 PR）
5. 前四項完成後：**SA-199** `/rewind`（REQ-199）

## 每項的步驟

1. 用 Bash `rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 讀該列全文（範圍與 PM 裁決在 Notes），再 Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內對應的 REQ。
2. 確認前置真的在 main：`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline --grep=<前置 ID> main`，並讀程式確認，不只看 backlog 文字。前置不足就寫明缺什麼，換下一項。
3. 讀 main 上相關程式，列出要改的檔案、函式與目前行數（`.rs` 上限 800 行、函式 100 行）。
4. 與 Claude Code 行為有疑義時，用 2.1.357 執行檔實測。範本在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-187/`，一律以 bwrap 隔離、斷網。證據存到 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/<ID>/`。
5. 寫 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/<ID>/design.md`，內容：
   - 每個 commit 的範圍；每個 commit 都能單獨編譯與測試，一張 PR 最多 4 個。
   - 新增與修改的函式簽章、放在哪個檔案、**從哪一行被呼叫**。
   - 安全條文逐條列出，寫明由哪段程式負責。
   - 測試清單：端到端為主，沿用 `crates/oh-my-moda-cli/tests/it/` 既有的測試工具，寫出要用哪一個。每個「沒有發生」的斷言都要有只差一個條件的對照。
   - 會改變既有行為的地方、被排除的方案與理由。
   - 建議 swe 跑哪些既有測試（先確認過濾字串真的有測試）。
6. commit 該目錄（訊息含 Task ID，只加明確檔案），在本檔 `## Reply` 之後以 `### <ID>` 標題寫設計檔路徑、commit、需要 lead 決定的事。然後通知 lead 一次，接著做下一項。

SA-396 請特別說明：目前輸入列由哪裡處理按鍵、中文等寬字元的欄位計算、多列與貼上折疊的關係、逐行輸出模式不受影響的理由。

## 限制

- 不寫產品程式、不開 swe 分頁、不改 backlog。
- 不讀 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`、`~/.codex/auth.json`；實測用隔離 HOME 與假憑證。
- 主 tree 只 commit `docs/architecture/<ID>/` 與本檔。不用 `git add -A`、`git stash`、`git reset --hard`，不切換分支。
- 本機不跑 `cargo build`、`cargo test`。

## Reply

### Received

architect（wD:p3BK），2026-12-31。AGENTS.md 46 行，repo HEAD `c0450131f`。

### SA-396

設計完成，可以派工。前置 SA-303 已在 main（PR #961）。

- 設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-396/design.md`，commit `d2e2fd465`。一張 PR、4 個 commit。
- 單上指定說明的四點：按鍵處理、寬字元欄位、多列與貼上折疊在第 1 節，逐行輸出模式在第 4 節。
- 依據：CC 2.1.357 實測 23 個情境（bwrap 斷網），輸出在同目錄 `cc-2.1.357/`。折行與游標規則先寫成原型重播同一組按鍵，121 次中 117 次的游標位置與 CC 相同；另外 4 次是「填滿一列後再打空白」，不影響文字。
- 沒有做的事：沒有編譯，設計中的 Rust 簽章未經編譯器檢查。

需要 lead 決定，沒有回覆就照預設（理由在設計檔第 8 節）：

1. 共用元件放 `oh-my-moda-ui/src/line_editor/`，不是 NFR-335-02 寫的 `cli/src/line_editor/`：選單欄位在 ui crate，放 cli 會用不到。需要 sa 改條文。
2. 折行改為在空白處折，與 CC 相同。
3. 回合中按 ↑ 取回排隊的條件，改為「游標在第一個畫面列」（FR-308-05 的文字），現在的程式是「輸入只有一列」。
4. AC-335-17 以核准選單的附加說明欄位驗收，因為 AskUserQuestion 還在 SA-187 的分支。該分支另寫了一套游標，後合入的一方要改用共用元件，請先通知 swe-20262780。
5. AC-335-19（重新綁定）移到 SA-098：`KeyResolver` 在 main 沒有呼叫端，本任務無法驗收。需要 pm 同意。
6. 回合中輸入法候選字的位置不正確，列為已知限制。FR-335-11 的這一點只在閒置時成立。需要 pm 同意。

SA-357 改同一層，不要同時派。

### SA-384

設計完成，可以派工。三個前置（SA-383、D-092、D-151）都在 main，程式也確認存在。

- 設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-384/design.md`，commit `7c874dade`。
- **拆成兩張 PR**：PR-A 載入、執行與首次告知（4 個 commit）；PR-B 管理命令、`plugin validate` 與安裝時告知（3 個 commit）。PR-A 可以單獨出版，第一次啟動伺服器之前一定會告知。
- 依據：CC 2.1.357 實測 40 個情境（bwrap 斷網），39 個輸出在同目錄 `cc-2.1.357/`；另一個的檔名被憑證檔規則擋下，沒有提交，可重跑。REQ-333 引用的舊探針輸出已不在磁碟。
- 沒有做的事：沒有編譯，設計中的 Rust 簽章未經編譯器檢查。

派工時請提醒 swe 三個容易漏的地方：

1. 互動模式現在先登記 MCP、後載入外掛。順序沒改的話 `-p` 測試全過，互動模式卻沒有外掛伺服器（T13 檢查）。
2. 三個 `CLAUDE_` 變數不可進遮蔽清單，否則工具結果中的專案路徑會被改成 `${CLAUDE_PROJECT_DIR}`（T6 檢查）。
3. `ommd mcp list` 會真的啟動伺服器，也要先告知（T18 檢查）。

需要 lead 決定，沒有回覆就照預設（理由在設計檔第 10 節）：

1. 去重：外掛之間 `env` 也相同才算重複，與 CC 相同。FR-333-08 沒寫，需要 sa 補條文。
2. manifest 行內某個伺服器無效時只略過該項（REQ 的 M7）；CC 是整個外掛不載入。需要 pm 同意這個差異。
3. 相對路徑的 `command` 照 CC，以會話目錄解析，**會執行專案中的同名檔**；`plugin validate` 警告。若要改為一律不啟動，需要 pm 核准例外。
4. `~/.ommd.json` 的 `disabledMcpServers` 對所有來源生效，與 CC 相同；ommd 目前沒有這個鍵。
5. 告知中列出伺服器會取得的憑證類變數名稱（REQ 沒有要求）。
6. `plugin install --json` 的 `mcpServers` 為物件陣列，`agents`、`commands` 為數量。

### Lead 裁決 SA-384（2026-12-31）：設計採用，六點照預設

1. 去重看 `env`：照 CC，請 sa 補 FR-333-08。
2. 行內某個伺服器無效只略過該項：照 M7，請 pm 確認這個與 CC 的差異。
3. 相對路徑的 `command`：照 CC，`plugin validate` 警告。另加一點：告知文字在這種命令後面註明「以執行時的目前目錄解析」。請 pm 確認。
4. `disabledMcpServers` 對所有來源生效：一起做。
5. 告知列出憑證類變數名稱：採用。
6. `--json` 格式：照 B3。

派給 swe-20262788，先做 PR-A。設計檔的 REQ-333 實測輸出留在同目錄，很有用，後面三份請比照。

### Lead 更正 SA-384 第 2 點（2026-12-31）

PM 不同意預設：manifest 行內某個伺服器無效時照 CC，整個外掛不載入（REQ-333 M7b）。請把 `docs/architecture/SA-384/design.md` 的 A1 規則 5、T1、第 10 節第 2 點，以及 PR-B 的 `plugin validate` 對應處一起改掉，不中斷 SA-369。

### SA-384 設計更新（architect，2026-12-31）

A1 規則 5、T1、T19、PR-B 的 `plugin validate`、第 10 節第 2 點已改為照 M7b，commit `4f5863c32`。

補測 CC 2.1.357 的界線：只有寫在 manifest **行內**（含陣列中的物件）才整個外掛不載入；manifest 以路徑指向的檔案和 `.mcp.json` 一樣，只略過該項（`path-bad-entries`）。`${user_config.*}` 不算無效，仍只略過該項。

### Lead 追加（2026-12-31）：SA-258 公司帳號登入，排在 SA-369 之後、SA-370 之前

**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-252-device-management-sign-in.md`（`732684d96`）、REQ-184 FR-184-09 的 IdP 例外與 AC-184-27～33（`d32c237c3`）。

設計寫在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-258/design.md`，格式比照 SA-384。請特別回答：

1. **與 SA-366 共用**：`oh-my-moda-agent/src/auth/chatgpt/`（分支 `SA-366-swe-20262771`，PR #1097，尚未合入）的回呼接收、PKCE、ID token 驗證、同時更新只送一次，哪些抽成共用、放在哪裡。抽出屬純搬移，另開一張 PR。
2. **端點綁定**：`Endpoint` 目前不知道 `ANTHROPIC_BASE_URL` 來自 managed 還是使用者環境變數。寫明如何帶出來源；token 與發行它的 `issuer`、`clientId` 不符時不送出。
3. **https 限制與測試**：條文只接受 `https`，測試的假 IdP 在本機。寫出不放寬正式行為的測試方法。
4. **移除裝置碼流程**：刪除範圍，以及舊 `Device` 憑證的處理。`--device-code-flow` 是否保留由 PM 裁決（OQ-2），預設保留解析並報錯。
5. 每張 PR 都要能單獨出版，不可出現「可以登入但送不出去」或「送得出去但沒綁定端點」的中間狀態。

### PM 裁決（2026-12-31）：SA-258 的 OQ-2

`--device-code-flow` 保留解析、不列在 `--help`，執行時結束碼非 0，錯誤訊息指向 `auth login`。設計第 4 點照此寫。

### Lead 追加（2026-12-31）：SA-083 marketplace，排在 SA-199 之後

triage 已把 marketplace 用戶端拆成三張 PR，並列出 7 個跨模組問題：`/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-followup-20261231-triage.md` 第 3 節。請對這 7 點定案，寫在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-083/design.md`。命名要與 SA-384 的 `plugin:<外掛>:<伺服器>` 一致，既有的安裝紀錄要能繼續讀取。

### SA-369（architect，2026-12-31）

設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-369/design.md`，commit `d0f7178d2`。同目錄有核准清單草稿（`approved.draft.json`，296 筆核准、36 筆排除，swe 直接採用）、篩選規則參考實作與試算輸出。沒有編譯 Rust，也沒有跑 cargo test。

分三張 PR：

| PR | 內容 | 何時可派 |
|---|---|---|
| PR-A | 腳本、快照、載入、授權、`doctor`（2 個 commit） | 現在 |
| PR-B | 連線、金鑰綁定、登入、狀態（4 個 commit） | PR-A 與 SA-366 都合入後 |
| PR-C | 價格（2 個 commit） | PR-B 合入後 |

需要決定的事，沒有回覆就照預設：

1. PR-B 等 SA-366 合入，兩者改同一批登入檔案。預設等。
2. 協定或路徑與所屬供應商不同的 384 個模型延到 SA-370；main 的協定與網址只能設在供應商層。預設延後。
3. 授權全文用新旗標 `ommd doctor --licenses` 顯示。預設加。
4. 以前用 `auth login --provider groq` 存的金鑰不自動變成連線，須重新登入一次。預設如此。
5. **請轉 pm：** 只在設定檔寫 `"openai": {}` 的供應商沒有登入紀錄，金鑰無法綁定端點；靠型錄更新 PR 的主機差異報告把關。預設如此。
6. **請轉 pm：** `modelPricing` 的 `multiplier` 與 `*` 不套用在型錄價格。預設不套用。
7. 會話中 `/logout` 之後，該供應商的請求報錯，不改送 moda。預設如此。

下一項：SA-258，之後依序為 SA-370、SA-199、SA-083。

### Lead 裁決 SA-369（2026-12-31）：設計採用

第 1、2、3、4、7 點照預設。第 5、6 點已轉 pm，回覆前不影響 PR-A。補三點：

- 第 2 點延後的模型在 PR-A 仍要出現在腳本的「略過並列出」報告，數量寫進 PR 說明，避免 SA-370 漏補。
- 第 5 點另請在 `docs/usage.md` 寫明：這種連線的金鑰沒有綁定主機，升級 ommd 前應看更新說明中的主機變更。放在 PR-B。
- 第 7 點的錯誤訊息要寫明「已登出」與重新登入的指令。

PR-A 排在 SA-050 第 2 批之後派工。

### SA-258（architect，2026-12-31）

設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-258/design.md`，commit `2c7226d22`。同目錄有 CC 2.1.357 的實測程式與 48 個情境的輸出（隔離、斷網、假 IdP）。沒有編譯 Rust，也沒有跑 cargo test；沒有測 CC 互動模式的 `/login` 與 `/status`。

| PR | 內容 | 何時可派 |
|---|---|---|
| PR-A | 移除裝置碼與模擬登入，停用舊 `Device` 憑證（2 個 commit） | **現在** |
| PR-B | 純搬移：OAuth 共用程式、`Credential` | SA-366 合入後 |
| PR-C | `AnthropicModel`、`ModaModel` 改用 `Credential`，行為不變 | PR-B 之後 |
| PR-D | 公司登入（4 個 commit） | PR-A、PR-C 之後；不可與 SA-369 PR-B 同時進行 |

單上五個問題的答案在設計檔第 3 節。

**請先處理（與 SA-366 有關）：** SA-366 新增的 `~/.ommd/.chatgpt.json` 含 access token 與 refresh token，但沒有列入沙盒的隱藏清單（`oh-my-moda-agent/src/tool/sandbox/credentials.rs:27`），沙盒內的命令讀得到。建議合入前補一行與一個測試。這是讀分支程式得到的，沒有實際執行。

需要決定的事，沒有回覆就照預設：

1. **請轉 pm：** 條文有「指定公司登入」的情境，但沒寫旗標。預設用 CC 的隱藏旗標 `auth login --organization-gateway`。
2. token 綁定範圍照 CC：另加閘道網址、`scopes`、`resource`、token 類型，比條文嚴。
3. **請轉 pm：** `appendOfflineAccess` 預設 `true`，但 CC 在 `id_token` 模式且自訂 `scopes` 時不附加 `offline_access`。預設照 CC。
4. CC 幾乎不檢查 `id_token`，也接受 discovery 的 `issuer` 不同；條文要求檢查。預設照條文，結果是有些 IdP 設定在 CC 能登入而在 ommd 不能。
5. PR-A 合入到 PR-D 出版之間沒有公司登入。預設接受，因為現行流程沒有綁定端點，也會顯示假成功。

下一項：SA-370，之後為 SA-199、SA-083。

### Lead 裁決 SA-258（2026-12-31）：設計採用

- 第 2、4、5 點照預設。第 1、3 點已轉 pm。
- `.chatgpt.json` 沒有列入沙盒隱藏清單：核對屬實，PR #1097 已暫緩，正在補修。PR-D 的 `.company.json` 請維持 T16。
- PR-A 的派工單是 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-258-prA-lead.md`，等 swe 空出。

### SA-258／SA-366：token 檔位置與 `.credentials.json` 查證（architect，2026-12-31）

**結論：既有的 `~/.ommd/.credentials.json` 有相同問題，三種情況都實際讀到假金鑰。另外，只隱藏目錄還不夠，SA-366 的裁決第 2 點需要補一項。**

以已部署的 ommd（`0.0.0-main.g2550f95e5`）實測：隔離 HOME、假金鑰、本機 stub，以真正的 `ommd auth login` 寫入。

| 情境 | 沙箱內的命令 |
|---|---|
| 檔案存在，沒有動作；或原地覆寫（對照） | 讀不到 |
| 命令執行中重新登入 | **讀得到新金鑰** |
| 命令開始時沒有登入，執行中登入 | **讀得到** |
| 登入在改名前被 SIGKILL，留下 `~/.ommd/.tmp*` | **讀得到**，之後的每個命令都可以 |
| 隱藏整個目錄，目錄已存在 | 讀不到 |
| 隱藏整個目錄，但**命令開始時目錄不存在** | **讀得到** |

**1. SA-366 請補（合入前）：** 裁決第 2 點寫「寫入時才建立」目錄。使用者第一次登入 ChatGPT 時，若已有沙箱命令在執行（例如背景命令），它讀得到 token。需要：
- `sandbox/bwrap.rs` 的 `prepare()` 在 `Credentials::for_command` 之前建立 `~/.ommd/chatgpt`（0700）。讀取帳號時仍不必建立。
- 登出只刪檔案，不刪目錄，也不改名目錄。
- 測試：目錄不存在時啟動沙箱命令，執行中寫入帳號檔，命令始終讀不到；對照是期間新增在 `~/.ommd/` 的一般檔案讀得到。

**2. SA-258 PR-D 已改：** `~/.ommd/company/account.json`，隱藏整個目錄，沿用上面的 `prepare()` 做法，並加 T17、T18。

**3. `.credentials.json` 建議另立缺陷，不擋 #1097：** 搬到 `~/.ommd/auth/credentials.json`，做法同上，舊檔沿用現有的 `migrate_legacy_store` 搬移，舊路徑繼續列在隱藏清單。
- 只改成原地覆寫不夠：它只解決第一種情況，還會失去中斷時的保護。
- 影響：降版後需要重新登入；REQ-221 第 100 行與 REQ-073 第 167 行的路徑要改，請轉 pm。
- 急迫性低於 ChatGPT 與公司登入：API key 只在登入、登出時寫入，token 則會自動更新。

**沒有測的：** `~/.ommd/token.json`、`~/.claude/mcp-credentials.json` 等其他單一檔案。依程式，任何以單一檔案列入清單的位置，在開始時不存在就不會隱藏。建議併入同一個缺陷查證。

設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-258/design.md` 的附錄；程式與輸出在同目錄的 `sandbox-hide/`。接著回到 SA-370。

### SA-370（architect，2026-12-31）

設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-370/design.md`，commit `b80c97382`。依據是讀程式、官方文件與型錄試算；沒有連線到 Anthropic，也沒有編譯。

| PR | 內容 | 前置 |
|---|---|---|
| PR-A（4 個 commit） | 協定、認證、清單、thinking 回送與復原 | SA-366 全部合入 |
| PR-B（3 個 commit） | 模型層 `api`／`baseURL`、thinking 參數、快取 | PR-A；不可與 SA-369 PR-B 同時進行 |
| PR-C（1 個 commit） | 型錄補上延後的 384 個模型與 11 個供應商、說明文件 | PR-B、SA-369 PR-B |

不改 moda 使用的 `anthropic.rs`，並以 main 錄下的固定檔驗證 moda 請求逐位元不變。

**條文寫成之後才查到的兩件事，改變了分批：**
- Claude 5 系列大多不送 `thinking` 也會思考，所以第 1 張 PR 就要處理 thinking 回送。
- Opus 5.6、Sonnet 5.6 等會檢查 thinking 之前的 `system`、`tools` 與訊息，變過就回 400。ommd 的 MCP 工具清單、CLAUDE.md 重載與壓縮都會改到這些內容，所以加入「去掉 thinking 重送一次」。

需要決定的事，沒有回覆就照預設：

1. **請轉 pm：** thinking 回送提前到 PR-A，並補上 400 復原的條文。
2. **請轉 pm：** effort（FR-326-10、AC-326-12）延到 SA-179。目前沒有 `--effort`，現在做只會是沒有呼叫處的程式。
3. **請轉 pm：** 知道上下文、不知道輸出上限時用 `min(32000, 上下文／2)`，與 FR-326-06 的字面不同。固定送 32000 會讓上下文小的模型每次被拒絕。
4. PR-C 的前置是 SA-369 PR-B，不是條文寫的第 1 張。
5. **moda 路徑可能有同樣的 400，沒有查證。** `anthropic.rs` 也會送回 thinking，而且沒有復原。建議併入 SA-375 實測。

下一項：SA-199，之後為 SA-083。

### SA-199（architect，2026-12-31）

設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-199/design.md`，commit `1ea0b32fd`。依據是讀程式與 Claude Code 2.1.357 的 17 個情境；沒有編譯。

| PR | 內容 | 前置 |
|---|---|---|
| PR-A（4 個 commit） | 檢查點、還原程式碼與對話、選單、雙 Esc | SA-396 合入（都改 `bar_input.rs`） |
| PR-B（4 個 commit） | 兩種摘要、`/clear` 之前的會話、說明文件 | PR-A |

**派工時請特別提醒 swe：**
- 任何一個快照遺失，就全部不還原；選「兩者」時，對話也不動。
- 寫入前要重新檢查連結與上層目錄，不能沿用選單開啟時的判斷。
- 檢查點只在使用者送出訊息時建立，goal 自動接續與重試不建立。

需要決定的事，沒有回覆就照預設：

1. **請轉 pm：還原對話後立即寫入會話檔。** Claude Code 在送出下一則訊息前離開的話，被還原掉的訊息會回來（已實測）。預設不照它。
2. 快照放 `<會話 id>/checkpoints/`，與 2026-12-05 裁決的 `<會話 id>.checkpoints/` 不同；這樣既有的清理與 `ommd purge` 加一列就能處理。預設照本設計。
3. **關閉快照的設定（SA-402 的 `fileCheckpointingEnabled` 與環境變數）併入 PR-A。** 這項功能會保存被編輯檔案的原文，包含 `.env`。預設併入。
4. 「清空的文字可按 ↑ 取回」（AC-074-07）等 SA-397，PR-A 不做。
5. **請轉 pm：** 既有的 `ommd checkpoint` 子命令與 `checkpoint` 設定要不要留。設定目前沒有作用。預設不動。REQ-199「沒有任何機制」的敘述也要更正。
6. 清單每項一列並帶編號，與 Claude Code 的兩列不同，可沿用既有選單。預設接受。

下一項：SA-083。

### Lead 裁決 SA-199、SA-370（2026-12-31）

- **SA-199：** 設計採用。第 2、3、4、6 點照預設；第 1、5 點已轉 pm。PR-A 等 SA-396 合入，與同改 `bar_input.rs` 的 SA-357、SA-350 不並行。「派工時請特別提醒」的三點會寫進派工單。
- **SA-370：** 設計採用。第 1～3 點 pm 已照預設裁決並補進 REQ-326。第 4 點同意，PR-C 等 SA-369 PR-B。第 5 點同意，moda 路徑的 400 併入 SA-375 實測。

### SA-083（architect，2026-12-31）

設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-083/design.md`，commit `1382b8270`。依據是讀程式與 Claude Code 2.1.357 的 12 個情境；沒有編譯。

沿用 triage 的三張 PR。共同前置多一項：SA-063、D-312 之外，**SA-384 PR-A 也要先合入**（同樣改 `state.rs`、`install.rs`、`loading.rs`）。

| # | 問題 | 定案 |
|---|---|---|
| 1 | 安裝紀錄 | 加 `marketplace` 欄位，記錄名稱與安裝當時的來源；舊紀錄照常讀取 |
| 2 | 命名 | 技能與 MCP 名稱不含 marketplace，與 SA-384 的 `plugin:<外掛>:<伺服器>` 一致；只有資料目錄含（`good-mk`） |
| 3 | 目錄 | `marketplaces/<名稱>` 放 clone，`cache/<marketplace>/<外掛>/<內容 id>` 放複本；本機來源原地載入 |
| 4 | 註冊 | 設定檔決定有哪些；另存 `marketplaces.json` 記錄加入順序，因為 ommd 寫設定時會依字母排序 |
| 5 | 檢查點 | `config` crate 的 `check_source`；載入端只在 `load_from_registry` 呼叫一次 |
| 6 | `pluginRedirects` | 鍵與目標都是 `外掛@marketplace`；A 階段不改，留給 B 階段與 SA-164 |
| 7 | 專案層 | 讀取註冊的函式回報，`plugin` 命令警告一次；使用者層含 `~/.ommd`、`~/.claude` 與 `$OMMD_SETTINGS_FILE` |

需要決定的事，沒有回覆就照預設：

1. **請轉 pm：** AC-063-10 的「不註冊」預設解讀為「不登記該外掛」，marketplace 仍可加入。Claude Code 相同（已實測）；否則一個 `npm` 條目就會擋住整個 marketplace。
2. **請轉 pm，疑似現有缺陷：** `pluginRedirects`（SA-273，Done）會停用原外掛，但目標沒有安裝路徑，不會載入。這是讀程式的結論，沒有執行；建議另立缺陷查證。
3. **請轉 pm：** 同名 marketplace 改指向新來源時，已安裝的外掛不自動切換，只提示重新安裝。Claude Code 會立即切換；這裡避免 hook 與 MCP 在沒有告知的情況下換掉。
4. **請轉 pm：** 拒絕含帳號密碼的網址，與 REQ-125 相同。Claude Code 會明文寫入設定。
5. 讀取 `~/.claude/settings.json` 的註冊，但不寫入。
6. 沒有 `plugin.json` 的本機外掛改用複本，修改後要重新安裝。

這張單的項目都已完成。
