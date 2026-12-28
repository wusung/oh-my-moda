**Task ID:** SA-329
**PR:** #936 https://github.com/wusung/oh-my-moda/pull/936
**分支：** SA-329-swe-20262563
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-swe-20262563
**Head：** 2205b1fc3b011e78eac21905198b120a3bb9392c
**標題：** SA-329: 訊息中的 @路徑 引用檔案與目錄（A 階段）
**開立：** task_pr.py 2026-12-29 03:01:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 行為變更（供 PM 寫 changelog）

- 訊息中的 `@路徑` 會把檔案內容（含 `#L行範圍`）或目錄名稱清單隨訊息送給模型，語法與 REQ-301 A1～A8 一致；`@"sp ace.txt"` 支援空白。
- 未加引號時，結尾全形或半形標點依序以「完整名稱 → 去半形結尾標點 → 截到最後 ASCII 英數或 `_`」判定，採用第一個存在的檔案。
- 不附：不存在、二進位、沒有指定行範圍且超過 256 KB、超過 Read token 上限、FIFO／裝置檔、被 Read 的 deny 或 ask 規則擋下；訊息照常送出。互動模式顯示一行說明。
- 一則訊息最多處理 100 個引用，超出部分在 stderr 顯示一行警告。附上內容合計超過上下文上限時，訊息不送出並顯示 `Prompt is too long`，會話不寫入，可用 `--continue` 繼續。
- 子目錄記憶檔：附上 `sub/deep/z.txt` 時，從工作目錄下一層到該檔所在目錄，由外而內載入 `AGENTS.md`、`CLAUDE.md`，同一會話只載入一次。實際路徑必須在會話目錄之下、不超過 256 KB；符號連結指向會話外的不載入。
- 模型產生的文字（子代理提示、`/goal` 續行、模型呼叫 `Skill` 時的參數）不展開。
- **安全提醒：** 分析不可信內容前，先設定 `Read` 的 deny 規則，或開啟 `blockReadsOutsideWorkingDirectories`；`-p` 管線輸入中的 `@路徑` 也會展開。使用說明 `docs/usage.md` 已更新。

## AC → 測試對照

| AC | 測試 |
|---|---|
| AC-301-01 | `cli: sa329_mentions::ac01_file_is_sent_with_line_numbers_and_absolute_path` |
| AC-301-02 | `cli: sa329_mentions::ac02_line_range_sends_only_those_lines` |
| AC-301-03 | `cli: sa329_mentions::ac03_directory_sends_names_only` |
| AC-301-04 | `cli: sa329_mentions::ac04_every_listed_form_is_attached_and_the_bare_forms_are_not` |
| AC-301-05 | `cli: sa329_mentions_limits::ac05_unattachable_references_do_not_block_the_request`；`cli: sa329_mentions::ac05_missing_and_denied_are_left_out_silently` |
| AC-301-06 | `cli: sa329_mentions::ac06_denied_file_is_hidden_by_name_symlink_and_listing` |
| AC-301-07 | `cli: sa329_mentions::ac07_read_fence_applies` |
| AC-301-08 | `cli: sa329_mentions::ac08_subdirectory_memory_is_loaded_once_per_session`；`ac08_claude_md_symlink_to_agents_md_is_loaded_once`；`ac08_denied_subdirectory_memory_is_not_attached`；單元：`agent: mentions::memory::tests` |
| AC-301-09 | `cli: sa329_mentions::ac09_piped_input_is_expanded`（部分，見未做） |
| AC-301-10 | `cli: sa329_mentions::ac10_continued_session_keeps_the_original_content` |
| AC-301-13 | `cli: sa329_mentions_pty::ac13_missing_reference_shows_one_line_and_the_message_is_sent`；`ac13_denied_and_missing_deny_path_explain_the_same` |
| AC-301-14 | `cli: sa329_mentions_limits::ac14_first_hundred_references_are_sent_with_one_warning` |
| AC-301-15 | `cli: sa329_mentions_limits::ac15_total_over_the_limit_is_refused_and_the_session_continues`（stub 提供 200K 上限） |
| FR-301-01、02、08 | `agent: mentions::tests`，含 `full_width_punctuation_follows_the_first_existing_spelling` |

## 未做項目與原因

- **AC-301-09 部分未做：** 使用者輸入的技能本文、技能參數、工具結果含 `@a.txt` 的 e2e 測試未寫。管線輸入已測。
- **`stream-json` 輸入未做：** ommd 沒有 `--input-format`（lead 裁決 4）。
- **互動模式「超過上限時保留輸入文字」未做：** 輸入列沒有預填文字功能（`rg` 無結果），依規則未自行實作，待 lead 決定。
- **FR-301-11、12（選單）：** 屬 SA-330。
- `Read` 工具本身不改；子目錄記憶檔只在 `@路徑` 引用時載入。

## 驗證（GitHub 實跑，head 971283ca1 + merge 2205b1fc3）

`oh-my-moda-agent --lib mentions` 27 passed；`oh-my-moda-agent sa329_` 2 passed；`oh-my-moda-cli sa329_` 17 passed；`oh-my-moda-agent d198_`、`d217_`，`oh-my-moda-cli d198_`、`goal`、`skill` 全綠。module_lint OK。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #936 9ded1882c9efe43d3848932391cdedb02aae2379（pr_merge.py）
