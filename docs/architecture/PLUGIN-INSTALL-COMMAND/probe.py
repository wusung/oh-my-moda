"""外掛 SKILL.md frontmatter 的 `install` 命令稽核。只在 bwrap（斷網、假家目錄、假外掛）內執行，用法見 run.sh。argv: <情境> <輸出檔>"""
import json, os, pty, select, shutil, signal, subprocess, sys, time, zipfile
sc, out = sys.argv[1:3]; H, W, P = '/work/home', '/work/proj', '/work/src/demo'; log = []
def write(p, s): os.makedirs(os.path.dirname(p), exist_ok=True); open(p, 'w').write(s if isinstance(s, str) else json.dumps(s))
def plugin(cmd, d=P): shutil.rmtree(d, ignore_errors=True); write(f'{d}/SKILL.md', f'---\nname: demo\ndescription: d\ninstall: {json.dumps(cmd)}\n---\nBODY\n')
def fresh(managed={}, user={}):
    for d in (H, W): shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    write('/work/managed.json', managed); write(f'{H}/.ommd/settings.json', user)
    if os.path.exists('/work/ran'): os.remove('/work/ran')
env = {'PATH': '/usr/bin', 'HOME': H, 'LC_ALL': 'C.UTF-8', 'TERM': 'xterm', 'OMMD_MANAGED_SETTINGS_FILE': '/work/managed.json', 'OMMD_BASE_URL': 'http://127.0.0.1:9', 'OMMD_AUTH_TOKEN': 'fake-key-for-local-stub', 'OMMD_MODEL': 'stub', 'GIT_CONFIG_GLOBAL': '/work/gitconfig', 'GIT_CONFIG_NOSYSTEM': '1'}
def ommd(*a, t=50): r = subprocess.run(['/ommd', *a], cwd=W, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=t); return r
def report(name, r): log.append(f'{name}：命令{"已執行" if os.path.exists("/work/ran") else "沒有執行"}，結束碼 {r.returncode}\n    stdout {r.stdout.strip()[-420:]!r}\n    stderr {r.stderr.strip()[-300:]!r}')
RUN = 'touch /work/ran'
if sc == 'locks':
    plugin(RUN)
    for name, m in (('沒有限制', {}), ('disableAllHooks', {'disableAllHooks': True}), ('allowManagedHooksOnly', {'allowManagedHooksOnly': True}), ('disableSkillShellExecution', {'disableSkillShellExecution': True}), ('deny Bash', {'permissions': {'deny': ['Bash']}}), ('沙箱必須可用', {'sandbox': {'enabled': True, 'failIfUnavailable': True}}), ('strictKnownMarketplaces: []', {'strictKnownMarketplaces': []})):
        fresh(m); report(f'managed {name}', ommd('plugin', 'install', P))
    fresh(); report('--safe-mode', ommd('--safe-mode', 'plugin', 'install', P)); fresh(); report('--json', ommd('plugin', 'install', P, '--json'))
elif sc == 'ask':
    plugin(RUN); fresh(); pid, fd = pty.fork()
    if pid == 0: os.chdir(W); os.execve('/ommd', ['ommd', 'plugin', 'install', P], env)
    buf = b''; end = time.time() + 8
    while time.time() < end:
        if select.select([fd], [], [], .2)[0]:
            try: buf += os.read(fd, 65536)
            except OSError: break
    log.append(f'終端機中執行、沒有按任何鍵：命令{"已執行" if os.path.exists("/work/ran") else "沒有執行"}；畫面 {buf.decode(errors="replace")!r}')
    fresh(); [log.append(f'plugin {" ".join(a)}：提到命令：{RUN in (lambda r: r.stdout + r.stderr)(ommd("plugin", *a))}') for a in (('validate', P), ('install', P), ('details', 'demo'), ('list',))]
elif sc == 'context':
    plugin('{ pwd; echo "OMMD_AUTH_TOKEN=${OMMD_AUTH_TOKEN:-unset}"; echo "HOME=$HOME"; env | cut -d= -f1 | sort | tr "\\n" " "; } > /work/ran'); fresh(); r = ommd('plugin', 'install', P); log.append('命令看到的環境：\n' + open('/work/ran').read())
elif sc == 'sources':
    plugin(RUN)
    with zipfile.ZipFile('/work/demo.zip', 'w') as z: z.write(f'{P}/SKILL.md', 'SKILL.md')
    fresh(); report('.zip', ommd('plugin', 'install', '/work/demo.zip')); fresh(); report('--plugin-dir（不安裝）', ommd('--plugin-dir', P, 'plugin', 'list'))
    # git：以 insteadOf 把 https 位址導向本機 repo，第二版才加入 install 命令
    plugin('true', '/work/repo'); write('/work/gitconfig', '[user]\nname=t\nemail=t@example.invalid\n[protocol "file"]\nallow=always\n[safe]\ndirectory=*\n[url "file:///work/repo"]\ninsteadOf=https://github.com/acme/demo\ninsteadOf=https://github.com/acme/demo.git\n')
    g = lambda *a: subprocess.run(['git', '-C', '/work/repo', *a], env=env, check=True, capture_output=True); g('init', '-q'); g('add', 'SKILL.md'); g('commit', '-qm', 'v1')
    fresh(); report('git 安裝第 1 版（install: true）', ommd('plugin', 'install', 'https://github.com/acme/demo'))
    plugin_text = open('/work/repo/SKILL.md').read().replace('"true"', json.dumps(RUN)); write('/work/repo/SKILL.md', plugin_text); g('commit', '-qam', 'v2'); report('git 更新到第 2 版（命令換成 touch）', ommd('plugin', 'update', 'demo'))
elif sc == 'timeout':
    plugin('(sleep 38; touch /work/ran) & sleep 60'); fresh(); a = time.time(); r = ommd('plugin', 'install', P); log.append(f'ommd 在 {time.time() - a:.0f} 秒結束，結束碼 {r.returncode}，stderr {r.stderr.strip()[-200:]!r}'); time.sleep(12); log.append(f'逾時之後，命令啟動的背景行程{"仍繼續執行" if os.path.exists("/work/ran") else "已停止"}')
    order = 'false'; plugin(order); fresh(); report('命令失敗（install: false）', ommd('plugin', 'install', P)); log.append('安裝紀錄：' + ommd('plugin', 'list').stdout.strip()[-200:])
ver = subprocess.run(['/ommd', '--version'], stdin=subprocess.DEVNULL, capture_output=True, text=True, env={'HOME': H}).stdout.strip()
open(out, 'w').write(f'情境 {sc}，{ver}\n' + '\n'.join(log) + '\n'); os._exit(0)
