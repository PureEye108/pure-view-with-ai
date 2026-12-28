import json,re,os,time,ctranslate2,sentencepiece as sp,glob
ks=json.load(open('keys.json'))+["Translated by a computer, not checked by a person. English is shown where a text is missing.","Search a language","Bird names are in English and Latin in this language."]
H=open('hand.txt').read().strip().split('\n');hk=H[0].lstrip('=').split('|');hand={l.split('|')[0]:dict(zip(hk,l.split('|')[1:])) for l in H[1:]}
old={}
for l in open('/home/claude/app/assets/lang.txt'):
    if l.startswith('#'):continue
    p=[x.strip() for x in l.rstrip('\n').split('|')]
    if len(p)==5: old[p[0]]=dict(fr=p[2],es=p[3],de=p[4])
helps=[]
for b in open('/home/claude/app/assets/help.txt').read().split('\n\n'):
    l=b.strip().split('\n');helps+= [l[1].split('|')[0],l[2].split('|')[0]]
langs=[l.split('|')[0] for l in open('core.txt').read().strip().split('\n')[1:]]
tag={'zt':'zh_Hant','sr':'sr'}
fix={'Light (small)':'Light version','Look':'Appearance','Loose':'Not strict','To':'Destination','Middle':'Centre','Fill':'Fill the screen','Tiles':'Repeat as tiles','Margin':'Page margin','Frame':'Picture frame','Heal':'Remove spots','Clone':'Copy an area','Tint':'Colour tint','Hue':'Colour hue','Start':'Begin','Write':'Write it','Forget':'Forget it','Gap':'Space between','Page':'Page','Screen':'Computer screen','Reset':'Set back','last:':'latest:','First:':'Earliest:','Trip name':'Name of the journey','No label':'No colour label','Untag all':'Remove all marks','Tag or untag':'Mark or unmark the photo','A4 lying':'A4 landscape format','Draw':'Drawing','Line':'Straight line','Fade':'Fade over','Squares':'Small squares','Filled':'Filled with colour','Cut':'Trim','Relief':'Embossed effect','Subject':'Main subject','Shutter':'Shutter speed','Version':'Program version','Ready':'Ready','Trip':'Journey','Watermark':'Watermark','Curves':'Tone curves','Free':'Any shape','Shape':'Picture shape','Mirror':'Flip like a mirror','Another change each time':'A different transition each time','All parts':'All regions'}
def src(s):
    if s in fix:return fix[s]
    s=re.sub(r'\bpictures?\b',lambda m:m[0].replace('picture','photo'),s);s=re.sub(r'\bPictures?\b',lambda m:m[0].replace('Picture','Photo'),s)
    s=re.sub(r'(?<!these )(?<!many )\bstars\b','star ratings',s);s=re.sub(r'\bStars\b','Star ratings',s)
    s=re.sub(r'(?<!graphics )(?<!memory )(?<!bank )\bcard\b','memory card',s);s=s.replace('could not be saved','could not be stored in the file').replace('kinds of birds','bird species').replace('burst','series of shots').replace('tagged','marked').replace('the app','the program').replace('Tag ','Mark ')
    return s
M=ctranslate2.Translator('m',compute_type='int8',inter_threads=1,intra_threads=2);S=sp.SentencePieceProcessor();S.load(glob.glob('m/*.model')[0])
def tr(l,T):
    parts=[]; own=[]
    for i,t in enumerate(T):
        for p in re.split(r'(?<=[.!?:]) +(?=[A-Z“])',t): parts.append(p);own.append(i)
    r=M.translate_batch([S.encode(f'<2{tag.get(l,l)}> '+x,out_type=str) for x in parts],beam_size=1,max_batch_size=200,batch_type='tokens',max_decoding_length=110,no_repeat_ngram_size=6)
    out=['']*len(T);cjk=l in('zh','zt','ja','th')
    for p,i,x in zip(parts,own,r):
        o=S.decode(x.hypotheses[0]).strip().replace('|','/')
        # a sentence that was said twice
        q=re.split(r'(?<=[.!?。！？]) *',o);q=[a for a in q if a]
        if len(q)>1 and len(re.findall(r'[.!?](?:\s|$)',p))<=1: o=q[0]
        if not re.search(r'[.!?。！？:]$',p): o=re.sub(r'[.。!！]+$','',o)
        for k in re.findall(r'\((?:Ctrl|Esc|Windows|F\d|Backspace|PNG|CSV|P|D|I)[^)]*\)',p):
            if k not in o: o=re.sub(r'[（(][^()（）]*[)）]$','',o).strip()+' '+k
        if l not in('zh','zt','ja','ko','th') and o and p[0].isupper(): o=o[0].upper()+o[1:]
        if l not in('zh','zt','ja','ko','th','de') and o and p[0].islower() and not p.startswith('e-'): o=o[0].lower()+o[1:]
        if not o or len(o)>3.2*len(p)+12: o='\0'
        out[i]+=('' if cjk or not out[i] else ' ')+o
    return out
os.makedirs('out',exist_ok=True);cu=dict(ru='а-я',uk='а-я',bg='а-я',sr='а-я',el='α-ω',zh='一-龥',zt='一-龥',ja='ぁ-龥',ko='가-힣',th='ก-๙')
for l in langs:
    f=f'out/{l}.json'
    if os.path.exists(f):continue
    t=time.time();d={}
    for k in ks:
        if k in hand.get(l,{}):d[k]=hand[l][k]
        elif old.get(k,{}).get(l):d[k]=old[k][l]
    todo=[k for k in ks if k and k not in d and re.search('[a-z]',k)]+helps
    r=tr(l,[src(k) for k in todo]);bad=0
    for k,o in zip(todo,r):
        if '\0' in o or (l in cu and not re.search(f'[{cu[l]}]',o.lower())):bad+=1;continue
        d[k]=o
    json.dump(d,open(f,'w'),ensure_ascii=False,indent=0);print(l,len(d),'bad',bad,round(time.time()-t),flush=True)
