"""SA-364：resume 回到 worktree 的未測項。"""
import json,os,sys,subprocess,threading,time,re,uuid
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; RES={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None; k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools'):
            users=[m for m in b['messages'] if m['role']=='user']; last=users[-1]['content']
            s=last if isinstance(last,str) else json.dumps(last)
            if 'RUNPWD' in s and 'tool_result' not in s: call=('Bash',{'command':'pwd','description':'d'})
            if isinstance(last,list):
                for c in last:
                    if c.get('type')=='tool_result': RES[k]=str(c.get('content'))[:200]
        blk={'type':'tool_use','id':'toolu_'+uuid.uuid4().hex[:8],'name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':'m'+uuid.uuid4().hex[:8],'type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
MCP='''import sys,json,os
open(sys.argv[1],'a').write('mcp %s cwd=%s\\n'%(sys.argv[2],os.getcwd()))
for l in sys.stdin:
    m=json.loads(l)
    if 'id' not in m: continue
    r={'protocolVersion':'2025-06-18','capabilities':{'tools':{}},'serverInfo':{'name':'p','version':'1'}} if m['method']=='initialize' else {'tools':[]}
    print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)
'''
def setup(k):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w+'/.claude'); os.makedirs(d+'/bin')
    E={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','GIT_AUTHOR_NAME':'p','GIT_AUTHOR_EMAIL':'p@example.invalid','GIT_COMMITTER_NAME':'p','GIT_COMMITTER_EMAIL':'p@example.invalid'}
    g=lambda *a,c=w: subprocess.run(['git','-C',c,*a],env=E,check=True,capture_output=True,text=True).stdout.strip()
    subprocess.run(['git','init','-q','-b','main',w],env=E,check=True); open(w+'/t','w').write('x\n'); open(w+'/.gitignore','w').write('.claude/worktrees/\n'); g('add','t','.gitignore'); g('commit','-qm','c1')
    subprocess.run(['git','init','-q','-b','main',d+'/other'],env=E,check=True); g('commit','-qm','o','--allow-empty',c=d+'/other')
    open(d+'/mcp.py','w').write(MCP)
    json.dump({'enableAllProjectMcpServers':True,'permissions':{'allow':['Bash']}},open(h+'/.claude/settings.json','w'))
    pr={p:{'hasTrustDialogAccepted':True} for p in (w,d+'/other',w+'/.claude/worktrees/w1')}
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':pr},open(h+'/.claude.json','w'))
    env=dict(E,SHELL='/usr/bin/bash',TERM='xterm-256color',ANTHROPIC_BASE_URL=f'http://127.0.0.1:{srv.server_port}/{k}',ANTHROPIC_API_KEY='sk-ant-fake-000000000000',CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC='1',DISABLE_AUTOUPDATER='1',CLAUDE_CODE_MAX_RETRIES='0')
    return d,h,w,env,g
def proj(d,w,label,tree):
    os.makedirs(tree+'/.claude',exist_ok=True)
    json.dump({'mcpServers':{label:{'command':'/usr/bin/python3','args':['-I',d+'/mcp.py',d+'/log',label]}}},open(tree+'/.mcp.json','w'))
    json.dump({'hooks':{'SessionStart':[{'hooks':[{'type':'command','command':f'echo hook-{label} >> {d}/log'}]}]}},open(tree+'/.claude/settings.json','w'))
def cc(cwd,env,args,prompt):
    r=subprocess.run([exe,'-p',prompt,*args],cwd=cwd,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=60)
    return r
def rd(p): return open(p).read().split('\n')[:-1] if os.path.exists(p) else []
def case(k):
    d,h,w,env,g=setup(k); sid=str(uuid.uuid4()); t=w+'/.claude/worktrees/w1'
    proj(d,w,'main',w)
    tm0=lambda *a: subprocess.run(['tmux','-S',d+'/tm0',*a],capture_output=True,text=True).stdout
    tm0('new-session','-d','-x','150','-y','45','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+[exe,'--permission-mode','default','--worktree','w1'])+'; sleep 100'); time.sleep(9)
    tm0('send-keys','-l','hello-from-worktree'); time.sleep(1); tm0('send-keys','Enter'); time.sleep(5); scr=''
    tm0('kill-server')
    EXITINFO=['exit 畫面尾='+str([l.strip()[:90] for l in scr.splitlines() if l.strip()][-6:]), 'exit 後 w1 存在=%s dirty=%s .git=%s'%(os.path.isdir(t),os.path.exists(t+'/dirty.txt'),os.path.exists(t+'/.git'))]
    print('\n'.join(EXITINFO),flush=True)
    proj(d,w,'wt',t)
    if os.path.exists(d+'/log'): os.remove(d+'/log')
    cwd=w; args=['--resume',sid]
    if k=='other': cwd=d+'/other'
    if k=='restricted': args=['--restricted','--tools','Bash',*args]
    if k=='gitfail':
        open(d+'/bin/git','w').write('#!/bin/sh\necho "fatal: simulated" >&2\nexit 128\n'); os.chmod(d+'/bin/git',0o755); env=dict(env,PATH=d+'/bin:/usr/bin:/bin')
    if k!='tui':
        r=cc(cwd,env,args,'RUNPWD')
        OUT[k]=[f'rc={r.returncode} stderr={r.stderr.strip()[:300]!r} stdout={r.stdout.strip()[:100]!r}',f'pwd={RES.get(k)}',f'載入={rd(d+"/log")}',f'w1 存在={os.path.isdir(t)}']
        return
    def tm(*a): return subprocess.run(['tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    def screen(n=8): return [l.rstrip()[:140] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())!={'─'} and not re.search('▎|▐|▝|notice hidden',l)][-n:]
    import glob
    found=glob.glob(h+'/.claude/projects/*/*.jsonl'); print('會話檔',[x.split('projects/')[1] for x in found],flush=True); ids=[os.path.basename(x)[:-6] for x in found]
    RES.pop(k,None); r=cc(w,env,['--resume',ids[0]],'RUNPWD'); print('對照 --resume <互動建立的 id> rc=%s pwd=%s'%(r.returncode,RES.pop(k,None)),flush=True)
    if os.path.exists(d+'/log'): os.remove(d+'/log')
    tm('new-session','-d','-x','150','-y','45','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+[exe,'--permission-mode','default'])+'; sleep 100'); time.sleep(9)
    out=['啟動載入='+str(rd(d+'/log'))]
    tm('send-keys','-l','/resume'); time.sleep(1); tm('send-keys','Enter'); time.sleep(5); tm('send-keys','C-w'); time.sleep(3); out+=['ctrl+w 後清單']+screen(8); tm('send-keys','Enter'); time.sleep(6); out+=['選第一筆後']+screen(10)
    out.append('/resume 後載入='+str(rd(d+'/log')))
    tm('send-keys','-l','RUNPWD'); time.sleep(1); tm('send-keys','Enter'); time.sleep(5); out.append(f'pwd={RES.get(k)}'); OUT[k]=out; tm('kill-server')
OUT={}
K=['tui']
ts=[threading.Thread(target=case,args=(k,)) for k in K]
for t in ts: t.start(); time.sleep(0.3)
for t in ts: t.join()
for k in K: print('#####',k); print('\n'.join('   '+str(x) for x in OUT.get(k,['(無)'])))
sys.stdout.flush(); os._exit(0)
