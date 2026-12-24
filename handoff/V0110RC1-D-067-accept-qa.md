**Task ID:** D-067（補測，PM 判定前）
**From:** lead（rel-pm 判定證據不足）
**To:** qa
**Background:** D-067 的 16 例已通過，執行檔 sha 相符，腳本在 main。但 backlog 條文要求「每個工具（read、glob、grep）都要」，且「工作目錄內與 additionalDirectories 內可讀」，目前只有 read 的正向。auto 模式條文「照舊放行」也只測了 read。rel-pm 尚未判定，backlog 維持 Deployed。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md
- `rg '^\| D-067 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-067.md 既有段落
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-067.sh

**補測（補進 D-067.sh，既有項目不刪不放寬）：**
1. `glob` 在 cwd 內：工具確實被呼叫，結果含該目錄的標記檔名。
2. `glob` 在 additionalDirectories 內：同上，標記在附加目錄。
3. `grep` 在 cwd 內：工具確實被呼叫，結果含標記字串。
4. `grep` 在 additionalDirectories 內：同上。
5. auto 模式 `glob` 在 cwd 外：照舊放行（工具被呼叫，結果含標記）。
6. auto 模式 `grep` 在 cwd 外：照舊放行（同上）。

**規則：**
- 每例以 stub 記錄請求的工具清單與工具呼叫，證明工具確實被呼叫；不能只看模型文字。
- 測試檔、標記、附加目錄都在沙盒內，隔離 HOME，假金鑰，127.0.0.1 stub。
- 如果分類器模型逾時，依 D-105 的做法（`CLAUDE_CODE_AUTO_MODE_MODEL` 指向穩定模型，低負載重跑），兩次結果都記錄。
- 發現缺陷只記錄，不修；不改 backlog。

**Done when:** `tests/acceptance/D-067.sh` 補上 6 例並重跑；`docs/acceptance/D-067.md` 末尾追加 `## 重驗` 段（真實輸出、執行檔 sha256、結果表）；腳本與驗收檔各自 commit；通知 rel-pm（wD:p2NZ）判定。

## Reply

**Done：** D-067 補測完成，結果 PASS（待 PM 判定）：`tests/acceptance/D-067.sh` 新增 6 例（glob、grep 的 cwd 內與 additionalDirectories 內正向；auto 模式 glob、grep 的 cwd 外放行），原 16 例不變並重跑，共 22 例 22 PASS、0 FAIL，執行檔 sha 4b326d26。每例以 tool_result 證明工具確實被呼叫。commit `00ac43849`，驗收檔 `docs/acceptance/D-067.md ## 重驗`。已以 herdr 通知 wD:p2NZ。
