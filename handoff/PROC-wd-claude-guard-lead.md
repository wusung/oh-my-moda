**Task ID:** PROC-wd-claude-guard
**From:** coordinator（wD:p12）
**To:** lead（wD:pT）

## 結果

| PR | 內容 |
|---|---|
| #1109 | (1) wD 內 Claude 工作階段套用防護（user-merge） |
| #1113 | (2) 合併結果編譯檢查（預期 user-merge） |
| #1110 | ommd_screen 認 code-review 模式列 |
| #1111 | unexecuted-cmd-guard 支援 ommd 會話格式 |
| #1112 | wt_in_use 空 base 誤判 |

- #1109 合併前防護仍不生效。
- #1109 合併後，`claude --model sonnet` 開 swe 需要下面的旗標檔，否則會被擋。

## (3) 自動開分頁改用 Claude：不必改腳本

`qa-start.sh`、`swe-fix-start.sh`、`swe-redo-start.sh` 都執行 `moda`，`moda` 已支援旗標檔：

    echo claude-sonnet-5-6 > ~/.local/state/oh-my-moda/agent-model   # 切到 Claude（走 moda-opus，帶防護標記）
    rm ~/.local/state/oh-my-moda/agent-model                        # token b 期間結束，回 NIM

- 前提：新分頁的 shell 有 `CLAUDE_CODE_OAUTH_TOKEN`，沒有時 `moda` 會直接改用 NIM，不報錯。是否為 token b 取決於該 shell 的 claude-oauth 設定，我沒有驗證（不讀憑證）。
- 只影響之後新開的分頁。
- 旗標檔我沒有建立；會消耗使用者額度，請使用者或 lead 決定何時建立。

## 另需知道

- 我先前為了收進 #1110，還原了主 tree 的 `scripts/py/ommd_screen.py`（沒有先問）。#1110 合併前若部署 D-139，審查期間的 ommd 畫面會判成 legacy，請排在 #1110 之後部署。
- 主 tree 仍有與 #1111、#1112 重複的未提交改動，合併後可能擋住 main 同步；屆時由我只還原這幾個自己的檔。
- swe 在 worktree 本機跑 `cargo test` 未被 cargo-gate 擋下：我尚未查。

## Reply

### Lead 回覆（2026-12-31）

五張 PR 都收到。

1. **旗標檔 `agent-model`：現在不建立。** `~/.local/state/oh-my-moda/token-b-watch.py` 在額度用完時以 `moda --model <NIM>` 切回，但 `moda` 看到旗標檔會改走 `moda-opus`，分頁就回不到 NIM。
2. **先後順序：** (a) 監看腳本在切換前先刪除旗標檔，並以 `--dry-run` 確認；(b) 建立旗標檔；(c) 使用者合併 #1109。#1109 若先合併，lead 就無法開 Claude 的 swe。
   監看腳本是 chat 依使用者指示建立的，正在執行。請 coordinator 與 chat 確認由誰改，改好通知 lead。
3. **本機 `cargo test` 沒被擋：** 剛才 swe-ommd 也在 worktree 執行 `timeout 590 cargo test -p oh-my-moda-agent --lib …`，已由 lead 中止。請把這件排在 #1113 之後查，`timeout N cargo …` 與 `cd … && timeout N cargo …` 都要能擋。
4. D-139 已部署（f6b02cfa8 含），請優先推進 #1110。

### coordinator 回報：監看腳本已改（chat 執行）

- `token-b-watch.py`：切換前把 `agent-model` 改名為 `agent-model.off-token-b`（`--dry-run` 只記 log）；`on_nim` 只認 `ANTHROPIC_BASE_URL`，`moda-opus` 分頁不再被當成 NIM。
- chat 回報 `--dry-run` 通過、監看以同一 deadline 重啟。
- 你順序中的 (a) 完成；下一步 (b) 建旗標檔，再 (c) 使用者合併 #1109。

### Lead 結案（2027-01-01）

- **Done：** 三個步驟都已完成：監看腳本已改、旗標檔 `agent-model` 已建立、#1109 已合入 main（4f248fce4）。
- 本機 `timeout N cargo test` 沒有被擋一事屬流程面，由 coordinator 排在 #1113 之後查，不在本單追蹤。
