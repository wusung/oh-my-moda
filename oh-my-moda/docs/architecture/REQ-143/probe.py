"""frontmatter 布林寫法與 context: fork 背景行為。bwrap 斷網、假 HOME、loopback stub。"""
import json,os,re,subprocess,sys,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); tag=self.path.split('/')[2]; c=C[tag]; call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            s=json.dumps(b['messages'],ensure_ascii=False); c['reqs'].append(b)
            sub='FORKBODY' in json.dumps(b['messages'][0],ensure_ascii=False)
            if c['call'] and not sub and '"tool_result"' not in s: call=c['call']
        blk={'type':'tool_use','id':'t1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); srv.daemon_threads=True; threading.Thread(target=srv.serve_forever,daemon=True).start()
def go(tag,skills,prompt,call=None,args=()):
    base=f'/tmp/{tag}'; h=base+'/h'; w=base+'/w'; os.makedirs(w); C[tag]={'call':call,'reqs':[]}
    for n,(fm,body) in skills.items():
        os.makedirs(f'{h}/.claude/skills/{n}'); open(f'{h}/.claude/skills/{n}/SKILL.md','w').write(f'---\nname: {n}\ndescription: DESC-{n}\n{fm}\n---\n{body}\n')
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/{tag}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    r=subprocess.run([exe,'-p',prompt,'--output-format','stream-json','--verbose','--debug-file',base+'/dbg',*args],cwd=w,env=env,capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL)
    ms=[json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
    dbg=open(base+'/dbg',errors='replace').read()
    return ms,C[tag]['reqs'],r,dbg
VALS=['true','True','TRUE','"true"',"'true'",'yes','Yes','YES','"yes"','on','On','1','"1"','false','False','FALSE','"false"','no','No','NO','off','OFF','0','"0"','maybe','y','n','2','','null','~','" true "','[true]','true # c','tRue','yEs']
for field in ('disable-model-invocation','user-invocable'):
    pre='d' if field[0]=='d' else 'u'
    sk={f'{pre}{i:02}':(f'{field}: {v}',f'BODY-{pre}{i:02}') for i,v in enumerate(VALS)}; sk[pre+'none']=('x-unused: 1','BODY-none')
    ms,reqs,r,dbg=go('list'+pre,sk,'hi')
    listing=json.dumps(reqs[0],ensure_ascii=False); init=next(m for m in ms if m.get('subtype')=='init')
    print(f'### {field}（清單中有 DESC＝模型看得到；init slash_commands 有＝列為命令）')
    for i,v in list(enumerate(VALS))+[(None,'(未宣告)')]:
        n=pre+('none' if i is None else f'{i:02}')
        model='DESC-'+n+'"' in listing or re.search(r'DESC-'+n+r'(?![0-9a-z])',listing) is not None
        line=f'{v!r:12} model_listed={model} in_slash_commands={n in init.get("slash_commands",[])}'
        if field=='user-invocable':
            ms2,reqs2,r2,_=go(f'inv{n}',{n:sk[n]},'/'+n)
            res=next((m.get('result') for m in ms2 if m['type']=='result'),None)
            line+=f' /name→{"執行" if reqs2 and "BODY-" in json.dumps(reqs2[0]["messages"]) else "未執行"} result={str(res)[:90]!r}'
        else:
            ms2,reqs2,r2,_=go(f'call{n}',{n:sk[n]},'go',call=('Skill',{'skill':n}))
            tr=next((x for m in ms2 if m['type']=='user' and isinstance(m['message']['content'],list) for x in m['message']['content'] if x.get('type')=='tool_result'),{})
            line+=f' Skill呼叫 error={bool(tr.get("is_error"))} {str(tr.get("content"))[:90]!r}'
        print(line,flush=True)
    w=[l[25:260] for l in dbg.splitlines() if re.search(r'frontmatter|boolean|invalid.*skill',l,re.I)]
    print('debug 警告:',w[:6])
print('### context: fork 背景行為（Skill 工具呼叫，-p）')
for label,fm in (('未宣告',''),('background: true','background: true'),('background: false','background: false'),('background: no','background: no'),('background: off','background: off'),('background: 0','background: 0'),('background: "false"','background: "false"'),('background: maybe','background: maybe')):
    tag='fk'+str(abs(hash(label))%100000)
    ms,reqs,r,dbg=go(tag,{'fk':('context: fork\n'+fm,'FORKBODY')},'go',call=('Skill',{'skill':'fk'}))
    tr=next((x for m in ms if m['type']=='user' and isinstance(m['message']['content'],list) for x in m['message']['content'] if x.get('type')=='tool_result'),{})
    print(f'{label!r} tool_result={str(tr.get("content"))[:260]!r}\n     system={[m.get("subtype") for m in ms if m["type"]=="system" and m.get("subtype")!="init"]} reqs={len(reqs)} results={sum(m["type"]=="result" for m in ms)}',flush=True)
    print('     warn=',[l[25:220] for l in dbg.splitlines() if re.search(r'background.*(invalid|boolean)|frontmatter',l,re.I)][:3])
os._exit(0)
