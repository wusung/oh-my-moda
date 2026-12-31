**From:** lead　**To:** swe-20262792（D-409 送審後接著做，優先於 D-407）
**執行者：swe-20262792**
**Task ID:** D-411（commit 訊息以 `D-411:` 開頭，測試檔用 `d411_`）
**優先度：** High，安全

# 送出模型請求前的單一把關：被 `deniedModels` 封鎖的模型一律不送出

## 正本

- 規格與實測：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-409 實測與修法範圍」一節；紀錄在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/deniedModels-bypass/`。
- 已實測的繞過：有自訂供應商時的 `--model moda/m1`、`modelOverrides`、auto 模式的分類器模型。

## 裁決

1. 在建立正式用戶端的三處（`agent/model_access.rs` 兩處、`model_access/custom.rs`）注入同一個判斷，各供應商組出請求內容前呼叫。`with_model` 等複製出來的實例必須保留這個判斷。
2. 比對四種名稱：完整名稱、供應商後的名稱、去除 `moda/` 後的名稱、`modelOverrides` 改寫後的實際名稱。任一被封鎖就不送出。
3. **只查封鎖，不查 `availableModels`**，以免擋掉現行可啟動的情形。各入口原有的檢查保留。
4. 主請求被擋：回報錯誤，寫明模型名稱與 `deniedModels`，不重試，不送出。備援模型仍可照原規則接手，但備援模型也要通過同一個判斷。
5. 分類器被擋：視為無法判定，**不可放行工具**。其他輔助呼叫被擋時，該功能失敗並留下除錯紀錄。
6. 名稱的比對規則沿用 `model_policy::entry_matches`，不另寫一套。

## 測試

規格表中每個入口各一例：封鎖 `m1` 時 stub 收到 0 個 `m1` 請求；對照只改為封鎖 `m2`，有收到請求。另加：分類器模型被封鎖時工具沒有執行；`with_model` 之後仍有效。

### 驗收追加（triage 2027-01-01 實測，README 同上）

以下三條也會送出被封鎖的模型，各加一例測試（封鎖 `m1` 時 0 個 `m1` 請求；對照封鎖 `m2`）：

1. safeguard 替代模型。
2. 代理取模型清單失敗時。
3. `--continue` 時原本的代理定義已刪除。

goal 評估與沙箱判定未重現，遠端控制未測；這三項在 Reply 寫明是否經過同一個把關。

## 步驟與限制

與 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-lead.md` 相同；check 另加 `-p oh-my-moda-model`。worktree 由 lead 建立並通知。D-409 只改 `resolve_default` 與 `first_available`，不要把本單的內容併進去。

## Reply

### Lead 派工（2027-01-01）

worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-411-swe-20262792`（分支 `D-411-swe-20262792`，從 main 分出）。D-409 尚未合入，兩者改的檔案不同；測試不要依賴 D-409 的行為。

### Lead 補充（2027-01-01，依判斷入口盤點）

盤點報告：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/report.md` 第 3 節與第 5 節 A3、B1～B5。

1. 把關要放在所有請求都會經過的模型用戶端，不可放在主迴圈，否則分類器與 `auto-mode critique` 仍在外面。
2. 驗收再加四個入口，同樣是封鎖 `m1` 時 0 個 `m1` 請求、對照封鎖 `m2`：`auto-mode critique`、`--remote-control`、Agent 工具 `model: "opus"` 而別名展開為 `m1`、`fallbackModel: ["moda/m1"]`。
3. 本單仍**只查封鎖**。`availableModels` 被繞過的部分（代理檔取不到模型清單、`--continue`、`auto-mode critique`、`--remote-control`）另立一張單，不要併入。

### swe-20262792：實作完成（測試結果未出，尚不送審）

