#!/usr/bin/env python3
"""push-remote.sh 的 gitleaks 掃描：區分「發現疑似憑證」與「gitleaks 執行錯誤」（2026-12-20）。

事件：2026-12-20 09:10 根磁碟已滿，gitleaks 以 `FTL failed to write report … no space left on device` exit 1、報告 0 byte；
舊寫法把任何非 0 exit 當成發現憑證、stderr 丟 /dev/null → 推進器每 20 秒誤報「gitleaks 發現疑似憑證」，所有 push 被擋。

用法：python3 -I gitleaks_scan.py --report <json> --stderr <檔> --log-opts "<git log 範圍>" [--source <dir>，預設 .]
  執行 `gitleaks git --log-opts=<範圍> --redact --no-banner --exit-code 1 -f json -r <json> <dir>`，stderr 寫入 --stderr 檔。
  先刪舊報告（舊報告的結果不得沿用）。
判定：
  - 報告是 JSON 陣列且 ≥1 筆 → 發現疑似憑證（不論 exit）：最後一行 `LEAKS FOUND <RuleID 檔案@commit7; …>`（≤400 字），exit 4
  - exit 0 且報告不是非空陣列 → `LEAKS OK`，exit 0
  - 其他（exit 非 0 而報告空／不存在／非 JSON、無法執行 gitleaks）→ 工具錯誤：`LEAKS ERROR <stderr 最後一個非空行>`（≤300 字，
    去控制字元；stderr 空時寫 exit 碼），exit 2。呼叫端仍須拒推（fail closed），但不得稱為憑證。
不讀報告以外的內容；gitleaks 以 --redact 執行，輸出只含規則、檔名與 commit，不含憑證值。
"""
import argparse
import json
import os
import re
import subprocess
import sys

CTRL = re.compile(r"[\x00-\x1f\x7f]|\x1b\[[0-9;]*[A-Za-z]")


def findings(report):
    """報告為非空 JSON 陣列 → 摘要字串；否則 None（空檔、非 JSON、非陣列、空陣列）。"""
    try:
        with open(report, encoding="utf-8", errors="replace") as f:
            data = json.load(f)
    except (OSError, ValueError):
        return None
    if not isinstance(data, list) or not data:
        return None
    hits = sorted({f"{d.get('RuleID', '?')} {d.get('File', '?')}@{str(d.get('Commit', ''))[:7]}"
                   for d in data if isinstance(d, dict)})
    return ("; ".join(hits) or f"{len(data)} 筆")[:400]


def last_line(text, rc):
    lines = [CTRL.sub("", s).strip() for s in text.splitlines()]
    lines = [s for s in lines if s]
    return (lines[-1] if lines else f"gitleaks exit {rc}，stderr 空白")[:300]


def scan(report, errf, log_opts, source="."):
    try:
        os.remove(report)
    except FileNotFoundError:
        pass
    except OSError as e:
        return 2, f"LEAKS ERROR 無法刪除舊報告：{e}"[:320]
    cmd = ["gitleaks", "git", f"--log-opts={log_opts}", "--redact", "--no-banner", "--exit-code", "1",
           "-f", "json", "-r", report, source]
    try:
        p = subprocess.run(cmd, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                           text=True, errors="replace", timeout=600)
        rc, err = p.returncode, p.stderr
    except (OSError, subprocess.TimeoutExpired) as e:
        rc, err = -1, f"無法執行 gitleaks：{e}"
    try:
        with open(errf, "w", encoding="utf-8") as f:
            f.write(err)
    except OSError:
        pass   # 磁碟滿時寫不出 stderr 檔；訊息仍帶最後一行
    hits = findings(report)
    if hits:
        return 4, f"LEAKS FOUND {hits}"
    if rc == 0:
        return 0, "LEAKS OK"
    return 2, f"LEAKS ERROR {last_line(err, rc)}"


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--report", required=True)
    ap.add_argument("--stderr", required=True)
    ap.add_argument("--log-opts", required=True)
    ap.add_argument("--source", default=".")
    a = ap.parse_args(argv)
    rc, line = scan(a.report, a.stderr, a.log_opts, a.source)
    print(line)
    return rc


if __name__ == "__main__":
    sys.exit(main())
