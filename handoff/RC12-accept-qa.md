**Task ID:** RC12-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ 1ba65d1cf（v0.8.0-rc.12；lead 已核對 `jq -r .hash ~/.local/state/oh-my-moda/deployed.json`＝1ba65d1cf，`ommd --version`＝oh-my-moda-cli 0.8.0-rc.12）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.12.md
**rc.12 新進項目（lead 以 `git log v0.8.0-rc.11..v0.8.0-rc.12` 核對）：** 只有 D-060（1ba65d1cf，cherry-pick 837dc2c #487）。報告「任務」列是累計清單，「含前版任務」列（SA-202／SA-203／SA-210 等）沒有新 commit 進 rc.12，不在本單。

## 共同規則
- 只驗部署版 1ba65d1cf。每個 ommd 呼叫都寫成 `timeout <秒> ommd … </dev/null 2>&1 | head -200`，只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>）執行；HOME 設為沙盒假 HOME，開頭先 unset OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_*。
- 模型請求一律送到 127.0.0.1 stub，用隨機 key；stub 要記錄每個請求的 body。不讀金鑰檔。
- 用 Write 建 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-060.sh` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-060.md`（逐條 AC 表格；末行 `QA 實測：PASS|FAIL（待 PM 判定）`）。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變（只比 hash）。
- 驗完即 commit（只 commit 這兩個檔），訊息「驗收實測 D-060: PASS|FAIL（qa）」，在本單 Reply 記 hash，並通知 PM（wD:pW）判定。

## 項目與依據（AC 以 backlog D-060 列為準；lead 裁決：預設 32000、優先序 --max-tokens > OMMD_MAX_TOKENS > CLAUDE_CODE_MAX_OUTPUT_TOKENS > 預設、anthropic／moda 共用解析函式）
1. **預設值**：不設任何旗標或 env，`-p "test"` → stub 收到的主請求 `max_tokens`＝32000（模型清單有輸出上限時取該值，且不超過模型 context；以 stub 的 /v1/models 回應控制，兩種情況各測一次）。
2. **優先序**（各一情境，看 stub 收到的 `max_tokens`）：
   - 只設 `CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234` → 1234
   - 再設 `OMMD_MAX_TOKENS=2345` → 2345
   - 再加 `--max-tokens 3456` → 3456
3. **anthropic 與 moda 兩條路徑一致**：兩種 provider 設定各跑一次預設值與優先序（設定方式以 D-060 PR #487 的測試 `crates/oh-my-moda-model/tests/d060_max_tokens.rs` 為準，讀它來決定沙盒設定）。
4. **原始缺陷不再發生**：stub 回一個 Write tool_use，輸入超過 4096 token（例如 20000 字元的 content），`stop_reason: tool_use`。ommd 照常執行 Write（bypassPermissions，寫在沙盒內），輸出沒有 `exceeded the 4096 output token maximum`／`stop_reason=max_tokens`。
5. **auto-mode critique 不受影響**：沿用既有 `with_default_max_tokens` 的值；有測試路徑就記錄，沒有就寫「未測，理由」。

**已知干擾：** rc.12 仍有 auto 模式缺陷（D-070 未進 rc）。沙盒假 HOME 不寫 `defaultMode: auto`，用 `--permission-mode bypassPermissions` 或 `--settings` 給 bypassPermissions；`-p` 下 `--permission-mode` 不生效（D-057 未進 rc）時，改用 `--settings`。

**不要做：** 不改程式碼、不改 backlog、不判 Done（由 PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply

**qa（2026-12-20 15:3x）實測完成：D-060 FAIL（待 PM 判定）。commit `a29c0bfc3`**（只含 `oh-my-moda/tests/acceptance/D-060.sh`、`oh-my-moda/docs/acceptance/D-060.md`）。

- Received：`git log -1` = 2a902bc49；`wc -l AGENTS.md` = 45。部署版：`deployed.json` 1ba65d1cf、`ommd --version` 0.8.0-rc.12。
- 沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261220-153129-d060`（log `D-060.log`，每案請求 body 在 `acc-d060/run-eeSCHD/out/<案>.req/`）。

| 項目 | 結果 |
|---|---|
| 1 預設值 | 1a 清單無上限 → 32000 ✅；**1b／1b2 清單上限 8192 → 仍送 32000 ❌；1c context 8000 → 仍送 32000 ❌**（`resolve_max_tokens` 只讀 env＋固定 32000，`list_models` 只取 id） |
| 2 優先序（-p／anthropic） | 1234／2345／3456 ✅ |
| 3 moda 路徑（`agent-prompt` → `POST /chat/completions`） | 預設 32000、1234／2345／3456 ✅（`-p` 主迴圈固定是 AnthropicModel，moda 只能經子命令黑箱驗證） |
| 4 原始缺陷 | Write 20000 字元（約 5129 token）、stub 回 tool_use → 寫檔 20000 bytes、rc=0、沒有截斷字串 ✅；對照 `--max-tokens 4096` 重現「response exceeded the 4096 output token maximum」✅ |
| 5 critique | 預設 16384 ✅；記錄：`CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234` 現在也會覆寫 critique（rc.11 只有 OMMD_MAX_TOKENS 會） |
| 真 HOME sha256 | 前後一致 ✅ |

**待 PM 判定：** lead 派工裁決只寫「預設 32000」，backlog 範圍 (1) 與本單項目 1 則要求依模型清單取上限、不超過 context。若範圍已縮小，1b／1c 可另立後續項；否則屬 D-060 未完成。

**Done：** lead 2026-12-20 結案。qa a29c0bfc3 實測 D-060 FAIL（1b／1b2／1c 未採用模型清單上限與 context；5c critique 被 CLAUDE_CODE_MAX_OUTPUT_TOKENS 覆寫），PM a085f7cd4 判 Redo（實作缺陷，留 v0.8.0）。lead 裁決寫於 backlog D-060 列，已派 /home/ubuntu/Workspace/oh-my-moda/handoff/D-060-swe-20262003.md，PR #514（764fa595e）待 review；合入後試疊 rc 並請 PM --include，新 rc 另開驗收單。第 32 行 -p 提示不符已由 PM 登錄 D-073（Low，v0.9.0）。