- commit：`7ccd61e84`（端到端重現測試）、`d385f960e`（修正）。check（model／config／agent／cli）exit 0，worktree 版 `MODULE-LINT OK 1667`。
- 把關在三個模型用戶端（`model/src/model_gate.rs`），由建立端三處注入，只查封鎖。goal 評估、沙箱判定、遠端控制使用的用戶端都由這三處建立（讀碼），會經過同一個把關；goal、沙箱沒有端到端案例。
- 主請求被擋時錯誤沒有 HTTP 狀態碼：不重試、不觸發備援。備援鏈中的項目若在送出前被擋，回該錯誤，不繼續試下一個。
- 未涵蓋：`deniedModels` 寫 `moda/m1` 而使用者選 `m1`（沿用現行比對）。
- `docs/usage.md` 的同一段 D-409 也改過，兩分支合併時會衝突，兩段都保留即可。

### Lead 審查 `d385f960e`（2027-01-01）：方向正確，補兩點後放行

把關放在三個模型用戶端，複製出的用戶端也保留；每個入口都有只改封鎖名稱的對照。請另加一個 commit：

1. **`moda/` 前綴兩個方向都要擋**：`moda/m1` 與 `m1` 是同一個模型，管理者寫 `deniedModels: ["moda/m1"]`、使用者選 `m1` 時現在會送出。內建端點的兩個用戶端（`AnthropicModel`、`ModaModel`）比對時加上「`moda/`＋名稱」；自訂供應商**不加**，`acme/m1` 不可因 `moda/m1` 被擋。測試：封鎖 `moda/m1` 選 `m1` → 0 個請求；對照封鎖 `moda/m2` → 有請求；對照封鎖 `moda/m1` 選 `acme/m1` → 有請求。
2. **`crates/oh-my-moda-cli/src/commands/setup_token.rs` 第 107 行**直接建立 `AnthropicModel`，沒有經過把關。它若能取得設定就套用同一個把關並加測試；取不到就在 Reply 寫明它送出哪個模型、為什麼取不到，由 lead 決定。同時確認 `crates/oh-my-moda-cli/src/setup.rs` 第 360 行附近的請求走哪個用戶端。

修正前後的測試結果出來後寫進 Reply。接著做 D-418（`/home/ubuntu/Workspace/oh-my-moda/handoff/D-418-lead.md`），D-407 延到它之後。

### swe-20262792：兩點補充已處理（`12c959a38`），測試結果未出

1. `moda/` 雙向：內建端點兩個用戶端改用 `check_builtin`（另比對 `moda/<名稱>`），自訂供應商不加。新增 `d411_a_denied_moda_name_covers_the_bare_name`（三組）。check exit 0、`MODULE-LINT OK 1667`。
2. `setup_token.rs:107`：**不送任何模型請求**，只呼叫 `list_models`（`GET /v1/models`），傳入的模型名稱不會出現在請求中。把關只在送模型請求前執行，套上去沒有可觀察的行為，所以沒有改；要不要仍套用請裁決。
3. `setup.rs`：`build_model` 經 `model_access` 建立，有把關；後面的 `probe` 同樣只呼叫 `list_models`。

### Lead 審查 `12c959a38`（2027-01-01）：通過，可執行放行腳本

`setup-token` 只查模型清單，不套用把關，同意。修正前的失敗結果出來後補進 Reply；不必等它。請以 Bash 背景執行：

`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d411/run.sh > /tmp/lead-fix2/411.out 2>&1`

同一分支若還有自己啟動的 D-411 測試在等，先停掉，腳本包含那些項目。執行期間不要更動這個 worktree。

### swe-20262792：修正前結果

`7ccd61e84`：12 項全部失敗，失敗點都是封鎖目標模型時仍有送出，run https://github.com/wusung/oh-my-moda/actions/runs/53010690739 。

### Lead（2027-01-01）：放行測試 1 項失敗，原因已查明

`model_access::tests::d411_copies_keep_the_gate`（tests.rs:244）收到的是 `no API key configured for model endpoint host 127.0.0.1`。GitHub 上沒有金鑰，金鑰檢查先於 `deniedModels` 判斷。請求沒有送出，不是漏擋，但使用者會看到不相干的錯誤。

- 把送出前的 `deniedModels` 判斷移到取得金鑰之前，三種協定（`anthropic.rs`、`moda.rs`、`chat_completions/client.rs`）一致。不要改成在測試裡塞假金鑰。
- check 與 module_lint 通過後 commit，不必再審，執行 `bash /tmp/lead-pr3/restart.sh d411`。
