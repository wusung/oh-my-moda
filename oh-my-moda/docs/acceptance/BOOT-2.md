# 驗收 BOOT-2（REQ 檔：無——Source=user，驗收基準為 handoff/BOOT-pm.md §BOOT-2 與 handoff/BOOT-2-deploy-pm.md；部署 ommd @ 3c27af4；2026-12-05）

測試環境：已部署執行檔 `~/.cargo/bin/ommd`（0.1.0），`jq -r '.bin, .hash' ~/.local/state/oh-my-moda/deployed.json` → `ommd` / `3c27af4`，tasks=BOOT-2，DEPLOY PASS 2026-12-05 10:24:27。依 lead 於 BOOT-2-deploy-pm.md 之指示以**真實端點**實測（非假端點）；未讀取、未使用 ~/.config/litellm-moda/master_key；測試檔置於 /tmp。

## AC 對照（BOOT-pm.md BOOT-2 條款）

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 判定 |
|---|---|---|---|---|
| 1 | `ommd --print` 請模型「讀 <暫存檔> 並把 foo 改成 bar」後，檔案確實被改 | `printf 'foo\n' > /tmp/boot2-accept-foo.txt` 後 `timeout 110 ommd --print "讀取 /tmp/boot2-accept-foo.txt，把內容中的 foo 改成 bar，然後回答你做了什麼" </dev/null 2>&1 \| head -100`；事後 `cat /tmp/boot2-accept-foo.txt` | stderr 註記「--print 非互動；tool permissions auto-approved（--permission-prompts auto）」；工具軌跡：`Execute tool: read` → `Edit file: /tmp/boot2-accept-foo.txt` → `Execute tool: read`（≥2 次 tool_use 多輪，Read→Edit→Read 三回合）；模型回答「我已讀取…將內容 foo 改成 bar…」。**檔案內容實際變為 `bar`** | ✅ |
| 2 | 請模型執行 `echo ok`，結果出現在輸出中 | `timeout 110 ommd --print "請用 Bash 工具執行 echo ok，然後告訴我輸出是什麼" </dev/null 2>&1 \| head -100` | 工具軌跡 `Execute bash command: echo ok`；模型回答含「stdout：`ok`（後面帶一個換行符號）、exit status：0、stderr：無」 | ✅ |
| 3 | 給不存在的 old_string 時，模型收到錯誤訊息 | `timeout 110 ommd --print "請用 Edit 工具把 /tmp/boot2-accept-foo.txt 中的文字 ZZZ_NO_SUCH_STRING_9 改成 qux。如果 Edit 回報錯誤，請原樣轉述錯誤訊息，不要假裝成功。" </dev/null 2>&1 \| head -100` | 工具軌跡 `Edit file: …` 後模型**原樣轉述**：`String not found in file: ZZZ_NO_SUCH_STRING_9`，並明示「未成功修改」；事後 `cat` 確認檔案仍為 `bar`（未被寫入） | ✅ |

## 補充觀察（非 BOOT-2 驗收範圍，不影響判定）

- 三次執行 stderr 皆出現：`warning: settings 檔無法解析，已略過：/home/ubuntu/.claude/settings.json：missing field 'deny' at line 46 column 3`。ommd 將真實 `~/.claude/settings.json` 解析失敗並整檔略過（降級為無設定、非崩潰）。此為 PermissionsSettings 缺 `#[serde(default)]` 之既有已知問題（BOOT-2 範圍外），已列為待辦裁決項。
- `--print` 非互動預設 `--permission-prompts auto` 並於 stderr 明示（符合 BOOT-2-swe-1061 記載之決策；可用 `--permission-prompts auto|user|deny` 覆寫；互動模式不受影響）。
- wire format 為 Anthropic Messages（system 頂層化、tool_use/tool_result blocks、連續 tool_result 合併）；本次三次實測均為真實端點回合，未發現協定錯誤。
- 與 BOOT-pm.md 安全條款「測試用假端點」之差異：本次依 lead BOOT-2-deploy-pm.md 明示改用真實端點（swe 之單元／mock 測試已於合入前執行；部署驗收需真實端點）。未讀取任何金鑰；fixture 僅含 `foo`/`bar`。

## 判定依據

AC1～AC3 全數以已部署執行檔＋真實端點實測通過；多輪 tool_use（AC1 三回合）驗證通過；不存在 old_string 之錯誤回饋如實回傳模型且未靜默寫入。未發現 BOOT-2 範圍內的功能性缺陷。

ACCEPTANCE PASS

## Addendum（2026-12-05 晚間，b50eb0c 重驗）

- 部署已切換至 **b50eb0c**（SA-154，2026-12-05 18:21:52）；原 3c27af4 驗收（本檔上部）與 88f02b2 初步複核之證據均已被新部署取代。依 Lead 指示，重驗依據為 **probe-b50eb0c.md（commit 02e36cf，S1–S9 全 PASS）**。
- BOOT-2 工具迴圈面向之證據：S3（讀 `oh-my-moda/Cargo.toml`，回答 members=7，與 `rg -c` 實測一致）、S4（Write→Edit→讀回，`cat` 驗證 `world`）、S5（`cargo build --workspace` 成功，獨立覆核）、S9（自舉：新增函式＋單測＋commit `e722229`，獨立 `cargo test -p oh-my-moda-config` 88 passed）；互動面 S2（pty 互動＋`-p`）、S6（CLAUDE.md 自動載入 `[CTX-OK]`）、S7（git-guard 攔截暫存指令，log 佐證）、S8（`--continue`／`--resume` 續接）。
- 無 FAIL、無 BOOT-2 範圍回歸（SA-012／SA-154 之輸出格式與 `--print` 語意變更不影響工具迴圈行為；render 閘門僅作用於 TTY 互動路徑）。
- **PM 裁決：BOOT-2 重驗通過，backlog 標 Done**（§4.2 C.3）。觀察項 N1–N4 見 docs/acceptance/D-005.md Addendum，交 Lead 裁量是否立案，與 BOOT-2 判定無涉。
