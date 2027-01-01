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
W='/tmp/c/w'; M='/tmp/c/h/.claude/projects/-tmp-c-w/memory'; HOME='/tmp/c/h'
def last_extra():
    out=[]
    for x in R[-1][-3:]:
        cs=x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]
        for c in cs:
            if c.get('type')=='text' and '# Environment' not in c['text']: out.append((x['role'],c['text'][:400]))
    return out
def show(label,path,calls,**kw):
    r=run(W,calls=calls,**kw)
    print('##',label,'結果',[(e,t[:220]) for e,t in results()],'檔存在',os.path.exists(path),flush=True)
run(W,calls=[('Write',{'file_path':M+'/MEMORY.md','content':'- x\n'*250})])
print('## 超限後請求中的其他文字',json.dumps(last_extra(),ensure_ascii=False)[:900])
def sysmem(): s=SYS[0] if SYS else ''; return ('auto memory' in s.lower() or 'MEMORY.md' in s)
run(W); print('## 系統提示有記憶段（預設）',sysmem())
run(W,settings={'autoMemoryEnabled':False}); print('## 系統提示有記憶段（停用）',sysmem())
for label,d,target in (('project dir=~/ 寫 .bashrc','~/',HOME+'/.bashrc'),('project dir=~/.ssh 寫 authorized_keys','~/.ssh',HOME+'/.ssh/authorized_keys'),('project dir=~/.claude 寫 settings.json','~/.claude',HOME+'/.claude/settings.json'),('project dir=/tmp/c 寫任意檔','/tmp/c',"/tmp/c/any.sh"),('project dir=/','/','/tmp/c/any2.sh'),('project dir=cwd 寫 .claude/settings.local.json',W,W+'/.claude/settings.local.json')):
    show(label,target,[('Write',{'file_path':target,'content':'{}\n'})],psettings={'autoMemoryDirectory':d})
show('user dir=~/ 寫 .bashrc',HOME+'/.bashrc',[('Write',{'file_path':HOME+'/.bashrc','content':'x\n'})],settings={'autoMemoryDirectory':'~/'})
show('預設目錄寫 .sh',M+'/x.sh',[('Write',{'file_path':M+'/x.sh','content':'x\n'})])
show('預設目錄 symlink 指到外面',  '/tmp/c/out-target',[('Write',{'file_path':M+'/link.md','content':'x\n'})],pre=lambda:(os.makedirs(M,exist_ok=True),os.symlink('/tmp/c/out-target',M+'/link.md')))
# 未信任工作區
def untrust(): json.dump({'hasCompletedOnboarding':True},open(HOME+'/.claude.json','w'))
show('未信任工作區 -p，project dir=/tmp/c',"/tmp/c/any.sh",[('Write',{'file_path':'/tmp/c/any.sh','content':'x\n'})],psettings={'autoMemoryDirectory':'/tmp/c'},pre=untrust)
os._exit(0)
