"""#382 matched actual ordinary numeric control behavior, not OS IME/coalesced timing."""
import copy,hashlib,io,json,os,re,subprocess,time
from PIL import Image,ImageOps

def sha(b):return hashlib.sha256(b).hexdigest()
def canon(d):return json.dumps(d,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def doc(raw):
    def unique(pairs):
        value={}
        for k,v in pairs:
            assert k not in value,f'duplicate json field {k}'
            value[k]=v
        return value
    return json.loads(raw,object_pairs_hook=unique)
def atomic(path,value):
    partial=path.with_suffix(path.suffix+'.partial');partial.write_text(json.dumps(value,indent=2)+'\n');partial.replace(path)

def ocr(im,box,mode=7,upscale=4,numeric=False,chars=None):
    crop=im.crop(box).convert('RGB')
    if numeric:
        # Blank the blue text caret and focus frame (digits are gray), then dark on light with a margin.
        crop.putdata([(10,10,10) if b-r>25 else (r,g,b) for r,g,b in crop.getdata()])
    crop=ImageOps.autocontrast(crop.convert('L'));crop=crop.resize((crop.width*upscale,crop.height*upscale),Image.Resampling.LANCZOS)
    if numeric or chars:crop=ImageOps.expand(ImageOps.invert(crop),30,fill=255)
    buf=io.BytesIO();crop.save(buf,format='PNG');cmd=['tesseract','stdin','stdout','--psm',str(mode),'-l','eng']
    if numeric:cmd+=['-c','tessedit_char_whitelist=0123456789.-']
    if chars:cmd+=['-c','tessedit_char_whitelist='+chars]
    return subprocess.run(cmd,input=buf.getvalue(),capture_output=True,timeout=10,check=True,env={**os.environ,'OMP_THREAD_LIMIT':'1'}).stdout.decode().strip()

def objective_status(im,scale,revision,saved):
    w,h=im.size;t=ocr(im,(0,h-round(21*scale),round(280*scale),h))
    t=re.sub(r'(Revision\s*)O\b',r'\g<1>0',t) # the font's 0 reads as the letter O
    assert re.match(rf'^Map\s+1:\s*Anchor\b.*\bRevision\s*{revision}\b',t,re.I),f'actual footer revision expected {revision}, OCR {t!r}'
    if saved:assert re.search(r'\bSaved\b',t,re.I) and 'unsaved' not in t.casefold(),f'expected Saved, OCR {t!r}'
    else:assert 'unsaved' in t.casefold(),f'expected Unsaved, OCR {t!r}'
    return t

def modal_draft(im,scale,meters,point=None):
    w,h=im.size;box=(round(w/2-260*scale),round(h/2-140*scale),round(w/2+260*scale),round(h/2+140*scale));t=ocr(im,box,mode=6)
    assert re.search(r'Wall\s+height',t,re.I),f'actual Wall height modal required, OCR {t!r}'
    if point is None:
        assert re.search(rf'(?<![\d.]){re.escape(meters)}\s*m\b',t,re.I),f'actual initial modal must show {meters} m, OCR {t!r}'
        return t
    # Focused modal: crop the actual meter line immediately below and to the left
    # of the observed numeric glyph center. Broad OCR preserved the surrounding
    # context but misread the real decimal in 3.750 on the retained R2 image.
    x,y=point;linebox=(x-round(155*scale),y+round(12*scale),x-round(34*scale),y+round(30*scale))
    assert 0<=linebox[0]<linebox[2]<=w and 0<=linebox[1]<linebox[3]<=h
    line=ocr(im,linebox,mode=7,chars='=.m0123456789 ') # without the set, this font's 7 reads as a slash
    # Do not infer or strip a decimal point: exact number, units, and whitespace only.
    assert re.fullmatch(rf'\s*=\s*{re.escape(meters)}\s*m\s*',line),f'actual modal meter line must show {meters} m, OCR {line!r}; broad {t!r}'
    return t+'\n[exact meter line] '+line

def painted_colour(im,point):
    """A read-only sample from the actual button's glyph-free solid interior.
    Per-arm references come from start (selected) and Outliner (unselected).
    No fixed screen coordinates, theme colour, or guessed mode."""
    x,y=point
    w,h=im.size
    assert 1<=x<w-1 and 1<=y<h-1
    colours=set(im.crop((x-1,y-1,x+2,y+2)).convert('RGB').getdata())
    assert len(colours)==1,'mode evidence needs a solid actual button interior'
    return next(iter(colours))

def floor_draft(im,scale,point,expected):
    # Actual clicked center of the numeric glyph area, not assumed coordinates.
    x,y=point;w,h=im.size;box=(x-round(20*scale),y-round(9*scale),x+round(20*scale),y+round(9*scale));assert 0<=box[0]<box[2]<=w and 0<=box[1]<box[3]<=h
    t=ocr(im,box,mode=7,upscale=6,numeric=True)
    assert t==expected,f'actual Elevation field expected {expected}, OCR={t!r}; no paint'
    return t

# Action, actual revision and dirty state AFTER action, literal for prior image.
# Undo/Redo return earlier revision numbers (Session::revision), not fresh revisions.
ROWS=[
 ('open-wall',0,True,'button: Change wall height'),
 ('focus-wall',0,True,'dialog: Wall height; field: Height'),
 ('type-wall',0,True,'focus: wall height'),
 ('enter-wall',0,True,'draft: 1.5; meters: 3.750'),
 ('apply-wall',1,False,'dialog: Wall height; Apply enabled; draft: 1.5'),
 ('save-wall',1,True,'Wall height: 1.5'),
 ('outliner',1,True,'tab: Outliner'),
 ('choose-floor',1,True,'Outliner selected; Pointer selected; actual Floor brush'),
 ('focus-find',1,True,'Pencil selected; Floor selected; Auto Wall off; Finish only off; Freehand; Draw Size 1; field: Find'),
 ('type-find',1,True,'focus: Find'),
 ('focus-floor-cancel',1,True,'Find: 1; field: Elevation'),
 ('type-floor-cancel',1,True,'focus: Elevation; Find: 1'),
 ('cancel-floor',1,True,'draft: 0.63; Find: 1'),
 ('focus-floor',1,True,'Elevation: 0.0; Find: 1'),
 ('type-floor',1,True,'focus: Elevation; Find: 1'),
 ('paint-floor',2,False,'draft: 0.63; Find: 1; Pencil selected; Floor selected; Auto Wall off; Finish only off; Freehand; Draw Size 1; target: empty cell 2,0'),
 ('save-floor',2,True,'new floor at 0.63; no text edit focused'),
 ('undo-floor',1,False,'no dialog; no text edit focused; paint saved'),
 ('save-undo',1,True,'first paint undone; no text edit focused'),
 ('redo-floor',2,False,'no dialog; no text edit focused; prior undo saved'),
 ('save-redo',2,True,'first paint restored; no text edit focused'),
 ('finish',2,True,'no dialog'),
]
CLICKS={'open-wall','focus-wall','apply-wall','outliner','choose-floor','focus-find','focus-floor-cancel','focus-floor','paint-floor'}
KEYS={'type-wall':['Ctrl+A','1','.','5'],'enter-wall':['Enter'],'save-wall':['Ctrl+S'],'type-find':['Ctrl+A','1'],'type-floor-cancel':['Ctrl+A','0','.','6','3'],'cancel-floor':['Escape'],'type-floor':['Ctrl+A','0','.','6','3'],'save-floor':['Ctrl+S'],'undo-floor':['Ctrl+Z'],'save-undo':['Ctrl+S'],'redo-floor':['Ctrl+Y'],'save-redo':['Ctrl+S']}
SAVES={'save-wall','save-floor','save-undo','save-redo'}

def expected_at(initial,action):
    assert action in SAVES
    q=copy.deepcopy(initial);r=q['maps'][0]['records'];r['dimensions']['wall_height_mm']=3750
    if action in ('save-floor','save-undo','save-redo'):r['allocations']['nodes']=2
    if action in ('save-floor','save-redo'):r['floors'].append([2,{'x':2,'z':0,'level_tenths':63}])
    return q

def run(c):
    m=re.fullmatch(r'numeric-(before|after)-(1280x720|1366x768)-(1|1\.5)',c.out.name);assert m
    role,size,scale=m.groups();scale=float(scale);assert c.options.size==size and c.options.scale==scale
    original=c.options.project/'project.json';target=c.project/'project.json';raw=original.read_bytes();initial=doc(raw);fixture_sha=sha(raw);assert target.read_bytes()==raw
    r=initial['maps'][0]['records'];assert initial['project_version']==3 and initial['last_map_id']==1 and [q['id'] for q in initial['maps']]==[1] and r['dimensions']['wall_height_mm']==3000 and r['allocations']['nodes']==1 and r['floors']==[[1,{'x':0,'z':0,'level_tenths':0}]] and r['exterior_walls'] is False and not r['boundaries'] and not r['smooth_uphill']
    requests=c.out/'requests';requests.mkdir();obs=c.out/'operator-observations.jsonl';evidence=c.out/'numeric-evidence.jsonl'
    latest='0-start';revision=0;saved=True;seq=0;last_bytes=raw;persisted=initial;floorpoint=None;wallpoint=None;mode_probes=None
    def objective(action,capture):
        nonlocal persisted,last_bytes
        img=c.out/(capture+'.png');im=Image.open(img);status=objective_status(im,scale,revision,saved)
        modal=None;number=None;mode_colours=None
        if mode_probes is not None:
            mode_colours={}
            for label,(xy,selected,unselected) in mode_probes.items():
                # The physical pointer remains over the Floor button immediately
                # after choose-floor: its hovered fill is not selected proof.
                # Pencil is never under that pointer. After focus-find both
                # controls must match their actual non-hovered selected start.
                if action=='choose-floor' and label=='Floor':
                    continue
                observed=painted_colour(im,xy)
                assert observed==selected, f'{action}: {label} not the actual selected colour; no next input'
                mode_colours[label]={'point':xy,'observed':observed,'selected_reference':selected,'unselected_reference':unselected}
        if action=='open-wall':modal=modal_draft(im,scale,'3.000')
        elif action=='focus-wall':assert wallpoint is not None;modal=modal_draft(im,scale,'3.000',wallpoint)
        elif action in ('type-wall','enter-wall'):assert wallpoint is not None;modal=modal_draft(im,scale,'3.750',wallpoint)
        if action in ('type-floor-cancel','type-floor'):assert floorpoint is not None;number=floor_draft(im,scale,floorpoint,'0.63')
        elif action=='cancel-floor':assert floorpoint is not None;number=floor_draft(im,scale,floorpoint,'0.0')
        assert original.read_bytes()==raw
        data=target.read_bytes()
        if action in SAVES:persisted=expected_at(initial,action)
        else:assert data==last_bytes,f'{action}: unexpected project file write'
        assert canon(doc(data))==canon(persisted),f'{action}: exact canonical model mismatch'
        if action in SAVES:
            with (c.out/f'{action}.json').open('xb') as f:f.write(data)
        row={'action':action,'capture':capture,'sha256':sha(img.read_bytes()),'status':status,'revision':revision,'saved':saved,'modal_ocr':modal,'numeric_ocr':number,'mode_colours':mode_colours,'model_sha256':sha(data),'canonical_sha256':sha(canon(persisted)),'fixture_sha256':fixture_sha}
        with evidence.open('a') as f:f.write(json.dumps(row,sort_keys=True)+'\n')
        c.record('numeric-image-model-asserted',**row);last_bytes=data
    def packet(a,required):
        nonlocal seq,mode_probes
        seq+=1;state={'sequence':seq,'expected':a,'latest':latest,'latest_sha256':sha((c.out/(latest+'.png')).read_bytes()),'role':role,'size':size,'scale':scale,'expected_observation':{'active':1,'revision':revision,'saved':saved},'required_seen_literal':required}
        # Publish the actual expected packet shape, including the two read-only
        # sample points on choose-floor, so the operator cannot miss new fields.
        required_keys={'sequence','source','source_sha256','action','seen','observed'}|({'point'} if a in CLICKS else set())|({'pencil_sample','floor_sample'} if a=='choose-floor' else set())
        state['required_packet_keys']=sorted(required_keys)
        atomic(c.out/'stage.json',state);p=requests/f'{seq:03}.json';c.step('await '+a);c.until(p.is_file,180,f'operator command {seq}')
        rawpkt=p.read_bytes();v=doc(rawpkt)
        assert v.keys()==required_keys
        assert v['sequence']==seq and v['action']==a and v['source']==latest and v['source_sha256']==state['latest_sha256'] and v['observed']==state['expected_observation']
        assert type(v['observed']['active']) is int and type(v['observed']['revision']) is int and type(v['observed']['saved']) is bool
        seen=v['seen'];assert isinstance(seen,str) and 1<=len(seen)<=400 and required.casefold() in seen.casefold()
        if a in CLICKS:
            xy=v['point'];assert isinstance(xy,list) and len(xy)==2 and all(type(t) is int for t in xy) and 0<=xy[0]<c.size[0] and 0<=xy[1]<c.size[1]
        if a=='choose-floor':
            # Only these two read-only observation points are additional to the
            # actual Floor click. No mouse events are sent at the sample points.
            # Independently inspect both inside the same actual visible Pencil
            # and Floor button background in the two referenced screenshots.
            positive=Image.open(c.out/'0-start.png')
            negative=Image.open(c.out/(latest+'.png'))
            assert positive.size==negative.size==tuple(c.size)
            mode_probes={}
            for label,key in [('Pencil','pencil_sample'),('Floor','floor_sample')]:
                xy=v[key]
                assert isinstance(xy,list) and len(xy)==2 and all(type(t) is int for t in xy)
                p=painted_colour(positive,xy);n=painted_colour(negative,xy)
                assert p!=n, f'{label}: selected start and unselected Outliner evidence must differ'
                mode_probes[label]=(xy,p,n)
            assert v['pencil_sample']!=v['floor_sample'] and v['floor_sample']!=v['point']
        with obs.open('a') as f:f.write(json.dumps({**v,'packet_sha256':sha(rawpkt)},sort_keys=True)+'\n')
        c.record('operator-packet',sequence=seq,action=a,source=latest,seen=seen,observed=v['observed'],packet_sha256=sha(rawpkt));return v.get('point')
    objective('start',latest)
    for a,nextrev,nextsaved,literal in ROWS:
        point=packet(a,literal);c.step(a)
        if a=='finish':
            objective(a,latest);atomic(requests/f'{seq:03}.ack',{'sequence':seq,'action':a,'capture':latest,'latest_sha256':sha((c.out/(latest+'.png')).read_bytes()),'terminal':True});return
        if a in CLICKS:
            if a in ('focus-floor-cancel','focus-floor'):floorpoint=point
            elif a=='focus-wall':wallpoint=point
            c.click(*point)
        else:
            for key in KEYS[a]:c.key(key)
            # The pointer and the text caret cover the digits: move both away before reading them.
            if a in ('type-floor-cancel','type-floor'):c.key('Home')
            if a in ('type-floor-cancel','cancel-floor','type-floor'):c.move(c.size[0]//2,c.size[1]-3)
        revision,saved=nextrev,nextsaved;time.sleep(.55);c.settle();assert c.drawn(),'blank settled image';latest=f'{seq:03}-{a}';c.capture(latest)
        objective(a,latest) # after actual input and before ACK / further input
        atomic(requests/f'{seq:03}.ack',{'sequence':seq,'action':a,'capture':latest,'latest_sha256':sha((c.out/(latest+'.png')).read_bytes()),'terminal':False})
