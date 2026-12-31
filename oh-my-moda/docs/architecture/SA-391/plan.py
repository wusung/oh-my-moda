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
where=('Bash',{'command':'echo "AT pwd=$(pwd)"'})
for extra in ('echo z > new.txt','true'):
    repo(); print('## plan 模式 isolation（useAutoModeDuringPlan=false）',extra); claude([AG(isolation='worktree'),('Bash',{'command':'echo "AT pwd=$(pwd)"; '+extra})],args=['--permission-mode','plan'],settings={'useAutoModeDuringPlan':False}); print('   list',sh('git worktree list'),flush=True)
repo(); print('## 只有 ignored 檔：分支是否保留'); claude([AG(isolation='worktree'),('Bash',{'command':'echo z > build.log'})]); print('   branches',sh('git branch --list "worktree-*"'),'list',sh('git worktree list'),flush=True)
os._exit(0)
