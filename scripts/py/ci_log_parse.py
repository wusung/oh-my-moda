#!/usr/bin/env -S python3 -I
"""ci-result.sh 讀 cargo test log 前的正規化：把 gh 標成「UNKNOWN STEP」的 cargo test 段改回步驟名（只用標準庫）。

背景（2026-12-20，PR #505 run 50623227639）：gh run view --job <id> --log-failed 輸出 `<job>\\t<步驟>\\t<時間> <訊息>`；
GitHub 的 log 封存不再附各步驟的檔案時，gh 對不上步驟，改回傳**整個 job 的 log**、步驟欄一律「UNKNOWN STEP」。
ci-result.sh 的 parse_log 只取步驟欄＝「cargo test」的行 → 全部被濾掉 → 誤判「log 沒有失敗測試（測試編譯失敗？）」。

用法：ci_log_parse.py <步驟名>（stdin：gh run view --log-failed；stdout：正規化後的 log，exit 0）
      ci_log_parse.py fetch <owner/repo> <步驟名>（stdin：ci-result.sh run_state 的 JSON，取 .test_job；
        stdout：取 log＋正規化後的 log，exit 0；兩種方式都失敗 → stderr 一行原因，exit 1）
  - 已有任一行步驟欄＝<步驟名> → 原樣輸出（舊 gh／GitHub 行為）。
  - 否則只改步驟欄＝「UNKNOWN STEP」的行：有「ommd-ci: nextest」標記 → 只把標記行到「ommd-ci: end …」行（含）改成 <步驟名>
    （整個 job log 還有 cargo build 輸出、以及之後 grep 摘要步驟重印的 FAIL／test … FAILED 行，不可當成 cargo test 段）；
    沒有標記（改版前的 ci.yml）→ 全部 UNKNOWN STEP 行都改。
"""
import json
import re
import subprocess
import sys

UNKNOWN = "UNKNOWN STEP"
JOB_NAME = "build-test"
GH_TIMEOUT = 300
TS = re.compile(r"^\ufeff?[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z ")


def message(field):
    """第 3 欄去 BOM、時間戳記與行尾 CR → 原始輸出行。"""
    return TS.sub("", field.lstrip("\ufeff")).rstrip("\r")


def normalize(text, step):
    lines = text.split("\n")
    rows = [line.split("\t", 2) for line in lines]
    if any(len(r) == 3 and r[1] == step for r in rows):
        return text
    unk = [i for i, r in enumerate(rows) if len(r) == 3 and r[1] == UNKNOWN]
    marked = any(message(rows[i][2]) == "ommd-ci: nextest" for i in unk)
    inside = not marked
    for i in unk:
        msg = message(rows[i][2])
        if msg == "ommd-ci: nextest":
            inside = True
        if inside:
            rows[i][1] = step
            lines[i] = "\t".join(rows[i])
        if marked and msg.startswith("ommd-ci: end"):
            inside = False
    return "\n".join(lines)


def from_api(text):
    """jobs/<id>/logs API 的原始 log（`<時間> <訊息>`，無 job／步驟欄）→ gh --log-failed 格式、步驟欄 UNKNOWN STEP。"""
    return "\n".join(f"{JOB_NAME}\t{UNKNOWN}\t{line}" if line else line for line in text.split("\n"))


def gh(args):
    """跑 gh（PATH 上的），回 (exit code, stdout, stderr 最後一行)；stderr 不原樣輸出。"""
    try:
        p = subprocess.run(["gh", *args], capture_output=True, timeout=GH_TIMEOUT, check=False)
    except (OSError, subprocess.TimeoutExpired) as e:
        return 1, "", str(e)
    err = p.stderr.decode("utf-8", "replace").strip().splitlines()
    return p.returncode, p.stdout.decode("utf-8", "surrogateescape"), (err[-1] if err else "")


def fetch(repo, job, step):
    """取 build-test job 的 cargo test log，回 (正規化後的 log, None) 或 (None, 原因)。

    先 gh run view --job <id> --log-failed；失敗（2026-12-22 run 51045014782：同 run 還有 job 在跑時 gh 拒絕
    「run … is still in progress; logs will be available when it is complete」，或其他原因）→ 改讀
    jobs/<id>/logs API（只要該 job 已完成就有完整 log；gh 2.105 對含 ESC 的輸出要 --allow-escape-sequences 才肯印）。
    """
    rc, out, err1 = gh(["run", "view", "-R", repo, "--job", job, "--log-failed"])
    if rc == 0:
        return normalize(out, step), None
    rc, out, err2 = gh(["api", "--allow-escape-sequences", f"repos/{repo}/actions/jobs/{job}/logs"])
    if rc == 0 and out.strip():
        return normalize(from_api(out), step), None
    return None, f"run view：{err1[:120]}；jobs API：{err2[:120]}"


def main_fetch(argv):
    if len(argv) != 4 or not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", argv[2]):
        print("用法：ci_log_parse.py fetch <owner/repo> <步驟名>", file=sys.stderr)
        return 2
    try:
        job = str(json.loads(sys.stdin.read()).get("test_job"))
    except (ValueError, AttributeError):
        job = ""
    if not re.fullmatch(r"[0-9]+", job):
        print("沒有 build-test job id", file=sys.stderr)
        return 1
    text, why = fetch(argv[2], job, argv[3])
    if text is None:
        print(why, file=sys.stderr)
        return 1
    sys.stdout.reconfigure(encoding="utf-8", errors="surrogateescape")
    sys.stdout.write(text)
    return 0


def main(argv):
    if len(argv) >= 2 and argv[1] == "fetch":
        return main_fetch(argv)
    if len(argv) != 2:
        print("用法：ci_log_parse.py <步驟名>", file=sys.stderr)
        return 2
    for f in (sys.stdin, sys.stdout):
        f.reconfigure(encoding="utf-8", errors="surrogateescape")   # log 內的非 UTF-8 位元組原樣保留
    sys.stdout.write(normalize(sys.stdin.read(), argv[1]))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
