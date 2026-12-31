import json,glob,os,re,time,collections
c=collections.Counter(); ex=collections.defaultdict(list); tot=0; keys=collections.Counter()
cut=time.time()-7*86400
for f in glob.glob(os.path.expanduser('~/.moda/sessions/*.messages.jsonl')):
    if os.path.getmtime(f)<cut: continue
    calls={}
    for l in open(f,errors='replace'):
        if '"tool' not in l: continue
        try:d=json.loads(l)
        except: continue
        for t in d.get('tool_calls') or []:
            n=t.get('name') or (t.get('function') or {}).get('name')
            if n in('edit','Edit'):
                a=t.get('arguments') or {}
                if isinstance(a,str):
                    try:a=json.loads(a)
                    except:a={}
                calls[t.get('id')]=a; keys.update(k for k in a if k not in('path','old_string','new_string'))
        if d.get('type')=='tool_result' and d.get('tool_call_id') in calls:
            tot+=1; a=calls[d['tool_call_id']]; s=d.get('content') or ''; s=s if isinstance(s,str) else json.dumps(s)
            if '"success":true' in s[:200]: c['ok']+=1; continue
            o=str(a.get('old_string') or '')
            if 'not unique' in s:
                k='not_unique'; m=re.search(r'occurs (\d+) times',s); c['nu_count_%s'%('2' if m and m[1]=='2' else '3+')]+=1
                c['nu_oneline' if '\n' not in o.strip('\n') else 'nu_multiline']+=1
            elif 'String not found' in s:
                k='not_found'
                if re.search(r'(?m)^\s*\d+\t',o): c['nf_line_prefix']+=1
                elif '\\n' in o and '\n' not in o: c['nf_literal_backslash_n']+=1
                else:
                    p=a.get('path') or ''; 
                    try:
                        body=open(p,errors='replace').read()
                        ws=lambda x:re.sub(r'\s+','',x)
                        if o in body: c['nf_now_present']+=1
                        elif ws(o) and ws(o) in ws(body): c['nf_whitespace_only']+=1
                        else:
                            L=[x.strip() for x in o.split('\n') if x.strip()]; B={x.strip() for x in body.split('\n')}
                            r=sum(x in B for x in L)/max(1,len(L)); c['nf_lines_match_%s'%('>=50%' if r>=.5 else '<50%')]+=1
                    except OSError: c['nf_file_gone']+=1
            else: k='other'; ex[re.sub(r'[\d/].*','',s)[:70]].append(1)
            c[k]+=1
print(tot,c); print(keys.most_common(8)); print(sorted(((len(v),k) for k,v in ex.items()),reverse=True)[:12])
