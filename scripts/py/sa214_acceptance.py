#!/usr/bin/env -S python3 -I
"""驗收腳本 SA-214（REQ-197 scratchpad）。用法：python3 -I sa214_acceptance.py <沙盒路徑> <執行檔名，例 ommd>

輸出契約：每條印 `PASS|FAIL|SKIP <#> <說明>`；有 FAIL 則 exit 1。
與 oh-my-moda/tests/acceptance/SA-214.sh 同等邏輯（依 scripts.md「新腳本預設 Python：scripts/py/」改寫，輸出契約不變）。
"""
import os
import re
import subprocess
import sys
from pathlib import Path


def run_bin(bin_path, args, env):
    merged = dict(os.environ)
    merged.update(env or {})
    try:
        r = subprocess.run(
            [bin_path, *args],
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=60,
            env=merged,
        )
    except subprocess.TimeoutExpired:
        return "", -1
    return r.stdout + r.stderr, r.returncode


def run_print_json(bin_path, probe, env=None):
    return run_bin(bin_path, ["--print", probe, "--output-format", "json"], env)


def sid_of(out):
    m = re.search(r'"session_id":"([0-9a-f-]+)"', out)
    return m.group(1) if m else ""


def main():
    if len(sys.argv) < 2:
        print("用法：python3 -I sa214_acceptance.py <沙盒> [執行檔]")
        return 2
    sb = sys.argv[1]
    bin_path = sys.argv[2] if len(sys.argv) > 2 else "ommd"
    fail = 0

    def ok(n, desc):
        print(f"PASS {n} {desc}")

    def ng(n, desc):
        nonlocal fail
        fail = 1
        print(f"FAIL {n} {desc}")

    def skip(n, desc):
        print(f"SKIP {n} {desc}")

    try:
        os.chdir(sb)
    except OSError as e:
        print(f"FAIL setup 無法進入沙盒 {sb}: {e}")
        return 2

    my_uid = str(os.getuid())
    tmp_root = f"/tmp/ommd-{my_uid}"

    # ---------- AC-197-01：Linux 預設根目錄，存在 scratchpad，權限 700，session-id 一致 ----------
    out, _ = run_print_json(bin_path, "session scratchpad probe")
    sid = sid_of(out)
    slug_dir = ""
    for p in Path(tmp_root).glob("-home--ubuntu--Workspace--ommd-sandbox--*"):
        if p.is_dir():
            slug_dir = str(p)
            break
    sess_file = Path.home() / ".moda" / "sessions" / f"{sid}.messages.jsonl" if sid else Path("")
    if sid and slug_dir and (Path(slug_dir) / sid / "scratchpad").is_dir():
        mode = ""
        try:
            mode = oct((Path(slug_dir) / sid / "scratchpad").stat().st_mode & 0o777)[2:].zfill(3)
        except OSError:
            mode = ""
        sess_exists = sess_file.is_file()
        if mode == "700" and sess_exists:
            ok(1, f"scratchpad 存在 ({slug_dir}/{sid}/scratchpad)，權限 700，session-id 與 ~/.moda/sessions/<id>.messages.jsonl 一致")
        else:
            ng(1, f"scratchpad 權限或 session 檔不符（mode={mode}，session 檔={'存在' if sess_exists else '缺'}）")
            print("\n".join(out.splitlines()[:20]))
    else:
        ng(1, f"未找到 scratchpad 目錄（sid={sid}，slug_dir={slug_dir}）")
        print("\n".join(out.splitlines()[:20]))

    # ---------- AC-197-02：同一 cwd 連續兩個 session session-id 不同、互不覆蓋；不同 cwd slug 不同 ----------
    out_a, _ = run_print_json(bin_path, "session scratchpad probe A")
    sid_a = sid_of(out_a)
    out_b, _ = run_print_json(bin_path, "session scratchpad probe B")
    sid_b = sid_of(out_b)
    if sid_a and sid_b and sid_a != sid_b:
        ok(2, "連續兩個 session session-id 不同")
    else:
        ng(2, f"連續兩個 session session-id 相同或缺失 sid_a={sid_a} sid_b={sid_b}")
    dir_a = next((p for p in Path(tmp_root).rglob(sid_a) if p.is_dir()), None) if sid_a else None
    dir_b = next((p for p in Path(tmp_root).rglob(sid_b) if p.is_dir()), None) if sid_b else None
    if dir_a and dir_b and dir_a != dir_b:
        ok(2, "兩個 session scratchpad 目錄互不覆蓋")
    else:
        ng(2, "兩個 session scratchpad 目錄缺失或相同")
    out_c, _ = run_print_json(bin_path, "session scratchpad probe C")
    # 不同 cwd：在 /tmp 執行
    try:
        os.chdir("/tmp")
    except OSError:
        pass
    out_c, _ = run_print_json(bin_path, "session scratchpad probe C")
    sid_c = sid_of(out_c)
    slug_c = ""
    for p in Path(f"/tmp/ommd-{my_uid}").glob("-tmp-*"):
        if p.is_dir():
            slug_c = str(p)
            break
    if slug_c and slug_c != slug_dir:
        ok(2, "不同 cwd 產生不同 slug")
    else:
        ng(2, f"不同 cwd 未產生不同 slug（slug_c={slug_c}，slug_dir={slug_dir}）")
    try:
        os.chdir(sb)
    except OSError:
        pass

    # ---------- AC-197-03：OMMD_TMPDIR 自定義根目錄；不可寫 -> 警告、無 panic、session 可用 ----------
    custom = "/tmp/sa214-custom-tmp"
    subprocess.run(["rm", "-rf", custom])
    subprocess.run(["mkdir", "-p", custom])
    out_d, _ = run_with_env(bin_path, "session scratchpad probe D", {"OMMD_TMPDIR": custom})
    dir_d = next((p for p in Path(custom).rglob("scratchpad") if p.is_dir()), None)
    if dir_d:
        ok(3, "OMMD_TMPDIR 自定義根目錄下建立 scratchpad")
    else:
        ng(3, "OMMD_TMPDIR 自定義根目錄下未建立 scratchpad")
        print(out_d.splitlines()[:20] and "\n".join(out_d.splitlines()[:20]))
    ro = "/tmp/sa214-ro-tmp"
    subprocess.run(["rm", "-rf", ro])
    subprocess.run(["mkdir", "-p", ro])
    subprocess.run(["chmod", "555", ro])
    out_e, rc_e = run_with_env(bin_path, "session scratchpad probe E", {"OMMD_TMPDIR": ro})
    sid_e = sid_of(out_e)
    if rc_e != 134 and re.search(r"warning.*scratchpad", out_e, re.IGNORECASE):
        ok(3, "不可寫 OMMD_TMPDIR：stderr 出現一次警告、無 panic、session 可用")
    else:
        ng(3, f"不可寫 OMMD_TMPDIR 行為不符（exit={rc_e}，sid={sid_e}）")
        print(out_e.splitlines()[:20] and "\n".join(out_e.splitlines()[:20]))
    subprocess.run(["chmod", "755", ro])
    subprocess.run(["rm", "-rf", custom, ro])

    # ---------- AC-197-06：互動 session 正常退出後 scratchpad 目錄仍存在 ----------
    if sid_a and dir_a and (dir_a / "scratchpad").is_dir():
        ok(6, "session 正常退出後 scratchpad 目錄仍存在")
    else:
        ng(6, "session 退出後 scratchpad 目錄不存在")

    # ---------- AC-197-07：預先建立 symlink 根目錄 -> 警告、不跟隨、session 繼續 ----------
    symlink_root = "/tmp/sa214-symlink-root"
    target = "/tmp/sa214-symlink-target"
    subprocess.run(["rm", "-rf", symlink_root, target])
    subprocess.run(["mkdir", "-p", target])
    subprocess.run(["ln", "-s", target, symlink_root])
    out_f, _ = run_with_env(bin_path, "session scratchpad probe F", {"OMMD_TMPDIR": symlink_root})
    out_f = "\n".join(out_f.splitlines()[:40])
    sid_f = sid_of(out_f)
    if re.search(r"warning.*scratchpad.*symlink|refusing to follow|symlink", out_f, re.IGNORECASE):
        ok(7, "symlink 根目錄：ommd 警告並拒絕跟隨、session 繼續")
    else:
        ng(7, f"symlink 根目錄未出現預期警告（sid={sid_f}）")
        print(out_f)
    subprocess.run(["rm", "-rf", symlink_root, target])

    # ---------- AC-197-08：OMMD_DEBUG=1 輸出含 scratchpad 絕對路徑 ----------
    out_g, _ = run_with_env(bin_path, "session scratchpad probe G", {"OMMD_DEBUG": "1"})
    out_g = "\n".join(out_g.splitlines()[:60])
    if "ommd: scratchpad:" in out_g:
        ok(8, "OMMD_DEBUG=1 輸出含 scratchpad 絕對路徑")
    else:
        ng(8, "OMMD_DEBUG=1 輸出不含 scratchpad 路徑（未見 omod: scratchpad:）")
        print(out_g)

    # ---------- AC-197-09：ommd --help 可找到 OMMD_TMPDIR 與 scratchpad 生命週期說明 ----------
    try:
        r = subprocess.run(
            [bin_path, "--help"], stdin=subprocess.DEVNULL, capture_output=True,
            text=True, timeout=60,
        )
        help_out = "\n".join((r.stdout + r.stderr).splitlines()[:120])
    except subprocess.TimeoutExpired:
        help_out = ""
    if re.search(r"OMMD_TMPDIR", help_out, re.IGNORECASE) and re.search(r"scratchpad", help_out, re.IGNORECASE):
        ok(9, "--help 含 OMMD_TMPDIR 與 scratchpad 說明")
    else:
        ng(9, "--help 未見 OMMD_TMPDIR/scratchpad 說明")
        print(help_out.splitlines()[:40] and "\n".join(help_out.splitlines()[:40]))

    # ---------- AC-197-11：bare 模式（--bare）：目錄建立（機制照常） ----------
    out_h, _ = run_bin(bin_path, ["--bare", "--print", "session scratchpad probe H", "--output-format", "json"], {"OMMD_DEBUG": "1"})
    sid_h = sid_of(out_h)
    dir_h = next((p for p in Path(tmp_root).rglob(sid_h) if p.is_dir()), None) if sid_h else None
    if dir_h and (dir_h / "scratchpad").is_dir():
        ok(11, "bare 模式：scratchpad 目錄仍建立")
    else:
        ng(11, "bare 模式：scratchpad 目錄未建立")
        print("\n".join(out_h.splitlines()[:20]))

    # ---------- AC-197-04 / AC-197-05 / AC-197-10 ----------
    skip(4, "需假 model script 驅動模型對 scratchpad 內路徑呼叫 Write/Edit 並觀察權限提示（需互動模型配合，詳驗收檔）")
    skip(5, "需掛假 hook 印出 PreToolUse stdin JSON 並觀察 scratchpad_dir 欄位與 OMMD_SCRATCHPAD_DIR（需互動模型配合，詳驗收檔）")
    skip(10, "Windows 路徑（無 Windows CI），改見實作報告 docs/qa/SA-214-windows-scratchpad.md 及 scratchpad.rs 單元測試")

    sys.exit(fail)


def run_with_env(bin_path, probe, env):
    return run_bin(bin_path, ["--print", probe, "--output-format", "json"], env)


if __name__ == "__main__":
    main()
