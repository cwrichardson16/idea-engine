"""Build the KayKit trial models (KAYKIT-PLAN.md; CC0, assets/kaykit/LICENSE.md)
as GLBs the Exact bake accepts. Pure Python, no dependencies; it only reads
the pack files, never runs anything from them.

  piece OUT.glb SRC.gltf[@x,y,z[,yaw[,scale]]] ...
      One building (or wall, tree, rock) made of Medieval Hexagon pieces:
      each source is placed at (x, y, z) in pack units, turned `yaw` degrees
      about +Y and scaled. Every piece samples the pack's one gradient atlas
      (hexagons_medieval.png), so the merged model points at
      art/textures/hexagons_medieval.png and shares one material.

  character OUT.glb CHAR.glb --texture art/textures/x.png
            --clip RIG.glb:Source=Name ... [--hold SLOT=ITEM.gltf ...]
      An Adventurers / Skeletons character (they ship without clips) with
      clips copied from the Character Animations rigs by bone name (the
      rigs and characters share Rig_Medium), renamed to the game's clip
      names, and held items (the pack's own sword, shield, staff...) put
      under a hand slot. The embedded texture moves to art/textures/.

Then run tools/add_outline.py on OUT.glb, as for every model.

usage: python3 -I tools/kaykit_compose.py piece|character OUT ...
"""
import json, math, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from import_kaykit import read_glb, read_gltf, write_glb, repack  # noqa: E402


def read_any(path):
    return read_glb(path) if path.endswith('.glb') else read_gltf(path)


def empty():
    return {'asset': {'version': '2.0', 'generator': 'stonehaven kaykit_compose'},
            'scene': 0, 'scenes': [{'nodes': []}], 'nodes': [], 'meshes': [], 'accessors': [],
            'bufferViews': [], 'buffers': [{'byteLength': 0}], 'materials': [], 'textures': [],
            'images': [], 'samplers': []}, bytearray()


def merge(doc, binary, add, add_bin):
    """Append everything in `add` to `doc` (offsets fixed). Returns the new
    indices of add's scene roots and add's node offset."""
    base = len(binary)
    while base % 4:
        binary.append(0)
        base += 1
    binary.extend(add_bin)
    off = {k: len(doc.setdefault(k, [])) for k in ('bufferViews', 'accessors', 'meshes', 'materials', 'textures', 'images', 'samplers', 'nodes')}
    for v in add.get('bufferViews', []):
        v = dict(v)
        v['buffer'] = 0
        v['byteOffset'] = v.get('byteOffset', 0) + base
        doc['bufferViews'].append(v)
    for a in add.get('accessors', []):
        a = dict(a)
        a['bufferView'] += off['bufferViews']
        doc['accessors'].append(a)
    for img in add.get('images', []):
        img = dict(img)
        if 'bufferView' in img:
            img['bufferView'] += off['bufferViews']
        if 'uri' in img:
            img['uri'] = 'textures/' + img['uri'].split('/')[-1]
        doc['images'].append(img)
    doc['samplers'].extend(add.get('samplers', []))
    for t in add.get('textures', []):
        t = dict(t)
        t['source'] += off['images']
        if 'sampler' in t:
            t['sampler'] += off['samplers']
        doc['textures'].append(t)
    for m in add.get('materials', []):
        m = json.loads(json.dumps(m))
        for slot in (m.get('pbrMetallicRoughness', {}), m):
            for key, val in slot.items():
                if key.endswith('Texture') and isinstance(val, dict):
                    val['index'] += off['textures']
        doc['materials'].append(m)
    for me in add.get('meshes', []):
        me = json.loads(json.dumps(me))
        for p in me['primitives']:
            p['attributes'] = {k: v + off['accessors'] for k, v in p['attributes'].items()}
            if 'indices' in p:
                p['indices'] += off['accessors']
            if 'material' in p:
                p['material'] += off['materials']
        doc['meshes'].append(me)
    for n in add.get('nodes', []):
        n = dict(n)
        if 'mesh' in n:
            n['mesh'] += off['meshes']
        if 'children' in n:
            n['children'] = [c + off['nodes'] for c in n['children']]
        if 'skin' in n:
            n['skin'] += len(doc.get('skins', []))
        doc['nodes'].append(n)
    for s in add.get('skins', []):
        s = dict(s)
        s['joints'] = [j + off['nodes'] for j in s['joints']]
        if 'skeleton' in s:
            s['skeleton'] += off['nodes']
        if 'inverseBindMatrices' in s:
            s['inverseBindMatrices'] += off['accessors']
        doc.setdefault('skins', []).append(s)
    roots = [r + off['nodes'] for r in add['scenes'][add.get('scene', 0)]['nodes']]
    return roots, off


def one_material(doc):
    """Point every primitive at the first material (the pieces all sample the
    same atlas the same way), so the model draws in one batch."""
    for me in doc['meshes']:
        for p in me['primitives']:
            if 'material' in p:
                p['material'] = 0


