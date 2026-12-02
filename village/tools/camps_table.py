"""Writes logic/src/camps.rs: each campaign camp's buildings, walls and
traps with their levels, from village/campaign-npc-data.md (research notes
kept out of the repo; Supercell's NPC level files as bundled by
Supercell.Magic). The wiki wins for maps 1-14 and 35; substitutions and
leave-outs are written to camps.rs `CHANGES`.

    python3 tools/camps_table.py path/to/campaign-npc-data.md
"""
import re,json,sys,collections,os
HERE=os.path.dirname(os.path.abspath(__file__))
F=sys.argv[1]
OUT=os.path.join(HERE,'..','logic','src','camps.rs')
maps={}
cur=None
for line in open(F):
    m=re.match(r'### Map (\d+): (.*?)\s+\(',line)
    if m: cur=int(m.group(1)); maps[cur]=[]; continue
    m=re.match(r'\| (.+?) \| (building|wall|trap) \| (\d+) \| (\d+) \|',line)
    if m and cur: maps[cur].append((m.group(1),int(m.group(3)),int(m.group(4))))

KIND={'Cannon':'Cannon','Archer Tower':'ArcherTower','Mortar':'Mortar','Air Defense':'AirDefense','Wizard Tower':'MageTower',
      'Gold Storage':'GoldStorage','Elixir Storage':'ElixirStorage','Goblin Hut':'BuilderHut',"Builder's Hut":'BuilderHut',
      'Gold Mine':'GoldMine','Elixir Collector':'ElixirCollector','Wall':'Wall','Bomb':'Bomb','Spring Trap':'SpringTrap',
      'Goblin Hall (Town Hall data)':'TownHall'}
# substitutions (ours for theirs, same level) and leave-outs
SUB={'Tesla Tower':'Cannon','Pumpkin Bomb':'Bomb','Eagle Artillery':'Cannon'}
OMIT={'Skeleton Trap','Santa Strike'}
notes=[]
def wiki_fix(n,rows):
    """Wiki (current) beats the old files for maps 1-14 and 35 (CLASH-CAMPAIGN.md section a)."""
    d=[list(r) for r in rows]
    def setdef(t,want):  # replace every row of type t by `want` [(level,count)]
        nonlocal d
        old=[(r[1],r[2]) for r in d if r[0]==t]
        if sorted(old)!=sorted(want):
            notes.append(f'map {n}: {t} {old} -> wiki {want}')
        d=[r for r in d if r[0]!=t]+[[t,l,c] for l,c in want]
    def wallmax(m):
        old=[(r[1],r[2]) for r in d if r[0]=='Wall']
        if any(l>m for l,_ in old):
            tot=collections.Counter()
            for l,c in old: tot[min(l,m)]+=c
            notes.append(f'map {n}: walls {old} -> wiki says up to L{m}: {sorted(tot.items())}')
            setwalls(sorted(tot.items()))
    def setwalls(want):
        nonlocal d
        d=[r for r in d if r[0]!='Wall']+[['Wall',l,c] for l,c in want]
    if n==1:
        notes.append('map 1: Eagle Artillery L2 -> Cannon L1 (wiki: one odd Cannon; the older file has Cannon L1)')
        d=[r for r in d if r[0]!='Eagle Artillery']+[['Cannon',1,1]]
    if n==3: wallmax(1)
    if n==4: setdef('Cannon',[(1,2),(2,1)]); wallmax(2)
    if n==5: setdef('Cannon',[(1,2)]); wallmax(1)
    if n==6: setdef('Cannon',[(1,3)]); wallmax(1)
    if n==7: setdef('Cannon',[(1,1),(4,1)]); wallmax(1)
    if n==8: setdef('Cannon',[(2,4)]); wallmax(2)
    if n==9: setdef('Cannon',[(2,2)]); setdef('Mortar',[(1,1)]); wallmax(1)
    if n==10: setdef('Cannon',[(2,3)]); wallmax(1)
    if n==11: setdef('Cannon',[(4,3)]); wallmax(3)
    if n==12: setdef('Cannon',[(4,6)]); wallmax(2)
    if n==13: setdef('Cannon',[(4,4)]); setdef('Mortar',[(1,2)]); wallmax(2)
    if n==14: setdef('Cannon',[(5,2),(8,1)]); setdef('Air Defense',[(1,1)]); wallmax(2)
    if n==35:
        setdef('Cannon',[(8,3)]); setdef('Archer Tower',[(6,2)]); setdef('Mortar',[(5,1)]); setdef('Air Defense',[(3,1)]); setdef('Wizard Tower',[(2,3)])
    return d

