"""A minimal QR code encoder (byte mode, error correction level M, versions 1-10).

Written for Stonehaven (no third-party code, standard library only). It follows
ISO/IEC 18004: Reed-Solomon over GF(256) with polynomial 0x11D, block
interleaving, finder/timing/alignment patterns, format and version bits, and the
mask with the lowest penalty. Versions 1-10 at level M hold up to 213 bytes;
the link URL is about 70.

    matrix(text) -> list of rows, each a list of bools (True = dark), no quiet zone
"""

# Error correction level M, versions 0 (unused) to 10.
_ECC_PER_BLOCK = (-1, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26)
_BLOCKS = (-1, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5)
_FORMAT_M = 0  # format bits for level M
MAX_VERSION = 10


def _raw_modules(ver):
    """Data + EC modules in a symbol (everything but function patterns)."""
    n = (16 * ver + 128) * ver + 64
    if ver >= 2:
        align = ver // 7 + 2
        n -= (25 * align - 10) * align - 55
        if ver >= 7:
            n -= 36
    return n


def _data_codewords(ver):
    return _raw_modules(ver) // 8 - _ECC_PER_BLOCK[ver] * _BLOCKS[ver]


def capacity(ver):
    """Bytes a version holds in byte mode at level M."""
    header = 4 + (8 if ver <= 9 else 16)
    return (_data_codewords(ver) * 8 - header) // 8


# ---------------------------------------------------------------- Reed-Solomon
def _gf_mul(x, y):
    z = 0
    for i in range(7, -1, -1):
        z = (z << 1) ^ ((z >> 7) * 0x11D)
        z ^= ((y >> i) & 1) * x
    return z & 0xFF


def _rs_divisor(degree):
    result = [0] * (degree - 1) + [1]
    root = 1
    for _ in range(degree):
        for j in range(degree):
            result[j] = _gf_mul(result[j], root)
            if j + 1 < degree:
                result[j] ^= result[j + 1]
        root = _gf_mul(root, 0x02)
    return result


def _rs_remainder(data, divisor):
    result = [0] * len(divisor)
    for b in data:
        factor = b ^ result.pop(0)
        result.append(0)
        for i, coef in enumerate(divisor):
            result[i] ^= _gf_mul(coef, factor)
    return result


def _codewords(data, ver):
    """Data codewords split into blocks, EC added, interleaved."""
    nblocks = _BLOCKS[ver]
    ecclen = _ECC_PER_BLOCK[ver]
    raw = _raw_modules(ver) // 8
    nshort = nblocks - raw % nblocks
    shortlen = raw // nblocks
    div = _rs_divisor(ecclen)
    blocks = []
    k = 0
    for i in range(nblocks):
        n = shortlen - ecclen + (0 if i < nshort else 1)
        dat = data[k:k + n]
        k += n
        ecc = _rs_remainder(dat, div)
        if i < nshort:
            dat = dat + [None]  # placeholder so every block has the same length
        blocks.append(dat + ecc)
    out = []
    for i in range(len(blocks[0])):
        for j, blk in enumerate(blocks):
            if blk[i] is not None:
                out.append(blk[i])
    assert len(out) == raw
    return out


# ---------------------------------------------------------------- symbol
def _alignment_positions(ver):
    if ver == 1:
        return []
    n = ver // 7 + 2
    size = ver * 4 + 17
    step = (ver * 8 + n * 3 + 5) // (n * 4 - 4) * 2
    return [6] + sorted(size - 7 - i * step for i in range(n - 1))


