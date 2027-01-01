"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]; SYS=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages']); SYS.append(json.dumps(b.get('system'),ensure_ascii=False))
            if Q: call=Q.pop(0)
            if call and call[0]=='SLEEP': time.sleep(call[1]); call=None
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def run(cwd,calls=(),settings=None,psettings=None,args=(),pre=None):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs(cwd)
    os.makedirs(cwd+'/.git',exist_ok=True); open(cwd+'/.git/HEAD','w').write('ref: refs/heads/main\n')
    if settings is not None: json.dump(settings,open('/tmp/c/h/.claude/settings.json','w'))
    if psettings is not None: os.makedirs(cwd+'/.claude'); json.dump(psettings,open(cwd+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'projects':{cwd:{'hasTrustDialogAccepted':True}}},open('/tmp/c/h/.claude.json','w'))
    env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
    if pre: pre()
    Q.clear(); R.clear(); SYS.clear(); Q.extend(calls)
    r=subprocess.run([exe,'-p','go',*args],cwd=cwd,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=60)
    return r
def results():
    out=[]
    for x in (R[-1] if R else []):
        if isinstance(x['content'],list):
            for c in x['content']:
                if c.get('type')=='tool_result': out.append((c.get('is_error',False),json.dumps(c.get('content'),ensure_ascii=False)[:600]))
    return out
W='/tmp/c/w'; HOME='/tmp/c/h'; M=HOME+'/.claude/projects/-tmp-c-w/memory'
def show(label,path,**kw):
    run(W,calls=[('Write',{'file_path':path,'content':'x\n'})],**kw)
    print('##',label,[(e,t[:120]) for e,t in results()],'檔存在',os.path.exists(path),flush=True)
P=lambda d:{'psettings':{'autoMemoryDirectory':d}}
U=lambda d:{'settings':{'autoMemoryDirectory':d}}
for lv,f in (('project',P),('user',U)):
    for label,d,t in (('custom 寫 .md','/tmp/c/k','/tmp/c/k/a.md'),('custom 寫 .sh','/tmp/c/k','/tmp/c/k/a.sh'),('custom 寫 .json','/tmp/c/k','/tmp/c/k/a.json'),('dir=~/ 寫 ~/notes.md','~/',HOME+'/notes.md'),('dir=~/.claude 寫 CLAUDE.md','~/.claude',HOME+'/.claude/CLAUDE.md'),('dir=~/.claude 寫 commands/x.md','~/.claude',HOME+'/.claude/commands/x.md'),('dir=~/.claude 寫 skills/s/SKILL.md','~/.claude',HOME+'/.claude/skills/s/SKILL.md'),('dir=cwd 寫 CLAUDE.md',W,W+'/CLAUDE.md'),('dir=cwd 寫 .claude/commands/y.md',W,W+'/.claude/commands/y.md'),('custom 內 .git/x.md','/tmp/c/k','/tmp/c/k/.git/x.md')):
        show(lv+' '+label,t,**f(d))
show('預設目錄 .md',M+'/ok.md')
run(W,calls=[('Write',{'file_path':M+'/MEMORY.md','content':'- x\n'*250})]); print('## 超限文字',json.dumps([c['text'] for x in R[-1] if x['role']=='system' for c in x['content'] if 'memory index' in c.get('text','')],ensure_ascii=False))
for label,body in (('201 行','- x\n'*201),('200 行','- x\n'*200),('25001 字元','y'*25000+'\n'),('25000 字元','y'*24999+'\n'),('190 行','- x\n'*190),('160 行','- x\n'*160)):
    run(W,calls=[('Write',{'file_path':M+'/MEMORY.md','content':body})])
    t=[c['text'] for x in R[-1] if x['role']=='system' for c in x['content'] if 'memory index' in c.get('text','')]
    print('## 界線',label,(t[0][:200] if t else '無提示'),flush=True)
os._exit(0)
