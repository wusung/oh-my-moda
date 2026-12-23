#!/usr/bin/env -S python3 -I
"""在沙盒以 moda 端點執行指令（使用者 2026-12-13「幫忙處理 沙盒沒有 API 憑證」「依原案。授權用這個 key」）。

起因：qa 驗收、regress-acceptance.sh、sa 比對在沙盒直接跑 `ommd`，沒有帶 OMMD_AUTH_TOKEN，本機 litellm proxy（127.0.0.1:4000）
回 HTTP 400 Authentication Error（SA-200 AC-200-01 驗收 FAIL、UI-GAP-0.5.0 互動畫面擷取逾時）。比照 ~/.local/bin/ommd-moda
（使用者 2026-12-07 授權使用 moda key），但可包任意指令（驗收腳本、ommd.prev 基準執行檔）。

用法：python3 -I scripts/py/moda_env.py <指令> [參數…]
  例：moda_env.py ommd -p "1+1=?"；moda_env.py bash oh-my-moda/tests/acceptance/SA-200.sh <沙盒> ommd
行為：確保 litellm-moda.service 啟動；清掉 ANTHROPIC_*／OMMD_API_KEY；設 OMMD_BASE_URL=http://127.0.0.1:4000、
  OMMD_MODEL 與 OMMD_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL（CLAUDE_MODA_MODEL 覆寫，預設同 ~/.local/bin/moda），
  執行時才讀 ~/.config/litellm-moda/master_key 放進子行程環境 OMMD_AUTH_TOKEN，然後 exec 指令。
  子行程固定 SHELL=/bin/bash（REGRESS-shell-fish，2026-12-23：推進器／qa tab 的 SHELL=/usr/bin/fish，`script -qec` 以 $SHELL 執行，互動驗收假失敗）。
隔離 HOME（INCIDENT-claude-json-purge，2026-12-20）：設 `MODA_ENV_CHILD_HOME=<目錄>` 時，金鑰仍以真 HOME 讀取，子行程的 HOME 換成該目錄
  （須已存在；regress_home_guard.py 在沙盒內建空目錄，不放任何憑證複本），並清掉 XDG_{CONFIG,DATA,STATE,CACHE}_HOME，免得設定與資料寫回真 HOME。
安全：金鑰只進子行程環境、只送往本機 proxy；本腳本不印出、不寫檔、不放進參數；agent 仍不得自行讀金鑰檔（git-guard 照擋）。
輸出：指令無法執行 → stderr `MODA-ENV FAIL <原因>`，exit 1（用法錯 exit 2）；讀不到金鑰或 proxy 起不來 → stderr `MODA-ENV WARN …`、
  照常執行（不帶金鑰，同改動前行為；CI／e2e 假 HOME 走這條）；其餘沒有自己的輸出（exec 後由指令決定）。
"""
import os
import subprocess
import sys
from pathlib import Path

BASE_URL = "http://127.0.0.1:4000"
DEFAULT_MODEL = "nim/nemotron-3.5-super-120b"   # 同 ~/.local/bin/moda（使用者 2026-12-12 改 NVIDIA NIM）；moda 錢包模型 2026-12-13 回 402 餘額不足
CLEAR = ("ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_BASE_URL", "ANTHROPIC_MODEL", "OMMD_API_KEY",
         "ANTHROPIC_DEFAULT_OPUS_MODEL", "ANTHROPIC_DEFAULT_SONNET_MODEL", "ANTHROPIC_DEFAULT_HAIKU_MODEL")


def fail(msg, code=1):
    print(f"MODA-ENV FAIL {msg}", file=sys.stderr)
    sys.exit(code)


def key_file():
    t = os.environ.get("MODA_ENV_KEY_FILE_TEST") if os.environ.get("OMMD_TEST_ROOT") else None   # 測試注入（git-guard 擋 agent 設 OMMD_TEST_ROOT）
    return Path(t) if t else Path.home() / ".config" / "litellm-moda" / "master_key"


def warn(msg):
    print(f"MODA-ENV WARN {msg}", file=sys.stderr)


def ensure_proxy():
    """proxy 沒在跑就啟動；失敗只警告（指令照跑，模型呼叫自然失敗，驗收報告看得到原因）。"""
    if os.environ.get("OMMD_TEST_ROOT"):   # 測試不碰 systemd
        return
    try:
        if subprocess.run(["systemctl", "--user", "is-active", "-q", "litellm-moda.service"], check=False, timeout=30).returncode \
                and subprocess.run(["systemctl", "--user", "start", "litellm-moda.service"], check=False, timeout=60).returncode:
            warn("litellm-moda.service 無法啟動")
    except (OSError, subprocess.TimeoutExpired) as e:
        warn(f"systemctl 失敗：{type(e).__name__}")


XDG = ("XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME")


def build_env(env, token):
    child_home = env.pop("MODA_ENV_CHILD_HOME", "")
    env = {k: v for k, v in env.items() if k not in CLEAR and not (child_home and k in XDG)}
    if child_home:
        env["HOME"] = child_home
    m = env.get("CLAUDE_MODA_MODEL") or DEFAULT_MODEL
    env["SHELL"] = "/bin/bash"   # REGRESS-shell-fish：驗收腳本 `script -qec` 以 $SHELL 執行指令，fish 下互動項目假失敗；qa 與回歸都經本程式
    env.update(OMMD_BASE_URL=BASE_URL, OMMD_MODEL=m, OMMD_DEFAULT_OPUS_MODEL=m, OMMD_DEFAULT_SONNET_MODEL=m, OMMD_DEFAULT_HAIKU_MODEL=m)
    if token:
        env["OMMD_AUTH_TOKEN"] = token
    return env


def main(argv):
    if not argv:
        fail("用法：moda_env.py <指令> [參數…]", 2)
    ch = os.environ.get("MODA_ENV_CHILD_HOME", "")
    if ch and not (os.path.isabs(ch) and os.path.isdir(ch)):
        fail("MODA_ENV_CHILD_HOME 須為已存在的絕對路徑目錄")
    try:
        token = key_file().read_text(encoding="utf-8").strip()
    except OSError:
        token = ""
    if token:
        ensure_proxy()
    else:   # 沒有金鑰（CI、e2e 假 HOME）：照跑、不帶金鑰，與改動前相同；不讓回歸／驗收腳本因此整批失敗
        warn("讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行")
    try:
        os.execvpe(argv[0], argv, build_env(dict(os.environ), token))
    except OSError as e:
        fail(f"無法執行 {argv[0][:80]}：{type(e).__name__}")


if __name__ == "__main__":
    main(sys.argv[1:])
