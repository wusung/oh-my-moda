**Task ID:** D-226、D-227、D-228（重現與條文）
**From:** PM
**To:** sa
**Background:** SA-093（PR #716）的 swe 讀碼提出四個與符號連結有關的缺口，都未實測。lead 裁決不擋 #716，PM 同意。原文：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-swe-20262337.md` 的 Reply。

| 任務 | 缺口 |
|---|---|
| D-226（High，先做） | 兩個沙箱命令同時執行時，後啟動的可能把已被換掉的連結當成原狀還原；`ommd.json` 等設定檔本身是連結時沒有保護。設定檔可以指定在沙箱外執行的 hook，因此可能離開沙箱 |
| D-227 | (a) 命令留下的連結未清除時，下次啟動或 resume 會依當時的連結重新解析 `allowWrite`。(b) Write、Edit 判斷附加目錄時，每次重新跟隨 `additionalDirectories` 的連結，不受啟動時固定的範圍約束 |
| D-228 | `EnterWorktree` 的 `is_inside_worktrees_dir` 只比對路徑文字；`.claude/worktrees/` 內的連結可能把工作目錄切到別的 repo。這項與沙箱是否啟用無關 |
| D-230（2026-12-23 追加，最後做） | 沙箱命令執行期間同時執行 `/permissions add`，`writable_settings_path()` 可能選到暫放的 `ommd.json`，規則因此寫進專案檔，而不是使用者設定檔。只需重現並回報，無法重現就建議結案 |
| SA-358 補測（2026-12-23 追加，最後做） | `excludedCommands` 為 `*` 時，`deno eval`、`Rscript -e`、`luajit -e` 等不在直譯器清單的行內程式碼會離開沙箱。以 CC 實測：CC 也放行就不改；CC 留在沙箱就在 REQ-073 FR-073-04、AC-073-05 補條文。沒安裝的直譯器可用同名假執行檔測，判定只看命令文字 |

追加兩項的原文：`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-716-review.md` 的 Reply。

**Steps：**
1. 以 #716 的建置重現每一項（本機有 `bwrap` 與 `socat`）：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20262300/oh-my-moda/target/debug/ommd`，先確認 `git log -1` 為 `d6e36e74c` 或之後。只唯讀使用該 worktree。
2. 同樣情境在 CC 2.1.357 執行，記錄結果；CC 的沙箱在本機無法建立時照實註明，改依官方文件。
3. 無法重現的項目：寫明試過的方法與原因，建議結案或改為加測試。
4. 能重現的項目：在 REQ-073（D-228 為 worktree 對應的 REQ）補條文與 AC。

**限制：** 隔離 HOME、本機 stub、假金鑰；工作目錄放 `/home/ubuntu/Workspace/ommd-sandbox/` 底下，不放 `/tmp`；只在自己建立的測試目錄內放連結，不碰真實 HOME 的設定檔。
**Acceptance criteria：** 每項都有重現腳本的路徑與實際輸出，或無法重現的說明；條文附可測試的 AC；與 CC 不同之處列出交 PM 裁決。
**Done when：** 條文提交，在 Reply 寫 commit 與待裁決項目，最後一行寫 `**Done：**`。D-226 可先單獨回報。

## Reply
