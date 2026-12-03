"""Import a KayKit model (CC0, art/LICENSE-kaykit-*.txt) into art/ as a GLB the
Exact bake accepts, keeping only what the game draws.

  building  SRC.gltf OUT.glb
      A Medieval Hexagon building (.gltf + .bin beside it). The atlas
      (hexagons_medieval.png) is shared: the image uri points at
      art/textures/, so every building downloads it once.

  character SRC.glb OUT.glb --clips A,B,.. --meshes N1,N2,.. --texture art/textures/x.png
      An Adventurers character. Keeps only the named clips and mesh nodes
      (every other held item is dropped), moves the embedded texture to
      art/textures/, and repacks the buffer so dropped data is gone.
      --props SLOT:KIND,.. adds a simple held item the pack lacks to a hand
      slot node (KIND bow, lance, sack, knife, keg, staff or hat, made of boxes
      textured from the character's own atlas), e.g. --props handslot.l:bow.
      A source already imported (its texture in art/textures/) is fine too:
      art/wizard.glb is art/knight.glb with --props handslot.r:staff,head:hat.

Then run tools/add_outline.py on OUT.glb. Pure Python, no dependencies; it
only reads the source files, never runs anything from them.

usage: python3 -I tools/import_kaykit.py building|character SRC OUT [options]
"""
import json, math, os, struct, sys


def read_glb(path):
    b = open(path, 'rb').read()
    magic, version, _ = struct.unpack('<4sII', b[:12])
    assert magic == b'glTF' and version == 2, path
    n, kind = struct.unpack('<I4s', b[12:20])
    assert kind == b'JSON', path
    doc = json.loads(b[20:20 + n])
    m, kind2 = struct.unpack('<I4s', b[20 + n:28 + n])
    assert kind2 == b'BIN\0' and len(doc['buffers']) == 1, path
    return doc, b[28 + n:28 + n + m]


def read_gltf(path):
    doc = json.load(open(path))
    assert len(doc['buffers']) == 1, path
    uri = doc['buffers'][0]['uri']
    assert '/' not in uri and '..' not in uri and not uri.startswith('data:'), uri
    return doc, open(os.path.join(os.path.dirname(path), uri), 'rb').read()


def write_glb(path, doc, binary):
    binary = bytes(binary) + b'\0' * ((4 - len(binary) % 4) % 4)
    doc['buffers'] = [{'byteLength': len(binary)}]
    j = json.dumps(doc, separators=(',', ':')).encode()
    j += b' ' * ((4 - len(j) % 4) % 4)
    out = struct.pack('<I4s', len(j), b'JSON') + j + struct.pack('<I4s', len(binary), b'BIN\0') + binary
    open(path, 'wb').write(struct.pack('<4sII', b'glTF', 2, 12 + len(out)) + out)


