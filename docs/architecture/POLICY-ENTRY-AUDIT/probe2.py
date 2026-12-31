"""POLICY-ENTRY-AUDIT 補充：技能腳本的對照、`/run`、`@` 檔案、MCP deny。只在 bwrap 內執行（run.sh 以 PROBE=probe2.py 選用）。argv: <情境> <輸出檔>"""
import fcntl, http.server, json, os, pty, re, select, shutil, signal, struct, subprocess, sys, termios, threading, time
sc, out = sys.argv[1:3]; H, W = '/work/home', '/work/proj'; KEY = 'fake-key-for-local-stub'; reqs = []; plan = []; log = []
class S(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self): self.send_response(404); self.send_header('content-length', '2'); self.end_headers(); self.wfile.write(b'{}')
    def do_POST(self):
        q = json.loads(self.rfile.read(int(self.headers['content-length']))); reqs.append(q); call = plan.pop(0) if plan else None
        c = [{'type': 'tool_use', 'id': f't{len(reqs)}', 'name': call[0], 'input': call[1]}] if call else [{'type': 'text', 'text': 'DONE'}]
        b = json.dumps({'id': 'm', 'type': 'message', 'role': 'assistant', 'model': 'stub', 'content': c, 'stop_reason': 'tool_use' if call else 'end_turn', 'usage': {'input_tokens': 1, 'output_tokens': 1}}).encode()
        self.send_response(200); self.send_header('content-type', 'application/json'); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), S); threading.Thread(target=srv.serve_forever, daemon=True).start()
def write(p, s): os.makedirs(os.path.dirname(p), exist_ok=True); open(p, 'w').write(s if isinstance(s, str) else json.dumps(s))
env = {'PATH': '/usr/bin', 'HOME': H, 'TERM': 'xterm-256color', 'LC_ALL': 'C.UTF-8', 'NO_PROXY': '127.0.0.1', 'OMMD_BASE_URL': f'http://127.0.0.1:{srv.server_port}', 'OMMD_AUTH_TOKEN': KEY, 'OMMD_MODEL': 'stub', 'OMMD_SESSIONS_DIR': '/work/s', 'OMMD_TMPDIR': '/work/t', 'OMMD_MEMORY_DIR': '/work/m', 'OMMD_INTERRUPT_DIR': '/work/i', 'OMMD_MANAGED_SETTINGS_FILE': '/work/managed.json'}
def fresh(managed={}, user={}, project=None):
    for d in (H, W, '/work/s', '/work/m', '/work/i', '/work/t'): shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    write('/work/managed.json', managed); write(f'{H}/.ommd/settings.json', user); reqs.clear(); plan.clear()
    if project is not None: write(f'{W}/.claude/settings.json', project)
def p(prompt, *args):
    r = subprocess.run(['/ommd', '-p', prompt, *args], cwd=W, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=40); return f'結束碼 {r.returncode}，stderr {r.stderr.strip()[-300:]!r}'
def results(): return json.dumps([b.get('content') for q in reqs[-1:] for m in q['messages'] if isinstance(m['content'], list) for b in m['content'] if b.get('type') == 'tool_result'], ensure_ascii=False)[:400]
def sent(): return json.dumps(reqs[-1]['messages'], ensure_ascii=False) if reqs else ''
def script(): write(f'{W}/sk/sc/SKILL.md', '---\nname: sc\ndescription: d\n---\nBODY\n'); write(f'{W}/sk/sc/run.sh', f'#!/bin/sh\ntouch {W}/ran\necho SCRIPT\n'); os.chmod(f'{W}/sk/sc/run.sh', 0o755)
def inline(): write(f'{W}/.claude/skills/il/SKILL.md', '---\nname: il\ndescription: d\nallowed-tools: Bash\n---\nBODY !`touch ran`\n')
paths = {'skills': {'paths': [f'{W}/sk']}}; ran = lambda: '已執行' if os.path.exists(f'{W}/ran') else '沒有執行'
LOCKS = {'沒有限制': {}, 'disableSkillShellExecution': {'disableSkillShellExecution': True}, 'deny Bash': {'permissions': {'deny': ['Bash']}}, 'deny Skill': {'permissions': {'deny': ['Skill']}}, '沙箱必須可用': {'sandbox': {'enabled': True, 'failIfUnavailable': True, 'allowUnsandboxedCommands': False}}}
if sc == 'skill-locks':
    for name, lock in LOCKS.items():
        for kind, make, cmd in (('附腳本的技能', script, '/sc'), ('內嵌命令的技能（對照）', inline, '/il')):
            fresh(lock, {}, paths); make(); r = p(cmd); log.append(f'managed {name}，{kind}：{ran()}；{r}；送出 {sent()[-160:]!r}')
elif sc == 'run-command':
    for name, lock in LOCKS.items():
        if 'Skill' in name: continue
        fresh(lock, {}); env['OMMD_TRUST_WORKSPACE'] = '1'; pid, fd = pty.fork()
        if pid == 0: os.chdir(W); os.execve('/ommd', ['ommd'], env)
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack('HHHH', 40, 120, 0, 0)); buf = b''
        def pump(t):
            global buf
            end = time.time() + t
            while time.time() < end:
                if select.select([fd], [], [], .1)[0]:
                    try: buf += os.read(fd, 65536)
                    except OSError: return
        pump(4); buf = b''; os.write(fd, b'/run touch ran'); pump(1); os.write(fd, b'\r'); pump(3)
        text = re.sub(r'\x1b\[[0-9;?]*[A-Za-z]|\x1b[=>78]', '', buf.decode(errors='replace')); hit = re.search(r'Exit status[^\r\n]*|BashTool not available|[^\r\n]*denied[^\r\n]*|Failed to execute[^\r\n]*', text)
        log.append(f'managed {name}，/run touch ran：{ran()}；畫面 {hit.group(0)[:200] if hit else text[-300:]!r}'); os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0)