camps=[]
for n in range(1,43):
    rows=wiki_fix(n,maps[n])
    got=collections.Counter()
    hall=None
    for t,l,c in rows:
        if t in OMIT:
            notes.append(f'map {n}: {t} L{l} x{c} left out, no equivalent yet (TODO Keep 6-8 pack)'); continue
        if t=='Tesla Tower':
            notes.append(f'map {n}: Hidden Tesla L{l} x{c} -> our Hidden Tesla: Ballista L{l} with a Great Keg L1 beside it (TODO Keep 6-8 pack: a real Tesla)')
            got[('GiantBomb',1)]+=c
            t='Cannon'
        elif t in SUB and not (n==1 and t=='Eagle Artillery'):
            notes.append(f'map {n}: {t} L{l} x{c} -> {SUB[t]} L{l}')
            t=SUB[t]
        k=KIND[t]
        if k=='Wall' and l>8:
            notes.append(f'map {n}: Wall L{l} x{c} -> Wall L8, our walls stop at 8 (TODO Keep 6-8 pack: wall levels 9-10)'); l=8
        if k=='TownHall': hall=l; continue
        got[(k,l)]+=c
    camps.append((n,hall,sorted(got.items(),key=lambda x:(ORDER.index(x[0][0]) if False else 0, x[0][0], x[0][1]))))

order=['GoldStorage','ElixirStorage','Cannon','ArcherTower','Mortar','AirDefense','MageTower','GoldMine','ElixirCollector','BuilderHut','Wall','Bomb','SpringTrap','GiantBomb']
lines=[]
lines.append('''//! What each of the 42 single-player camps holds: every building, wall
//! piece and trap with its level, copied from Clash's goblin maps 1 to 42
//! (owner 2026-12-02: "copy its building types, counts and levels
//! exactly"; the layouts are ours, `battle::campaign_plan`).
//!
//! Source: village/campaign-npc-data.md (Supercell's NPC level files
//! tutorial_npc*.json / npc1-40.json as bundled by Supercell.Magic, about
//! 2019), with the wiki's current numbers winning for maps 1-14 and 35
//! (Single_Player_Campaign rev 625835, CLASH-CAMPAIGN.md section a).
//! Our pieces stand in for theirs at the same level: a Hidden Tesla is
//! our Hidden Tesla (a Ballista with a Great Keg L1 beside it), map 1's
//! Eagle Artillery the wiki's Cannon L1, Pumpkin Bomb -> Powder Keg
//! (Bomb), Goblin Hut and Builder's Hut -> hut; Skeleton Traps and the
//! Santa Strike are left out; Wall L10 -> L8 (our top). Every change from
//! the source file is listed in `CHANGES` ("TODO Keep 6-8 pack" where the
//! real piece is still to come). Generated; the test
//! `every_camp_holds_its_table` checks each layout against it.

use crate::economy::Kind;
use Kind::*;

/// One camp: its Keep (Clash's Goblin Hall) level and (kind, level, count).
pub struct Camp {
    pub hall: u8,
    pub has: &'static [(Kind, u8, u16)],
}

pub const CAMPS: [Camp; 42] = [''')
for n,hall,items in camps:
    items=sorted(items,key=lambda x:(order.index(x[0][0]),x[0][1]))
    body=', '.join(f'({k}, {l}, {c})' for (k,l),c in items)
    lines.append(f'    // {n}\n    Camp {{ hall: {hall}, has: &[{body}] }},')
lines.append('];\n')
lines.append('/// Where these numbers differ from the source file, and why.')
lines.append('pub const CHANGES: &[&str] = &[')
for x in notes: lines.append(f'    {json.dumps(x)},')
lines.append('];\n')
open(OUT,'w').write('\n'.join(lines))
print('\n'.join(notes))