def repack(doc, binary):
    """Drop meshes no node uses, then every accessor, view, image, texture and
    material nothing kept reaches, and rebuild one tight buffer."""
    used_meshes = sorted({n['mesh'] for n in doc['nodes'] if 'mesh' in n})
    mesh_map = {old: new for new, old in enumerate(used_meshes)}
    doc['meshes'] = [doc['meshes'][i] for i in used_meshes]
    for n in doc['nodes']:
        if 'mesh' in n:
            n['mesh'] = mesh_map[n['mesh']]
    acc = set()
    mats = set()
    for m in doc['meshes']:
        for p in m['primitives']:
            assert 'targets' not in p, 'morph targets are refused by the bake'
            acc.update(p['attributes'].values())
            if 'indices' in p:
                acc.add(p['indices'])
            if 'material' in p:
                mats.add(p['material'])
    for s in doc.get('skins', []):
        if 'inverseBindMatrices' in s:
            acc.add(s['inverseBindMatrices'])
    for a in doc.get('animations', []):
        for s in a['samplers']:
            acc.update((s['input'], s['output']))
    acc = sorted(acc)
    acc_map = {old: new for new, old in enumerate(acc)}
    # Materials -> textures -> images.
    mats = sorted(mats)
    mat_map = {old: new for new, old in enumerate(mats)}
    doc['materials'] = [doc['materials'][i] for i in mats]
    tex = set()
    for m in doc['materials']:
        for slot in (m.get('pbrMetallicRoughness', {}), m):
            for key, val in slot.items():
                if key.endswith('Texture') and isinstance(val, dict):
                    tex.add(val['index'])
    tex = sorted(tex)
    tex_map = {old: new for new, old in enumerate(tex)}
    doc['textures'] = [doc['textures'][i] for i in tex] if tex else []
    for m in doc['materials']:
        for slot in (m.get('pbrMetallicRoughness', {}), m):
            for key, val in slot.items():
                if key.endswith('Texture') and isinstance(val, dict):
                    val['index'] = tex_map[val['index']]
    imgs = sorted({t['source'] for t in doc['textures']})
    img_map = {old: new for new, old in enumerate(imgs)}
    doc['images'] = [doc['images'][i] for i in imgs]
    for t in doc['textures']:
        t['source'] = img_map[t['source']]
    for m in doc['meshes']:
        for p in m['primitives']:
            p['attributes'] = {k: acc_map[v] for k, v in p['attributes'].items()}
            if 'indices' in p:
                p['indices'] = acc_map[p['indices']]
            if 'material' in p:
                p['material'] = mat_map[p['material']]
    for s in doc.get('skins', []):
        if 'inverseBindMatrices' in s:
            s['inverseBindMatrices'] = acc_map[s['inverseBindMatrices']]
    for a in doc.get('animations', []):
        for s in a['samplers']:
            s['input'], s['output'] = acc_map[s['input']], acc_map[s['output']]
    # Views: one per surviving use, copied in order into a fresh buffer.
    old_views = doc['bufferViews']
    views, view_map, out = [], {}, bytearray()

    def keep_view(i):
        if i not in view_map:
            v = dict(old_views[i])
            start = v.get('byteOffset', 0)
            data = binary[start:start + v['byteLength']]
            while len(out) % 4:
                out.append(0)
            v['buffer'], v['byteOffset'] = 0, len(out)
            out.extend(data)
            view_map[i] = len(views)
            views.append(v)
        return view_map[i]

    accessors = []
    for i in acc:
        a = dict(doc['accessors'][i])
        assert 'sparse' not in a, 'sparse accessors are refused by the bake'
        a['bufferView'] = keep_view(a['bufferView'])
        accessors.append(a)
    for img in doc['images']:
        if 'bufferView' in img:
            img['bufferView'] = keep_view(img['bufferView'])
    doc['accessors'], doc['bufferViews'] = accessors, views
    for key in ('textures', 'images', 'samplers'):
        if key in doc and not doc[key]:
            del doc[key]
    return doc, out


def building(src, dst):
    doc, binary = read_gltf(src)
    for img in doc.get('images', []):
        img['uri'] = 'textures/' + img['uri'].split('/')[-1]
    doc, binary = repack(doc, binary)
    write_glb(dst, doc, binary)


# Atlas spots (u, v) on the Adventurers texture: a warm wood brown, a pale
# cord and a dark steel grey.
WOOD, CORD, STEEL = (0.81, 0.12), (0.19, 0.30), (0.56, 0.12)
# A near-black slate (the Wizard's hat) and a gold (its staff's orb).
SLATE, GOLD = (0.31, 0.06), (0.53, 0.35)


def _sub(a, b):
    return [a[i] - b[i] for i in range(3)]


def _cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def _unit(a):
    n = math.sqrt(sum(x * x for x in a)) or 1.0
    return [x / n for x in a]


