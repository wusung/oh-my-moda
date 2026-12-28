# SA-191 第 3 段：Bash 命令的記憶體上限（派工單，待派）

**Task ID:** SA-191（High，使用者指定優先；第 3 段，共 3 段）
**From:** lead（wD:pT）
**To:** 第 1 段合入後取號指派（與第 2 段可並行）
**停放（lead 裁決）：** 等 SA-191 第 1 段合入 main，合入後立即取號派出
**Worktree／分支：** 派工時從 main 新建 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-191-<swe 名稱>`

**Background：** 失控的建置會吃光記憶體，拖垮整個會話。本段以 cgroup 限制 Bash 命令的記憶體，同一會話的所有命令共用一個上限。

**規格：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-191-background-commands.md` 的 FR-191-10、11，NFR-191-05，AC-191-09、10。與下列裁決衝突時以裁決為準。

## 已查證（lead，2026-12-28，本機 cgroup v2）
- 直接在目前的 cgroup 下 `mkdir` → `Permission denied`（登入會話的 scope 屬於 root）。
- `systemd-run --user --scope --quiet --slice=<名稱>.slice -p MemoryMax=64M -- sh -c …` 成功，該 scope 的 `memory.max` 為 `67108864`。

## lead 裁決
1. **做法：** 每個會話用一個 slice（名稱含 ommd 的 PID 與隨機字串），上限設在 **slice** 上，所有命令共用。每個命令以 `systemd-run --user --scope --slice=<該 slice> --quiet --collect -- <原命令>` 啟動。若目前的 cgroup 可以直接寫入（容器內），改用直接建立子 cgroup。
2. **預設不限制：** 沒有設定 `CLAUDE_CODE_TOOL_MEMORY_LIMIT` 時完全不走這條路徑，命令的啟動方式與現在相同。
3. **解析：** 接受位元組數或 K／M／G／T 後綴（1024 進位，大小寫皆可）；`0`、`off`、`false`、`no`、`none` 關閉；其他無法解析的值忽略並寫 debug log。第一次使用時決定，之後不變。溢位視為無法解析。
4. **失敗時不影響命令：** 沒有 systemd、cgroup v1、非 Linux、建立失敗或逾時（2 秒）時，照原方式執行並寫一次 debug log，不可重複執行命令。所以要先以一次探測（啟動 `true`）確認可用，結果存起來；探測失敗後整個會話都不再嘗試。
5. **行程群組與停止不變：** 命令仍須在自己的行程群組，第 1 段的停止、時限與離開處理要能停掉 scope 內全部行程。沙箱啟用時順序為 systemd-run 在外、bwrap 在內。輸出、結束碼、stdin、工作目錄與環境變數都要和不限制時相同。
6. **環境變數：** 啟動 `systemd-run` 也要經過 `sensitive_command`，不可讓金鑰出現在命令列或 unit 屬性。
7. **範圍：** 本段只限制 Bash 工具的命令（前景與背景）。Monitor 工具尚未存在（SA-190）。
8. **排除清單：** `CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE` 只做解析與判斷函式：`mcp`、`lsp`、`hooks`、`plugin`、`helper`、`agent`、`none`、`all-new`，未知名稱忽略。目前沒有把這些種類納入上限，所以它們本來就不受限；內建預設集合為全部排除。權限閘門 hook 與其 MCP 伺服器永遠排除，`none` 也不例外。設定值要求納入但本版沒有納入的種類，寫一次 debug log，不可靜默當成已限制；使用說明照實寫。
9. **清理：** 實測 scope 會隨命令結束消失，但 slice 會留著。會話結束時以 `systemctl --user stop <該 slice>` 移除。ommd 被強制終止時來不及清，所以下次啟用限制時，順便停止名稱格式相符、所屬 PID 已不存在、且沒有任何行程的舊 slice；其他 unit 一律不碰。