def piece(out, specs):
    doc, binary = empty()
    for spec in specs:
        src, _, at = spec.partition('@')
        vals = [float(v) for v in at.split(',')] if at else []
        vals += [0.0, 0.0, 0.0, 0.0, 1.0][len(vals):]
        x, y, z, yaw, k = vals[:5]
        add, add_bin = read_any(src)
        roots, _ = merge(doc, binary, add, add_bin)
        h = math.radians(yaw) / 2
        doc['nodes'].append({'name': os.path.basename(src).split('.')[0], 'children': roots,
                             'translation': [x, y, z], 'rotation': [0, math.sin(h), 0, math.cos(h)],
                             'scale': [k, k, k]})
        doc['scenes'][0]['nodes'].append(len(doc['nodes']) - 1)
    uris = {img.get('uri') for img in doc['images']}
    assert uris == {'textures/hexagons_medieval.png'}, uris
    one_material(doc)
    doc, binary = repack(doc, binary)
    write_glb(out, doc, binary)


def node_index(doc, name):
    for i, n in enumerate(doc['nodes']):
        if n.get('name') == name:
            return i
    raise SystemExit('no node named ' + name)


def character(out, src, texture, clips, holds):
    doc, binary = read_glb(src)
    binary = bytearray(binary)
    doc['animations'] = []
    char_mat = next(p['material'] for m in doc['meshes'] for p in m['primitives'] if 'material' in p)
    for spec in holds:
        slot, item = spec.split('=')
        add, add_bin = read_any(item)
        roots, off = merge(doc, binary, add, add_bin)
        # The item shares the character's atlas: draw it with its material.
        for me in doc['meshes'][off['meshes']:]:
            for p in me['primitives']:
                p['material'] = char_mat
        parent = doc['nodes'][node_index(doc, slot)]
        parent.setdefault('children', []).extend(roots)
        doc['scenes'][doc.get('scene', 0)]['nodes'] = [r for r in doc['scenes'][doc.get('scene', 0)]['nodes'] if r not in roots]
    rigs = {}
    for spec in clips:
        rig, _, names = spec.partition(':')
        source, _, name = names.partition('=')
        if rig not in rigs:
            rigs[rig] = read_glb(rig)
        rdoc, rbin = rigs[rig]
        anim = next((a for a in rdoc['animations'] if a['name'] == source), None)
        assert anim is not None, 'no clip %s in %s' % (source, rig)
        base = len(binary)
        while base % 4:
            binary.append(0)
            base += 1
        samplers, channels = [], []
        for c in anim['channels']:
            target = rdoc['nodes'][c['target']['node']].get('name')
            mine = next((i for i, n in enumerate(doc['nodes']) if n.get('name') == target), None)
            if mine is None:
                continue
            s = anim['samplers'][c['sampler']]
            ids = []
            for acc in (s['input'], s['output']):
                a = dict(rdoc['accessors'][acc])
                v = dict(rdoc['bufferViews'][a['bufferView']])
                start = v.get('byteOffset', 0)
                data = rbin[start:start + v['byteLength']]
                while len(binary) % 4:
                    binary.append(0)
                v['buffer'], v['byteOffset'] = 0, len(binary)
                v.pop('target', None)
                binary.extend(data)
                doc['bufferViews'].append(v)
                a['bufferView'] = len(doc['bufferViews']) - 1
                doc['accessors'].append(a)
                ids.append(len(doc['accessors']) - 1)
            samplers.append({'input': ids[0], 'output': ids[1], 'interpolation': s.get('interpolation', 'LINEAR')})
            channels.append({'sampler': len(samplers) - 1, 'target': {'node': mine, 'path': c['target']['path']}})
        doc['animations'].append({'name': name or source, 'samplers': samplers, 'channels': channels})
    doc, binary = repack(doc, binary)
    imgs = doc.get('images', [])
    assert len(imgs) == 1, 'one texture expected, found %d' % len(imgs)
    img = imgs[0]
    if 'bufferView' in img:
        v = doc['bufferViews'][img.pop('bufferView')]
        png = bytes(binary[v['byteOffset']:v['byteOffset'] + v['byteLength']])
        assert png[:8] == b'\x89PNG\r\n\x1a\n', 'PNG expected'
        open(texture, 'wb').write(png)
        img.pop('mimeType', None)
        img['uri'] = 'textures/' + os.path.basename(texture)
        doc, binary = repack(doc, binary)
    write_glb(out, doc, binary)


def opts(name):
    args, out = sys.argv, []
    for i, a in enumerate(args):
        if a == name:
            out.append(args[i + 1])
    return out


if __name__ == '__main__':
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    mode, out = sys.argv[1:3]
    if mode == 'piece':
        piece(out, sys.argv[3:])
    elif mode == 'character':
        character(out, sys.argv[3], opts('--texture')[0], opts('--clip'), opts('--hold'))
    else:
        sys.exit(__doc__)
    print(out, os.path.getsize(out), 'bytes')
