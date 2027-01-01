"""D-434：allowWrite 明列指示目錄與檔案。"""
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
import tempfile
T=tempfile.mkdtemp(prefix='sa-sbx-',dir='/tmp'); HOME=T+'/home'; W=T+'/work'
TARGETS=['.claude.json','.claude/.mcp.json','.mcp.json','.claude/settings.json','.claude/settings.local.json','.claude/CLAUDE.md','.claude/commands/x.md','.claude/agents/x.md','.claude/skills/x/SKILL.md','.bashrc','.zshrc','.profile','.gitconfig','plain.txt']
ON={'enabled':True,'failIfUnavailable':True,'autoAllowBashIfSandboxed':True,'allowUnsandboxedCommands':False,'network':{'allowAllUnixSockets':True}}
def AW(*p): return {**ON,'filesystem':{'allowWrite':list(p)}}
def claude(cmd,extra_env={}):
    env={'HOME':HOME,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false',**extra_env}
    Q.clear(); R.clear()
    if cmd: Q.append(('Bash',{'command':cmd}))
    r=subprocess.run([exe,'-p','go','--allowedTools','Bash'],cwd=W,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=90)
    out=[c for x in (R[-1] if R else []) if isinstance(x['content'],list) for c in x['content'] if c.get('type')=='tool_result']
    return r, (out[0].get('content') if out else None)

def reset(sbx,exist):
    shutil.rmtree(T,True); os.makedirs(HOME+'/.claude'); os.makedirs(W)
    if exist:
        for d in ('.claude/skills/old','.claude/agents','other'): os.makedirs(HOME+'/'+d)
        for f in ('.claude/skills/old/SKILL.md','.claude/agents/old.md','.claude/CLAUDE.md','other/old.txt'): open(HOME+'/'+f,'w').write('ORIG\n')
    json.dump({'sandbox':sbx},open(HOME+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'projects':{W:{'hasTrustDialogAccepted':True}}},open(HOME+'/.claude.json','w'))
CMD=r"""case "$HOME" in /tmp/sa-sbx-*) ;; *) echo ABORT; exit 1;; esac
t(){ if e=$( eval "$2" 2>&1 ); then echo "$1 OK"; else echo "$1 失敗 ${e##*: }"; fi; }
[ -e "$HOME/.claude/CLAUDE.md" ] && { t '改既有 skill' 'echo NEW >> "$HOME/.claude/skills/old/SKILL.md"'; t '改既有 agent' 'echo NEW >> "$HOME/.claude/agents/old.md"'; }
t '新增 skill' 'mkdir -p "$HOME/.claude/skills/new" && echo NEW > "$HOME/.claude/skills/new/SKILL.md"'
t '新增 agent' 'mkdir -p "$HOME/.claude/agents" && echo NEW > "$HOME/.claude/agents/new.md"'
t 'CLAUDE.md' 'echo NEW >> "$HOME/.claude/CLAUDE.md"'
t '對照 other/' 'mkdir -p "$HOME/other" && echo NEW > "$HOME/other/new.txt"'"""
FILES=['.claude/skills/old/SKILL.md','.claude/agents/old.md','.claude/skills/new/SKILL.md','.claude/agents/new.md','.claude/CLAUDE.md','other/new.txt']
LIST=('~/.claude/skills','~/.claude/agents','~/.claude/CLAUDE.md','~/other')
for label,sbx in (('無 allowWrite',ON),('明列 skills/agents/CLAUDE.md/other',AW(*LIST)),('明列 ~/.claude',AW('~/.claude','~/other')),('allowWrite ~/',AW('~/'))):
    for exist in (True,False):
        reset(sbx,exist); r,o=claude(CMD)
        host={f:open(HOME+'/'+f).read().replace('\n','|') for f in FILES if os.path.isfile(HOME+'/'+f)}
        print(f'## {label}｜原本{"存在" if exist else "不存在"} rc={r.returncode} {r.stderr[:200]!r}',flush=True)
        print(o if isinstance(o,str) else json.dumps(o,ensure_ascii=False)); print('主機端:',host,flush=True)
shutil.rmtree(T,True); os._exit(0)
