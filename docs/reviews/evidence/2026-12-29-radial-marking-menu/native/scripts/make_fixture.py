"""Deterministic synthetic fixture authoring, not an executed BDRPG check."""
from pathlib import Path
import copy, json, hashlib
ROOT=Path(__file__).resolve().parent
template=json.loads((ROOT/'fixture-template.json').read_text())
source=template['maps'][0]['records']
copy_cells={(1,1),(2,1),(3,1),(1,2)}
copy_rectangle={(x,z) for z in range(1,3) for x in range(1,4)}
main_cells={(x,z) for z in range(13) for x in range(18)
            if not (x>=12 and z>=8)
            and (x,z) not in (copy_rectangle-copy_cells)
            and (x,z) not in {(9,2),(9,3),(9,9),(9,10),(9,11)}}
anchor=(8,-3)
stack=(7,5)
main_cells.add(anchor)
def records(cells,start,stack=None,boundaries=()):
    floors=[]
    ids={}
    for n,(x,z) in enumerate(sorted(cells,key=lambda p:(p[1],p[0])),1):
        floors.append([n,dict(x=x,z=z,level_tenths=0)])
        ids[x,z]=n
    if stack:
        assert stack in ids
        n=len(floors)+1
        floors.append([n,dict(x=stack[0],z=stack[1],level_tenths=120)])
    walls=[]
    for no,(at,side,kind) in enumerate(boundaries,1):
        # Representative must be the least-ID supporting floor.
        dx,dz={'north':(0,-1),'south':(0,1),'east':(1,0),'west':(-1,0)}[side]
        peer=(at[0]+dx,at[1]+dz)
        assert peer not in ids or ids[at] < ids[peer],(at,side)
        walls.append(dict(floor=ids[at],side=side,boundary=dict(id=no,kind=kind)))
    r=copy.deepcopy(source)
    r['exterior_walls']=False
    r['allocations']=dict(nodes=len(floors),boundaries=len(walls) if walls else None,transitions=None)
    r['floors']=floors
    r['smooth_uphill']=[]
    r['boundaries']=walls
    r['transitions']=[]
    r['start']=dict(floor=ids[start],facing='north')
    r['layout']=dict(subdivisions=4,last_surface_id=0,last_anchor_id=0,surfaces=[],anchors=[])
    return r,ids

# Authored north walls trace the top edge; two interior dividers and a door.
# The copy contains an exposed east wall at (1,2), not shared with an outside tile.
walls=[((x,0),'north','wall') for x in (0,1,2,3,4,5,7,8,9,11,12,13,14,15,16,17)]
walls+=[((1,2),'east','wall'),((5,4),'east','wall'),((5,5),'east','door'),((5,6),'east','wall')]
main,ids=records(main_cells,(4,4),stack,walls)
other,otherids=records({(x,z) for x in range(6,10) for z in range(4,8)},(6,4))
# Source ProjectRecords serializes authored boundaries by canonical Edge ordering.
# Equality check uses a sort by stable ID for boundary list order only (record contents exact).
project=dict(format=template['format'],project_version=2,last_map_id=2,
             maps=[dict(id=1,name='Radial dense',records=main,metadata=None),
                   dict(id=2,name='Second room',records=other,metadata=None)],metadata=None)
raw=(json.dumps(project,ensure_ascii=False,indent=2)+'\n').encode()
(ROOT/'fixture/project.json').write_bytes(raw)
oracle=dict(
    base='52fd2dda5117b7be4bf296a6a7db146021a9797f',
    fixture_sha256=hashlib.sha256(raw).hexdigest(),
    shape='Dense cardinal 18 x 13 with open paste courtyard, deliberate holes, isolated zero anchor and one stacked column',
    camera=[8.5,5,11],
    main_floor_count=len(main['floors']), main_boundary_count=len(main['boundaries']),
    active_map=1, anchor=dict(cell=list(anchor),id=ids[anchor]),
    ordinary=dict(cell=[4,5],id=ids[4,5]),
    stacked=dict(cell=list(stack),active_id=ids[stack],upper_id=len(main['floors']),upper_ticks=120),
    empty=[15,9], sentinel=dict(cell=[17,12],id=len(main['floors'])+1,ticks=0),
    copy=dict(start=[1,1],end=[3,2],width=3,depth=2,
              cells=[list(c) for c in sorted(copy_cells)],ids=[ids[c] for c in sorted(copy_cells)],
              wall_id=17,wall_cell=[1,2],wall_side='east'),
    paste_target=[14,10],
    sector_order=['Floor','Erase','Wall','Fill','Select','Door','Clear'],
    prototype_outer=107,prototype_inner=25,prototype_pad=6,prototype_move_threshold=7,
    normal_hold_ms=250,paste_cancel_ms=1200)
(ROOT/'oracle.json').write_text(json.dumps(oracle,indent=2)+'\n')
print(json.dumps(oracle,indent=2))