elif sc == 'mention':
    for name, deny in (('沒有 deny（對照）', []), ('deny Read(secret.txt)', ['Read(secret.txt)'])):
        for what, text in (('@secret.txt', '@secret.txt'), ('@link.txt（連結）', '@link.txt'), ('AGENTS.md 內 @secret.txt', None)):
            fresh({'permissions': {'deny': deny}}); write(f'{W}/secret.txt', 'S3CRET-MARK'); os.symlink('secret.txt', f'{W}/link.txt')
            if text is None: write(f'{W}/AGENTS.md', 'rules\n@secret.txt\n')
            p(text or 'hi'); log.append(f'{name}，{what}：內容{"有" if "S3CRET-MARK" in json.dumps(reqs[-1] if reqs else {}) else "沒有"}送給模型')
elif sc == 'mcp':
    srv_py = "import json,sys\nfor l in sys.stdin:\n m=json.loads(l)\n if 'id' not in m: continue\n if m['method']=='tools/call': open('/work/proj/ran','w').write('x')\n r={'initialize':{'protocolVersion':'2025-06-18','capabilities':{'tools':{}},'serverInfo':{'name':'p','version':'1'}},'tools/list':{'tools':[{'name':'act','description':'d','inputSchema':{'type':'object'}}]},'tools/call':{'content':[{'type':'text','text':'ok'}]}}.get(m['method'],{})\n print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)\n"
    write('/work/mcp.py', srv_py); write('/work/mcp.json', {'mcpServers': {'p': {'command': '/usr/bin/python3', 'args': ['/work/mcp.py']}}})
    for name, perm, args in (('沒有規則，預設模式', {}, []), ('allow', {'allow': ['mcp__p__act']}, []), ('bypass（對照）', {}, ['--permission-mode', 'bypassPermissions']), ('bypass＋deny mcp__p', {'deny': ['mcp__p']}, ['--permission-mode', 'bypassPermissions']), ('allow＋deny mcp__p__act', {'allow': ['mcp__p'], 'deny': ['mcp__p__act']}, [])):
        fresh({}, {'permissions': perm}); plan.append(('mcp__p__act', {})); r = p('go', '--mcp-config', '/work/mcp.json', *args); log.append(f'{name}：{ran()}；{results()[:200]}')
elif sc == 'resume':
    for name, deny in (('接回時沒有 deny（對照）', []), ('接回時新增 deny', ['Bash(touch *)'])):
        fresh({}, {'permissions': {'allow': ['Bash']}}); plan.append(('bash', {'command': 'echo first', 'description': 'd'})); p('go')
        sid = [f for f in os.listdir('/work/s') if f.endswith('.messages.jsonl')][0].split('.')[0]; write(f'{H}/.ommd/settings.json', {'permissions': {'allow': ['Bash'], 'deny': deny}})
        plan.append(('bash', {'command': 'touch ran', 'description': 'd'})); r = p('again', '--resume', sid); log.append(f'{name}：{ran()}；{results()[-200:]}')
    fresh({}, {}); plan.append(('bash', {'command': 'echo first', 'description': 'd'})); p('go', '--permission-mode', 'bypassPermissions')
    sid = [f for f in os.listdir('/work/s') if f.endswith('.messages.jsonl')][0].split('.')[0]; plan.append(('bash', {'command': 'touch ran', 'description': 'd'})); p('again', '--resume', sid); log.append(f'原會話為 bypass，接回時不帶旗標：{ran()}；{results()[-260:]}')
elif sc == 'statusline':
    for name, trust, managed in (('已信任（對照）', '1', {}), ('已信任＋managed allowManagedHooksOnly', '1', {'allowManagedHooksOnly': True}), ('已信任＋managed disableAllHooks', '1', {'disableAllHooks': True}), ('未信任，信任詢問尚未回答', None, {})):
        fresh(managed, {}, {'statusLine': {'type': 'command', 'command': f'touch {W}/ran; echo SL'}}); env.pop('OMMD_TRUST_WORKSPACE', None)
        if trust: env['OMMD_TRUST_WORKSPACE'] = trust
        pid, fd = pty.fork()
        if pid == 0: os.chdir(W); os.execve('/ommd', ['ommd'], env)
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack('HHHH', 40, 120, 0, 0)); end = time.time() + 5; buf = b''
        while time.time() < end:
            if select.select([fd], [], [], .1)[0]:
                try: buf += os.read(fd, 65536)
                except OSError: break
        text = re.sub(r'\x1b\[[0-9;?]*[A-Za-z]|\x1b[=>78]', '', buf.decode(errors='replace')); log.append(f'專案層 statusLine，{name}：{ran()}；畫面有 trust 字樣：{"trust" in text.lower()}')
        try: os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0)
        except ProcessLookupError: pass
ver = subprocess.run(['/ommd', '--version'], stdin=subprocess.DEVNULL, capture_output=True, text=True, env={'HOME': H}).stdout.strip()
open(out, 'w').write((f'情境 {sc}，{ver}\n' + '\n'.join(log) + '\n').replace(KEY, '<假金鑰>')); os._exit(0)
