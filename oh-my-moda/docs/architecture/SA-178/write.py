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
W='/tmp/c/w'; M='/tmp/c/h/.claude/projects/-tmp-c-w/memory'
FM='---\nname: t\ndescription: d\nmetadata:\n  type: project\n---\n\nbody\n'
def show(label,paths,calls,**kw):
    r=run(W,calls=calls,**kw)
    print('##',label,'rc',r.returncode)
    for e,t in results(): print('   結果','ERR' if e else 'ok',t)
    for p in paths:
        if os.path.exists(p):
            s=open(p).read(); print('   檔',p[-30:],'行',s.count('\n'),'字元',len(s),json.dumps(s[:260],ensure_ascii=False))
        else: print('   檔不存在',p)
    sys.stdout.flush()
def seed(p,s):
    def f(): os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w').write(s)
    return f
t=M+'/t.md'; idx=M+'/MEMORY.md'
show('Write 新 topic（有 frontmatter）',[t],[('Write',{'file_path':t,'content':FM})])
show('Write 無 frontmatter',[t],[('Write',{'file_path':t,'content':'plain\n'})])
show('Write frontmatter 無 metadata',[t],[('Write',{'file_path':t,'content':'---\nname: t\n---\nb\n'})])
show('Write 自帶舊 modified',[t],[('Write',{'file_path':t,'content':'---\nname: t\nmodified: 2000-01-01T00:00:00Z\n---\nb\n'})])
show('Edit 既有 topic',[t],[('Read',{'file_path':t}),('Edit',{'file_path':t,'old_string':'body','new_string':'body2'})],pre=seed(t,FM))
show('Write MEMORY.md 有 frontmatter',[idx],[('Write',{'file_path':idx,'content':FM})])
show('Write MEMORY.md 恰 200 行',[idx],[('Write',{'file_path':idx,'content':'- x\n'*200})])
show('Write MEMORY.md 201 行',[idx],[('Write',{'file_path':idx,'content':'- x\n'*201})])
show('Write MEMORY.md 250 行',[idx],[('Write',{'file_path':idx,'content':'- x\n'*250})])
show('Write MEMORY.md 30000 字元',[idx],[('Write',{'file_path':idx,'content':('- '+'y'*297+'\n')*100})])
show('Write MEMORY.md 近限 190 行',[idx],[('Write',{'file_path':idx,'content':'- x\n'*190})])
show('Edit MEMORY.md 使超限',[idx],[('Read',{'file_path':idx}),('Edit',{'file_path':idx,'old_string':'- end','new_string':'- end\n- more'})],pre=seed(idx,'- x\n'*199+'- end\n'))
show('子目錄 topic',[M+'/sub/s.md'],[('Write',{'file_path':M+'/sub/s.md','content':FM})])
show('對照：cwd 外一般檔',['/tmp/c/out.md'],[('Write',{'file_path':'/tmp/c/out.md','content':FM})])
show('對照：同專案 memory 外',[M+'/../n.md'],[('Write',{'file_path':os.path.normpath(M+'/../n.md'),'content':FM})])
show('停用自動記憶後寫入',[t],[('Write',{'file_path':t,'content':FM})],settings={'autoMemoryEnabled':False})
show('plan 模式',[t],[('Write',{'file_path':t,'content':FM})],args=['--permission-mode','plan'])
show('dontAsk 模式',[t],[('Write',{'file_path':t,'content':FM})],args=['--permission-mode','dontAsk'])
show('deny Edit 規則',[t],[('Write',{'file_path':t,'content':FM})],settings={'permissions':{'deny':['Edit(~/.claude/**)']}})
C='/tmp/c/custom'
show('user autoMemoryDirectory',[C+'/t.md'],[('Write',{'file_path':C+'/t.md','content':FM})],settings={'autoMemoryDirectory':C})
show('user autoMemoryDirectory：MEMORY.md 250 行',[C+'/MEMORY.md'],[('Write',{'file_path':C+'/MEMORY.md','content':'- x\n'*250})],settings={'autoMemoryDirectory':C})
show('project autoMemoryDirectory（已信任）',[C+'/t.md'],[('Write',{'file_path':C+'/t.md','content':FM})],psettings={'autoMemoryDirectory':C})
show('local autoMemoryDirectory 指向 cwd 內',[W+'/mem/t.md'],[('Write',{'file_path':W+'/mem/t.md','content':FM})],psettings={'autoMemoryDirectory':W+'/mem'})
show('--settings autoMemoryDirectory',[C+'/t.md'],[('Write',{'file_path':C+'/t.md','content':FM})],args=['--settings',json.dumps({'autoMemoryDirectory':C})])
os._exit(0)
