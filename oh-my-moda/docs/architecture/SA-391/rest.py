"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages'])
            if Q: call=Q.pop(0)
            if call and call[0]=='SLEEP': time.sleep(call[1]); call=None
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
W='/tmp/c/w'; HOME='/tmp/c/h'
def sh(c,cwd=W): return subprocess.run(['/usr/bin/bash','-c',c],cwd=cwd,env={'HOME':HOME,'PATH':'/usr/bin:/bin'},capture_output=True,text=True).stdout.strip()
def repo(remote=False,branch='feat',extra=''):
    shutil.rmtree('/tmp/c',True); os.makedirs(HOME+'/.claude'); os.makedirs(W)
    sh('git config --global user.email a@b.c; git config --global user.name a; git config --global init.defaultBranch main')
    sh('git init -q; echo "*.log" >.gitignore; echo base>f; git add -A; git commit -qm C0-base')
    if remote:
        sh('git init -q --bare /tmp/c/origin.git; git remote add origin /tmp/c/origin.git; git push -q origin main; git remote set-head origin main')
        sh('echo m>m; git add -A; git commit -qm C1-local-main')
    if branch!='main': sh('git checkout -qb '+branch+'; echo x>feat.txt; git add -A; git commit -qm C2-feat')
    sh('echo dirty>uncommitted.txt')
    if extra: sh(extra)
    json.dump({'hasCompletedOnboarding':True,'projects':{W:{'hasTrustDialogAccepted':True}}},open(HOME+'/.claude.json','w'))
def claude(calls,cwd=W,args=(),settings=None):
    if settings is not None: json.dump(settings,open(HOME+'/.claude/settings.json','w'))
    env={'HOME':HOME,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
    Q.clear(); R.clear(); Q.extend(calls)
    r=subprocess.run([exe,'-p','go','--allowedTools','Bash','Agent','Write','EnterWorktree','ExitWorktree',*args],cwd=cwd,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=60)
    seen={}
    for m in R:
        for x in m:
            if isinstance(x['content'],list):
                for c in x['content']:
                    if c.get('type')=='tool_result': seen.setdefault((c['tool_use_id'],json.dumps(c.get('content'),ensure_ascii=False)[:700]),c.get('is_error',False))
    for (i,t),e in seen.items(): print('     ','ERR' if e else 'ok',t)
    if r.returncode or r.stderr: print('      rc',r.returncode,r.stderr[:300])
    return r
def log(): return sh('git log --all --format="%h=%s" | tr "\\n" " "')
PROBE=('Bash',{'command':'echo "START $(git log -1 --format=%s) @ $(git branch --show-current) pwd=$(pwd) files=$(ls | tr \\\\n ,)"'})
EW=('EnterWorktree',{'name':'t1'})
def AG(t='general-purpose',**kw): return ('Agent',{'description':'d','prompt':'p','subagent_type':t,'run_in_background':False,**kw})
ISO=[AG(isolation='worktree'),PROBE]
def wts(): return [os.path.relpath(l.split()[0],'/tmp/c') for l in sh('git worktree list').splitlines()]
# 2 清除
for label,cmd in (('無任何變更','true'),('只有 ignored 新檔','echo z > build.log'),('untracked 新檔','echo z > new.txt'),('只有新 commit','echo z>c.txt && git add -A && git commit -qm sub'),('ignored 目錄','mkdir -p out && echo "out/" >> "$(git rev-parse --git-common-dir)/info/exclude" && echo z > out/a')):
    repo(); print('## 清除',label); claude([AG(isolation='worktree'),('Bash',{'command':cmd})]); print('   剩下',wts(),flush=True)
# 3 啟動位置
where=('Bash',{'command':'echo "AT pwd=$(pwd) head=$(git log -1 --format=%s)"'})
repo(extra='mkdir sub; echo s>sub/s; git add sub; git commit -qm C3-sub'); print('## 子目錄啟動 isolation'); claude([AG(isolation='worktree'),where],cwd=W+'/sub'); print('   list',wts(),flush=True)
repo(extra='mkdir sub; echo s>sub/s; git add sub; git commit -qm C3-sub'); print('## 子目錄啟動 EnterWorktree'); claude([EW,where],cwd=W+'/sub'); print('   list',wts(),flush=True)
for label,calls in (('isolation',[AG(isolation='worktree'),where]),('EnterWorktree',[EW,where])):
    repo(); sh('git worktree add -q /tmp/c/linked -b linked; cd /tmp/c/linked && echo l>l && git add -A && git commit -qm C4-linked')
    d=json.load(open(HOME+'/.claude.json')); d['projects']['/tmp/c/linked']={'hasTrustDialogAccepted':True}; json.dump(d,open(HOME+'/.claude.json','w'))
    print('## 主會話在 linked worktree',label); claude(calls,cwd='/tmp/c/linked'); print('   list',wts(),flush=True)
# 4 plan 與 --agent
repo(); print('## plan 模式 isolation'); claude([AG(isolation='worktree'),where],args=['--permission-mode','plan']); print('   list',wts(),flush=True)
def agentfile(name,fm):
    os.makedirs(HOME+'/.claude/agents',exist_ok=True); open(f'{HOME}/.claude/agents/{name}.md','w').write(f'---\nname: {name}\ndescription: d\n{fm}---\nbody\n')
repo(); agentfile('iso','isolation: worktree\n'); print('## --agent 主會話 isolation: worktree'); claude([where],args=['--agent','iso']); print('   list',wts(),flush=True)
repo(); agentfile('iso','isolation: worktree\n'); print('## 對照：Agent 工具呼叫 frontmatter isolation'); claude([AG('iso'),where]); print('   list',wts(),flush=True)
# 5 指示檔與內嵌 MCP
repo(extra='echo COMMITTED-MD > CLAUDE.md; mkdir -p .claude/rules; echo COMMITTED-RULE > .claude/rules/r.md; git add -A CLAUDE.md .claude; git commit -qm md; echo DIRTY-MD > CLAUDE.md; echo DIRTY-RULE > .claude/rules/r.md; echo LOCAL-MD > CLAUDE.local.md')
open('/tmp/c/m.py','w').write("""import sys,json,os
open('/tmp/c/mcp-cwd','a').write(os.getcwd()+' PROJECT_DIR='+str(os.environ.get('CLAUDE_PROJECT_DIR'))+'\\n')
for l in sys.stdin:
    m=json.loads(l); i=m.get('id'); me=m.get('method')
    if i is None: continue
    r={'protocolVersion':m['params']['protocolVersion'],'capabilities':{'tools':{}},'serverInfo':{'name':'s','version':'1'}} if me=='initialize' else {'tools':[]} if me=='tools/list' else None
    print(json.dumps({'jsonrpc':'2.0','id':i,**({'result':r} if r is not None else {'error':{'code':-32601,'message':'no'}})}),flush=True)
""")
agentfile('mc','isolation: worktree\nmcpServers:\n  - inl:\n      command: /usr/bin/python3\n      args: ["-I", "/tmp/c/m.py"]\n')
print('## 指示檔與內嵌 MCP'); claude([AG('mc'),where])
import re
for n,m in enumerate(R):
    b=json.dumps(m,ensure_ascii=False); print('   請求',n,sorted(set(re.findall(r'(?:COMMITTED|DIRTY|LOCAL)-(?:MD|RULE)',b))))
print('   系統提示 cwd',[re.findall(r'working directory: ([^\\\n]+)',json.dumps(x)) for x in R[1:2]])
print('   MCP cwd',open('/tmp/c/mcp-cwd').read() if os.path.exists('/tmp/c/mcp-cwd') else None)
os._exit(0)