class _Symbol:
    def __init__(self, ver):
        self.ver = ver
        self.size = ver * 4 + 17
        self.m = [[False] * self.size for _ in range(self.size)]
        self.fn = [[False] * self.size for _ in range(self.size)]

    def put(self, x, y, dark):
        self.m[y][x] = bool(dark)
        self.fn[y][x] = True

    def draw_functions(self):
        size = self.size
        for i in range(size):
            self.put(6, i, i % 2 == 0)
            self.put(i, 6, i % 2 == 0)
        for cx, cy in ((3, 3), (size - 4, 3), (3, size - 4)):
            for dy in range(-4, 5):
                for dx in range(-4, 5):
                    x, y = cx + dx, cy + dy
                    if 0 <= x < size and 0 <= y < size:
                        d = max(abs(dx), abs(dy))
                        self.put(x, y, d not in (2, 4))
        pos = _alignment_positions(self.ver)
        last = len(pos) - 1
        for i, ax in enumerate(pos):
            for j, ay in enumerate(pos):
                if (i, j) in ((0, 0), (0, last), (last, 0)):
                    continue  # finder corners
                for dy in range(-2, 3):
                    for dx in range(-2, 3):
                        self.put(ax + dx, ay + dy, max(abs(dx), abs(dy)) != 1)
        self.draw_format(0)  # reserve; redrawn with the chosen mask
        if self.ver >= 7:
            rem = self.ver
            for _ in range(12):
                rem = (rem << 1) ^ ((rem >> 11) * 0x1F25)
            bits = self.ver << 12 | rem
            for i in range(18):
                bit = (bits >> i) & 1
                a, b = size - 11 + i % 3, i // 3
                self.put(a, b, bit)
                self.put(b, a, bit)

    def draw_format(self, mask):
        data = _FORMAT_M << 3 | mask
        rem = data
        for _ in range(10):
            rem = (rem << 1) ^ ((rem >> 9) * 0x537)
        bits = (data << 10 | rem) ^ 0x5412
        bit = lambda i: (bits >> i) & 1  # noqa: E731
        size = self.size
        for i in range(6):
            self.put(8, i, bit(i))
        self.put(8, 7, bit(6))
        self.put(8, 8, bit(7))
        self.put(7, 8, bit(8))
        for i in range(9, 15):
            self.put(14 - i, 8, bit(i))
        for i in range(8):
            self.put(size - 1 - i, 8, bit(i))
        for i in range(8, 15):
            self.put(8, size - 15 + i, bit(i))
        self.put(8, size - 8, 1)  # the dark module

    def draw_data(self, codewords):
        size = self.size
        i = 0
        total = len(codewords) * 8
        right = size - 1
        while right >= 1:
            if right == 6:
                right = 5
            for vert in range(size):
                for j in range(2):
                    x = right - j
                    upward = ((right + 1) & 2) == 0
                    y = size - 1 - vert if upward else vert
                    if not self.fn[y][x] and i < total:
                        self.m[y][x] = (codewords[i >> 3] >> (7 - (i & 7))) & 1 == 1
                        i += 1
            right -= 2

    def apply_mask(self, mask):
        for y in range(self.size):
            for x in range(self.size):
                if self.fn[y][x]:
                    continue
                if mask == 0:
                    inv = (x + y) % 2 == 0
                elif mask == 1:
                    inv = y % 2 == 0
                elif mask == 2:
                    inv = x % 3 == 0
                elif mask == 3:
                    inv = (x + y) % 3 == 0
                elif mask == 4:
                    inv = (x // 3 + y // 2) % 2 == 0
                elif mask == 5:
                    inv = x * y % 2 + x * y % 3 == 0
                elif mask == 6:
                    inv = (x * y % 2 + x * y % 3) % 2 == 0
                else:
                    inv = ((x + y) % 2 + x * y % 3) % 2 == 0
                if inv:
                    self.m[y][x] = not self.m[y][x]

    def penalty(self):
        size, m = self.size, self.m
        score = 0
        lines = [row for row in m] + [[m[y][x] for y in range(size)] for x in range(size)]
        finder = (True, False, True, True, True, False, True)
        for line in lines:
            run, prev = 0, None
            for v in line:
                if v == prev:
                    run += 1
                else:
                    if run >= 5:
                        score += run - 2
                    run, prev = 1, v
            if run >= 5:
                score += run - 2
            # 1:1:3:1:1 finder-like runs with 4 light modules on a side.
            padded = [False] * 4 + line + [False] * 4
            for i in range(len(padded) - 6):
                if tuple(padded[i:i + 7]) == finder:
                    before = padded[max(0, i - 4):i]
                    after = padded[i + 7:i + 11]
                    if (len(before) == 4 and not any(before)) or (len(after) == 4 and not any(after)):
                        score += 40
        for y in range(size - 1):
            for x in range(size - 1):
                c = m[y][x]
                if c == m[y][x + 1] == m[y + 1][x] == m[y + 1][x + 1]:
                    score += 3
        dark = sum(sum(row) for row in m)
        total = size * size
        k = (abs(dark * 20 - total * 10) + total - 1) // total - 1
        score += max(0, k) * 10
        return score


def _bits_for(data, ver):
    cap = _data_codewords(ver)
    bits = []

    def push(val, n):
        bits.extend((val >> i) & 1 for i in range(n - 1, -1, -1))

    push(0b0100, 4)
    push(len(data), 8 if ver <= 9 else 16)
    for b in data:
        push(b, 8)
    push(0, min(4, cap * 8 - len(bits)))
    push(0, (-len(bits)) % 8)
    out = [int("".join(map(str, bits[i:i + 8])), 2) for i in range(0, len(bits), 8)]
    pad = 0xEC
    while len(out) < cap:
        out.append(pad)
        pad ^= 0xEC ^ 0x11
    return out


def matrix(text, mask=None):
    """The QR modules for `text` (str or bytes): rows of bools, True = dark. Raises ValueError if too long."""
    data = text.encode("utf-8") if isinstance(text, str) else bytes(text)
    ver = next((v for v in range(1, MAX_VERSION + 1) if capacity(v) >= len(data)), None)
    if ver is None:
        raise ValueError(f"too long for a QR code here ({len(data)} bytes, at most {capacity(MAX_VERSION)})")
    codewords = _codewords(_bits_for(data, ver), ver)
    best = None
    for k in ([mask] if mask is not None else range(8)):
        s = _Symbol(ver)
        s.draw_functions()
        s.draw_data(codewords)
        s.apply_mask(k)
        s.draw_format(k)
        p = s.penalty()
        if best is None or p < best[0]:
            best = (p, s)
    return [row[:] for row in best[1].m]


def ascii_art(mods, quiet=2):
    """Text rendering (two characters a module) for logs and tests."""
    size = len(mods)
    blank = "  " * (size + 2 * quiet)
    rows = [blank] * quiet
    for row in mods:
        rows.append("  " * quiet + "".join("##" if v else "  " for v in row) + "  " * quiet)
    return "\n".join(rows + [blank] * quiet)
