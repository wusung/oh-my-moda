**Task ID:** SA-381
**PR:** #957 https://github.com/wusung/oh-my-moda/pull/957
**分支：** SA-381-swe-20262588
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-381-swe-20262588
**Head：** a0027d86d8bb2b738afa6e10c32d7b811357c270
**標題：** 載入 .claude/agents 代理檔（1a）
**開立：** task_pr.py 2026-12-29 10:38:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-381 第 1a 段：載入 `.claude/agents/*.md` 代理定義檔（REQ-332，FR-332-01～04、06～11；AC-332-01～07、10、12；NFR-332-01、02）。SA-381 分 1a／1b，本 PR 只含 1a。

## 內容
- 新模組 `subagent/files/`：掃描（深度上限、連結不進入上層、項目上限、O_NONBLOCK、1 MB 上限）、frontmatter 解析（與 `--agents` 共用 `definition_to_agent`）、優先序（managed > `--agents` > 專案 > 使用者 > 內建）、`clean` 統一去除控制字元。
- B3：`tools` 與 `disallowedTools` 套用後沒有可用工具 → 拒絕，不送子代理請求。
- B5：`Agent(<名稱>)` deny（設定檔或 `--disallowed-tools`）→ 不列入清單，呼叫回拒絕訊息。
- B1：`Agent` 工具說明列出可用代理；被 deny 的不列；全部 deny 時不輸出 `enum`。
- `--bare`、`--safe-mode` 不載入；`--setting-sources user|project` 控制該層。
- `ommd doctor` 新增 `Agent files` 區段，列出略過檔案與原因。

## 行為變更
- `-p` 與互動模式下，`.claude/agents/` 與 `~/.claude/agents/` 的代理可由 `Agent` 工具委派。
- `Agent` 工具說明多出代理清單文字。
- 未知代理的錯誤訊息只列出未被 deny 的名稱。
- 代理檔的 `permissionMode` 不套用（沿用主會話），`hooks`、`mcpServers` 不執行；都會在載入時警告一次。
- `effort`、`maxTurns` 解析保存、不套用、警告一次。

## 測試（GitHub）
- `oh-my-moda-cli sa381_`：14 passed（run 52430619887）
- `oh-my-moda-cli sa035_`：55 passed（run 52430835929）
- `oh-my-moda-cli doctor`：10 passed（run 52432359914）
- `oh-my-moda-agent --lib subagent`：66 passed（run 52432765848）
- doctor 區段單元測試（2 項）由完整 CI 執行。
- `module_lint.py`：OK 1219，未調高基準。

## 未涵蓋（1b 或之後）
- FR-332-12、13：`permissionMode` 的實際套用與未受信任資料夾（1b，等 D-313）。
- FR-332-05：會話中變更代理檔後重新載入（另案）。
- `effort`、`maxTurns` 未套用到模型請求（AC-332-06 的 effort 部分未達）。
- 子代理工具集合與主會話同步（FR-332-08「不得超出主會話」未達，1b 改 `run()`）。
- `ommd agent-prompt`、`ommd subagent create` 不載入代理檔（併入 1b）。
- B5 訊息省略 `from userSettings.`：設定不保留規則來源，待 PM 裁決。
- REQ-165 agents 鎖定尚未支援（程式中無對應實作）。
- NFR-332-01（100 檔 ≤ 50 ms）待 CI 執行檔量測。
- 1b 補測：`--agent <名稱>` 選用代理檔、AC-332-12 整合測試。

筆記：`docs/notes/swe/SA-381.md`；使用說明：`docs/usage.md`（「代理定義檔」段）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