## 驗收（整合測試放 `tests/it/sa191_seg3_*.rs`，依字母序登記）
上限用 64M～128M，配置的記憶體略高於上限即可，不可讓主機記憶體吃緊。環境不支援時照實寫略過，不可標通過。
- V1（AC-191-09）：上限 64M，前景與背景命令各配置約 128M → 被終止；ommd 本身正常。
- V2：兩個命令同時執行，單獨都低於上限、合計超過 → 至少一個被終止，證明共用上限。
- V3（AC-191-09、NFR-191-05）：以不存在或會失敗的 `systemd-run` 替身模擬 → 命令正常完成且只執行一次，debug log 有原因。
- V4：解析單元測試，涵蓋裁決 3 的全部情況。
- V5（AC-191-10）：排除清單解析；`mcp,hooks` 與未知名稱 `bogus`；`none` 時權限閘門 hook 仍排除。
- V6：限制啟用時，輸出、結束碼、工作目錄、`OMMD_SESSION_ID` 與不啟用時相同；逾時與離開後沒有殘留行程與 slice。
- V7：沒有設定變數時，不會呼叫 `systemd-run`。

## Steps（每步貼真實輸出）
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md、上列規格、worktree 的 `docs/notes/swe/SA-191.md`、`oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/`、`tool/sandbox.rs`、`oh-my-moda/crates/oh-my-moda-config/src/env/subprocess.rs`；在 Reply 寫 Received、`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h`、`wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。
2. 在 Reply 寫設計摘要（新檔清單、包裝命令的插入點）。寫完直接實作。
3. 實作放新檔（例：`tool/bash/memory_limit.rs`、`tool/bash/memory_limit/parse.rs`），`bash.rs` 與 `spawn_background.rs` 各只加一行呼叫，減少與第 2 段的衝突。每完成一節就 commit，訊息以 `SA-191:` 開頭，`git add` 指定檔案。一節改完再編譯一次，等編譯時繼續寫，不用 `sleep` 等。
4. 在 worktree 內先 commit，再用 GitHub Actions 編譯與測試，不在本機跑 cargo（使用者 2026-12-28）：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-agent`；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-cli`；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib memory_limit`；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent sa191_`；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa191_`。最後一行須為 QUICK PASS；Bash 用 `timeout: 600000` 或 `run_in_background`。FAIL 就修正、再 commit、再跑。不跑 `cargo test --workspace`，全套由 PR 的 CI 判定。只有 GitHub 連不上時才改用本機 cargo。 代管 runner 可能沒有 `systemd-run --user`：這類測試在缺少時要明確略過並印出原因，實際效果另以本機已編譯的執行檔驗證並貼輸出。
5. worktree 內的 `scripts/py/module_lint.py` 以絕對路徑執行，須為 OK，基準不得調高。Linux 專用程式用 `#[cfg(target_os = "linux")]`，其他平台提供不做事的版本。
6. 更新 worktree 根目錄 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）與 `docs/notes/swe/SA-191.md`；commit。
7. 在 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-191 --title "SA-191: Bash 命令記憶體上限（第 3 段）" --body-file -`，stdin 餵說明，寫明是第 3 段；最後一行須為 `TASKPR OPEN`。若第 2 段的 task PR 還開著、腳本拒絕同一 Task ID，在 Reply 寫明後停下，由 lead 處理。
8. 在 Reply 寫 commit、V1～V7 對應的測試與真實輸出、PR 編號，最後一行 `**Done：** …`。沒做到的照實寫。

**Notes：** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene）。不改 backlog、scripts/、docs/requirements/；PR 內不含 handoff/。不 amend、不 rebase、不 force push、不執行 `git fetch`、不合併 PR。HOME 一律隔離，只用假金鑰與本機 stub。只停止自己建立的行程、scope 與 slice，不碰其他 systemd unit。

## Reply

**Done：** 派工單撰寫完成，**尚未派出**（lead，2026-12-28 20:32）。前置是第 1 段 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-swe-20262546.md`，仍在修改，未開 PR。第 1 段合入 main 後，由 lead 取號、另開 `SA-191-swe-<n>.md` 派出本段；只有 1 個名額時先派第 2 段。在那之前由第 1 段的單追蹤。