def _beam(p0, p1, w, d, uv, tip=False):
    """A box from p0 to p1 (w wide on X, d deep), or a four-sided point
    when tip: (positions, normals, uvs, indices) with flat faces."""
    axis = _unit(_sub(p1, p0))
    side = _unit(_cross(axis, [0, 0, 1])) if abs(axis[2]) < 0.9 else _unit(_cross(axis, [1, 0, 0]))
    up = _unit(_cross(side, axis))

    def ring(p, s):
        return [[p[i] + s * (sx * w / 2 * side[i] + sz * d / 2 * up[i]) for i in range(3)]
                for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    a, b = ring(p0, 1.0), ring(p1, 0.0 if tip else 1.0)
    faces = [[a[k], a[(k + 1) % 4], b[(k + 1) % 4], b[k]] for k in range(4)]
    faces.append([a[3], a[2], a[1], a[0]])
    if not tip:
        faces.append([b[0], b[1], b[2], b[3]])
    pos, nor, idx = [], [], []
    for f in faces:
        n = _unit(_cross(_sub(f[1], f[0]), _sub(f[3], f[0])))
        if sum(n) == 0:
            n = _unit(_cross(_sub(f[2], f[1]), _sub(f[0], f[1])))
        base = len(pos)
        pos += f
        nor += [n] * 4
        idx += [base, base + 1, base + 2, base, base + 2, base + 3]
    return pos, nor, [list(uv)] * len(pos), idx


def _prop(kind):
    """Parts in the hand slot's frame (+Y runs along the held item, as the
    pack's swords do), and the node's rotation in that slot."""
    parts = []
    if kind == 'bow':
        # A recurved stave bulging to +Z, the grip in the hand, and its string.
        pts = []
        for k in range(9):
            t = k / 8 * 2 - 1
            pts.append([0.0, 0.62 * t, 0.24 * (1 - t * t) - 0.07 * t ** 4])
        for k in range(8):
            parts.append(_beam(pts[k], pts[k + 1], 0.075, 0.06, WOOD))
        parts.append(_beam([0, -0.09, 0.24], [0, 0.09, 0.24], 0.1, 0.09, WOOD))
        parts.append(_beam(pts[0], pts[-1], 0.02, 0.02, CORD))
    elif kind == 'lance':
        parts.append(_beam([0, -0.45, 0], [0, 1.35, 0], 0.06, 0.06, WOOD))
        parts.append(_beam([0, 0.05, 0], [0, 0.22, 0], 0.16, 0.16, STEEL))
        parts.append(_beam([0, 1.35, 0], [0, 1.7, 0], 0.11, 0.11, STEEL, tip=True))
    elif kind == 'sack':
        # A loot sack held by its tied neck: a cord twist, then a lumpy
        # body of three stacked boxes, widest in the middle.
        parts.append(_beam([0, -0.04, 0], [0, 0.1, 0], 0.07, 0.07, CORD))
        parts.append(_beam([0, 0.1, 0], [0, 0.2, 0], 0.22, 0.2, CORD))
        parts.append(_beam([0, 0.2, 0], [0, 0.42, 0], 0.36, 0.32, CORD))
        parts.append(_beam([0, 0.42, 0], [0, 0.52, 0], 0.26, 0.24, CORD))
    elif kind == 'knife':
        parts.append(_beam([0, -0.08, 0], [0, 0.06, 0], 0.06, 0.06, WOOD))
        parts.append(_beam([0, 0.06, 0], [0, 0.09, 0], 0.13, 0.05, STEEL))
        parts.append(_beam([0, 0.09, 0], [0, 0.32, 0], 0.07, 0.02, STEEL, tip=True))
    elif kind == 'keg':
        # A powder keg held up by its base: wooden staves bulging in the
        # middle, two iron hoops, and a short fuse out of the lid.
        parts.append(_beam([0, 0.0, 0], [0, 0.12, 0], 0.36, 0.36, WOOD))
        parts.append(_beam([0, 0.12, 0], [0, 0.38, 0], 0.44, 0.44, WOOD))
        parts.append(_beam([0, 0.38, 0], [0, 0.5, 0], 0.36, 0.36, WOOD))
        parts.append(_beam([0, 0.1, 0], [0, 0.15, 0], 0.46, 0.46, STEEL))
        parts.append(_beam([0, 0.35, 0], [0, 0.4, 0], 0.46, 0.46, STEEL))
        parts.append(_beam([0.06, 0.5, 0], [0.1, 0.66, 0], 0.035, 0.035, CORD, tip=True))
    elif kind == 'staff':
        # A tall staff held near its middle, a gold knob at the top.
        parts.append(_beam([0, -0.55, 0], [0, 0.85, 0], 0.07, 0.07, WOOD))
        parts.append(_beam([0, 0.82, 0], [0, 0.88, 0], 0.13, 0.13, STEEL))
        parts.append(_beam([0, 0.88, 0], [0, 1.08, 0], 0.2, 0.2, GOLD))
        parts.append(_beam([0, 1.08, 0], [0, 1.18, 0], 0.12, 0.12, GOLD, tip=True))
    elif kind == 'hat':
        # A wizard's hat on the head node: a wide brim and a tall point.
        parts.append(_beam([0, 0.92, 0], [0, 0.98, 0], 1.25, 1.25, SLATE))
        parts.append(_beam([0, 0.98, 0], [0, 1.3, 0], 0.78, 0.78, SLATE))
        parts.append(_beam([0, 1.3, 0], [0.12, 1.95, -0.06], 0.78, 0.78, SLATE, tip=True))
        parts.append(_beam([0, 0.98, 0], [0, 1.06, 0], 0.82, 0.82, GOLD))
    else:
        raise SystemExit('unknown prop ' + kind)
    # The bow stands upright in the left hand of the ranged poses, bulging
    # toward the target: a quarter turn about the slot's X.
    turn = [math.sqrt(0.5), 0, 0, math.sqrt(0.5)] if kind == 'bow' else [0, 0, 0, 1]
    pos, nor, uv, idx = [], [], [], []
    for p, n, u, i in parts:
        base = len(pos)
        pos += p
        nor += n
        uv += u
        idx += [base + j for j in i]
    return pos, nor, uv, idx, turn


def add_prop(doc, binary, slot, kind):
    pos, nor, uv, idx, turn = _prop(kind)
    binary = bytearray(binary)

    def put(data, count, typ, comp, target, mm=False):
        while len(binary) % 4:
            binary.append(0)
        doc['bufferViews'].append({'buffer': 0, 'byteOffset': len(binary), 'byteLength': len(data), 'target': target})
        binary.extend(data)
        acc = {'bufferView': len(doc['bufferViews']) - 1, 'componentType': comp, 'count': count, 'type': typ}
        if mm:
            acc['min'] = [min(p[i] for p in pos) for i in range(3)]
            acc['max'] = [max(p[i] for p in pos) for i in range(3)]
        doc['accessors'].append(acc)
        return len(doc['accessors']) - 1

    flat = lambda rows: b''.join(struct.pack('<%df' % len(r), *r) for r in rows)
    a_pos = put(flat(pos), len(pos), 'VEC3', 5126, 34962, mm=True)
    a_nor = put(flat(nor), len(nor), 'VEC3', 5126, 34962)
    a_uv = put(flat(uv), len(uv), 'VEC2', 5126, 34962)
    a_idx = put(struct.pack('<%dH' % len(idx), *idx), len(idx), 'SCALAR', 5123, 34963)
    material = next(p['material'] for m in doc['meshes'] for p in m['primitives'] if 'material' in p)
    doc['meshes'].append({'name': kind, 'primitives': [{
        'attributes': {'POSITION': a_pos, 'NORMAL': a_nor, 'TEXCOORD_0': a_uv},
        'indices': a_idx, 'material': material}]})
    doc['nodes'].append({'name': kind, 'mesh': len(doc['meshes']) - 1, 'rotation': turn})
    parent = next((n for n in doc['nodes'] if n.get('name') == slot), None)
    assert parent is not None, 'no such slot: ' + slot
    parent.setdefault('children', []).append(len(doc['nodes']) - 1)
    return binary


def character(src, dst, clips, meshes, texture, props=()):
    doc, binary = read_glb(src)
    for spec in props:
        slot, kind = spec.split(':')
        binary = add_prop(doc, binary, slot, kind)
        meshes = list(meshes) + [kind]
    names = {a['name'] for a in doc['animations']}
    missing = [c for c in clips if c not in names]
    assert not missing, 'no such clips: %s' % missing
    doc['animations'] = [a for a in doc['animations'] if a['name'] in clips]
    have = {n.get('name') for n in doc['nodes'] if 'mesh' in n}
    missing = [m for m in meshes if m not in have]
    assert not missing, 'no such mesh nodes: %s' % missing
    for n in doc['nodes']:
        if 'mesh' in n and n.get('name') not in meshes:
            del n['mesh']
    doc, binary = repack(doc, binary)
    # The embedded texture moves to art/textures/ (shared, baked once).
    assert len(doc.get('images', [])) == 1, 'one texture expected'
    img = doc['images'][0]
    if 'uri' in img:
        # Already imported: the texture is in art/textures/ (keep it there).
        write_glb(dst, doc, binary)
        return
    v = doc['bufferViews'][img.pop('bufferView')]
    png = bytes(binary[v['byteOffset']:v['byteOffset'] + v['byteLength']])
    assert png[:8] == b'\x89PNG\r\n\x1a\n', 'PNG expected'
    open(texture, 'wb').write(png)
    img.pop('mimeType', None)
    img['uri'] = 'textures/' + os.path.basename(texture)
    doc, binary = repack(doc, binary)  # drop the now-unused image view
    write_glb(dst, doc, binary)


def opt(name):
    args = sys.argv
    return args[args.index(name) + 1] if name in args else None


if __name__ == '__main__':
    mode, src, dst = sys.argv[1:4]
    if mode == 'building':
        building(src, dst)
    elif mode == 'character':
        props = opt('--props').split(',') if opt('--props') else ()
        character(src, dst, opt('--clips').split(','), opt('--meshes').split(','), opt('--texture'), props)
    else:
        sys.exit(__doc__)
    print(dst, os.path.getsize(dst), 'bytes')
