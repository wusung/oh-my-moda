"""記憶體閘門：主機可用記憶體不足時，暫緩啟動吃記憶體的背景工作（驗收回歸、swe-fix 新 tab）。

起因（2026-12-20 事件）：20:08 主機已發生 OOM（MemAvailable 近 0；/tmp 為 tmpfs、shmem 約 15.7GB、swap 只有 512MB），
推進器仍在 20:12 啟動 regress-acceptance.sh（156 支腳本；20:24 OOM 快照有 120 個 ommd 行程）、20:19 連開 3 個 swe-fix tab（Claude Code＋cargo；快照 15 個 rustc）。
20:24～20:36 OOM killer 殺了 46 次，20:36:35 殺掉 kwin_wayland → 圖形 session 登出 → PowerDevil 的 handle-lid-switch 抑制解除 →
logind 依闔蓋設定 20:36:36 進入 s2idle 休眠，22:26:58 開蓋喚醒（tailscaled：slept 1h50m23s）、22:27 按電源鍵重開機、22:38 推進器恢復。
patrol.log 20:31～22:27 的空白是主機休眠，不是出版鎖阻塞（推進器呼叫 release.sh 一律 flock -n：pump.sh 規則 1、release.sh --promote／出版本體）。

用法：mem_gate.py [--root R] check <tag>
  可用記憶體（/proc/meminfo MemAvailable）≥ MEM_GATE_MIN_MB（預設 4096；0＝停用）→ 印 `MEM OK avail=<n>MB`，exit 0；
  不足 → 印 `MEM LOW avail=<n>MB < <min>MB，暫緩 <tag>`，exit 1；有 --root 時另記 patrol.log `[mem]` 一行
  （同一 tag 每 MEM_GATE_LOG_EVERY 秒最多一行，預設 600；戳記 docs/coordination/.pump/mem-low-<tag>）。
  讀不到 meminfo（非 Linux）一律放行。MEM_GATE_MEMINFO 可指定 meminfo 檔（測試用）。
  /tmp 警告（2026-12-23 TMP-tmpfs-memory：/tmp 是 tmpfs，測試殘留＋驗證用執行檔佔 11G 記憶體）：/tmp（MEM_GATE_TMP 可覆寫）statvfs 用量
  ≥ TMP_WARN_PCT（預設 50；0＝停用）→ 另印 stderr 一行 `WARN /tmp <pct>% ≥ <門檻>%（tmpfs 占記憶體…）`，有 --root 時同節流記 patrol.log
  （tag tmp）。不改 exit code 與 stdout（stdout 仍只有 MEM OK／MEM LOW 一行，呼叫端以 $(…) 取用）。
release.sh 不經此閘門：build／test 在 CI、部署下載 CI 執行檔，本機不編譯（release.md）。
呼叫端：swe-fix-start.sh（名額檢查之後；SKIP 訊息帶「排隊」，推進器下一輪重試、不推 lead）、
  pump.sh 規則 6b（啟動 regress-acceptance.sh 之前；不足時不寫 .regress-try 戳記，記憶體恢復的下一輪即可啟動）。
"""
import os
import re
import sys
import time
from pathlib import Path

DEFAULT_MIN_MB = 4096
DEFAULT_LOG_EVERY = 600
TAG_RE = re.compile(r"[A-Za-z0-9_-]{1,40}")


def env_int(k, d):
    try:
        return int(os.environ.get(k) or d)
    except ValueError:
        return d


def avail_mb(path):
    """MemAvailable（MB）；讀不到回 None。"""
    try:
        for ln in Path(path).read_text(encoding="utf-8").splitlines():
            if ln.startswith("MemAvailable:"):
                return int(ln.split()[1]) // 1024
    except (OSError, ValueError, IndexError):
        return None
    return None


def log_low(root, tag, msg, now):
    coord = Path(root) / "docs" / "coordination"
    stamp = coord / ".pump" / f"mem-low-{tag}"
    try:
        if now - stamp.stat().st_mtime < env_int("MEM_GATE_LOG_EVERY", DEFAULT_LOG_EVERY):
            return
    except OSError:
        pass
    try:
        stamp.parent.mkdir(parents=True, exist_ok=True)
        stamp.write_text(str(int(now)))
        with open(coord / "patrol.log", "a", encoding="utf-8") as fh:
            fh.write(f"{time.strftime('%F %T', time.localtime(now))} [mem] {msg}\n")
    except OSError:
        pass


def tmp_pct(path):
    """statvfs 用量（同 df：used/(used+avail)）；讀不到回 None。"""
    try:
        v = os.statvfs(path)
    except OSError:
        return None
    used, avail = (v.f_blocks - v.f_bfree) * v.f_frsize, v.f_bavail * v.f_frsize
    return 100.0 * used / (used + avail) if used + avail else 0.0


def warn_tmp(root):
    lim, path = env_int("TMP_WARN_PCT", 50), os.environ.get("MEM_GATE_TMP") or "/tmp"
    pct = tmp_pct(path)
    if lim <= 0 or pct is None or pct < lim:
        return
    msg = f"WARN {path} {pct:.0f}% ≥ {lim}%（tmpfs 占記憶體；推進器規則 16 tmp_gc.py 清 ommd-* 測試殘留，驗證用執行檔請放 ommd-sandbox/<角色>/）"
    print(msg, file=sys.stderr)
    if root:
        log_low(root, "tmp", msg, time.time())


def check(root, tag):
    warn_tmp(root)
    need = env_int("MEM_GATE_MIN_MB", DEFAULT_MIN_MB)
    have = avail_mb(os.environ.get("MEM_GATE_MEMINFO") or "/proc/meminfo")
    if need <= 0 or have is None or have >= need:
        print(f"MEM OK avail={'?' if have is None else have}MB")
        return 0
    msg = f"MEM LOW avail={have}MB < {need}MB，暫緩 {tag}"
    print(msg)
    if root:
        log_low(root, tag, msg, time.time())
    return 1


def main(argv):
    root = None
    if argv[:1] == ["--root"] and len(argv) >= 2:
        root, argv = argv[1], argv[2:]
    if len(argv) != 2 or argv[0] != "check" or not TAG_RE.fullmatch(argv[1]):
        print("usage: mem_gate.py [--root R] check <tag>", file=sys.stderr)
        return 2
    return check(root, argv[1])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
