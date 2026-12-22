**Task ID:** OMMD-UTF8-ERROR
**PR:** #472 https://github.com/wusung/oh-my-moda/pull/472
**分支：** OMMD-UTF8-ERROR-swe-20261932
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/OMMD-UTF8-ERROR-swe-20261932
**Head：** 2bda83212f7d0ee9e41b2e5d03abb31b8867555f
**標題：** Redo grep 非 UTF-8 文字 lossy 比對、只略過二進位檔
**開立：** task_pr.py 2026-12-20 09:47:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** OMMD-UTF8-ERROR（Redo）
**分支：** OMMD-UTF8-ERROR-swe-20261932
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/OMMD-UTF8-ERROR-swe-20261932
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-swe-20261932.md
**驗收檔：** docs/acceptance/OMMD-UTF8-ERROR.md（PM 判定 2026-12-20 10:05，實作缺陷）

```
2bda83212 OMMD-UTF8-ERROR: Redo grep 對非 UTF-8 文字 lossy 比對、只略過含 NUL 二進位檔、讀檔錯誤回報於 errors
```

## 逐條對應 PM Redo 範圍（`crates/oh-my-moda-agent/src/tool/grep.rs`）
1. **非 UTF-8 文字檔 lossy 比對**：`search_bytes` 以 `String::from_utf8_lossy` 解碼後逐列比對；Latin-1 `caf\xe9 NEEDLE_LATIN1` 命中，輸出 `path:1:caf� NEEDLE_LATIN1`。
2. **只略過含 NUL 的二進位檔**：`nul_offset` 判定；目錄遞迴時靜默略過（同 ripgrep）；明確指定單一二進位檔時回 `matches: []` 並附 `notes: ["<path>: binary file skipped (found \"\\0\" byte around offset N)"]`。
3. **單檔失敗不讓整次失敗、但不靜默吞錯**：目錄遞迴中讀檔失敗與 walkdir 錯誤記入 `errors` 陣列，其餘檔照常比對；明確指定的單一檔讀不到時回錯（同 ripgrep 對明確路徑的行為）。`errors`／`notes` 只在非空時輸出，`matches` 格式不變。
4. **補測試**（`tool/grep/tests.rs`）：`grep_latin1_single_file_matches_lossily`、`grep_directory_with_non_utf8_files_matches_text_and_skips_binary`（good.txt＋Latin-1 命中、二進位略過）、`grep_explicit_binary_file_reports_note`、`grep_directory_unreadable_file_reported_not_fatal`。

## 未做（範圍外）
- tool_result `is_error` 標記：PM 判定由 D-035 追蹤。
- 部署／歸線：合入後由 PM 裁決歸線並 `--include` 進 rc（PM 判定原文）。

## 給 QA 重驗的注意事項
- 驗收腳本測資 `bad.txt = caf\xe9 NEEDLE_LATIN1\n\xff\xfe\x00bin\n` **含 NUL**，依 ripgrep／本修正屬二進位檔，目錄搜尋會略過，`NEEDLE_LATIN1` 不會出現（Claude Code Grep＝rg 亦同）。加驗 Latin-1 命中需另用不含 NUL 的檔（例 `latin1.txt = caf\xe9 NEEDLE_LATIN1\n`）。SWE-3a／3b（不回 UTF-8 錯誤、good.txt 命中）不受影響；3b 指定 bad.txt 會得到空 matches＋binary notes。

## 驗證
- `cargo check --workspace --tests`：Finished，無錯誤。
- `cargo test --workspace --no-fail-fast`：rc=0；100 個 suite 合計 1457 passed、0 failed。
- `cargo test -p oh-my-moda-agent --lib tool::grep`：`test result: ok. 14 passed; 0 failed`。
- `scripts/py/module_lint.py`：`MODULE-LINT OK 373`。

## 驗收條件
- SWE-1／SWE-2：如上。
- SWE-3a：目錄含非 UTF-8 檔，不回 `stream did not contain valid UTF-8`，good.txt 的 NEEDLE_OK 命中。
- SWE-3b：單一非 UTF-8 檔不回該錯誤。
- 加驗：Latin-1（無 NUL）檔 NEEDLE_LATIN1 命中；含 NUL 檔略過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #472 b95407b98b51baebd7112ea925833464d9898c7b（pr_merge.py）
