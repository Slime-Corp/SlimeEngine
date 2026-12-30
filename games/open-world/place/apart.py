"""Draws apart the faces of two paints that lie in the same place: the card could not tell which to show, and they would flicker as one walks."""

import numpy as np

NEAR = 0.0009  # two faces nearer than this fight for the same pixels
STEP = 0.0010  # how far the upper one must lie over the other
MOST = 0.03  # how far a face may be moved in all
FAR = 700  # from here on, in metres from the piece's origin, a millimetre changes nothing that the card can tell


def fan(faces):
    """The triangles of the faces, and the face of each."""
    n = np.fromiter((len(f) for f in faces), int, len(faces))
    flat = np.fromiter((i for f in faces for i in f), int, n.sum())
    start = np.concatenate(([0], np.cumsum(n)[:-1]))
    of = np.repeat(np.arange(len(faces)), np.maximum(n - 2, 0))
    k = np.arange(len(of)) - np.repeat(
        np.concatenate(([0], np.cumsum(np.maximum(n - 2, 0))[:-1])), np.maximum(n - 2, 0)
    )
    return np.stack((flat[start[of]], flat[start[of] + k + 1], flat[start[of] + k + 2]), 1), of


def fights(v, tri, of, paint, cell, seed):
    """The pairs of faces of two paints that share a place, the older first."""
    t = v[tri]
    c = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
    a = np.linalg.norm(c, axis=1) / 2
    ok = (a > cell * cell * 0.02) & (np.abs(t.mean(1)).max(1) < FAR)
    t, c, a, of = t[ok], c[ok], a[ok], of[ok]
    if not len(t):
        return None
    n = c / (2 * a[:, None])
    k = np.minimum((a / cell**2 * 2).astype(int) + 2, 20000)
    i = np.repeat(np.arange(len(t)), k)
    u, w = np.random.default_rng(seed).random((2, len(i)))
    s = u + w > 1
    u[s], w[s] = 1 - u[s], 1 - w[s]
    p = t[i, 0] + (t[i, 1] - t[i, 0]) * u[:, None] + (t[i, 2] - t[i, 0]) * w[:, None]
    n = n[i]
    f = of[i]
    d = (p * n).sum(1)
    rows = np.arange(len(p))
    ax = np.abs(n).argmax(1)
    o = np.array([[1, 2], [0, 2], [0, 1]])[ax]
    q = np.round(n * 40).astype(np.int64) + 41
    x, y = (np.floor(p[rows, o[:, j]] / cell).astype(np.int64) + 16384 for j in (0, 1))
    key = ((ax * 2 + (n[rows, ax] > 0)).astype(np.int64) * 83 + q[:, 0]) * 83 * 83 + q[:, 1] * 83 + q[:, 2]
    key = (key * 32768 + x) * 32768 + y
    s = np.lexsort((d, key))
    key, d, f = key[s], d[s], f[s]
    low, high, gap = [], [], []
    for hop in (1, 2, 3, 5):
        hit = (key[hop:] == key[:-hop]) & (d[hop:] - d[:-hop] < NEAR) & (paint[f[hop:]] != paint[f[:-hop]])
        low.append(f[:-hop][hit])
        high.append(f[hop:][hit])
        gap.append((d[hop:] - d[:-hop])[hit])
    return np.concatenate(low), np.concatenate(high), np.concatenate(gap)


def normals(v, faces, which):
    out = {}
    for i in which:
        q = v[list(faces[i])]
        r = np.roll(q, -1, 0)
        n = np.cross(q, r).sum(0)
        out[i] = n / max(np.linalg.norm(n), 1e-12)
    return out


def apart(verts, faces, paints):
    """The vertices, moved a millimetre or so where two faces fight: the one that lay over the other stays there, or the last made."""
    v = np.array([tuple(q) for q in verts], float)
    first = v.copy()
    names = {p: i for i, p in enumerate(sorted(set(paints)))}
    paint = np.array([names[p] for p in paints])
    tri, of = fan(faces)
    cell = 0.05 if np.ptp(v, axis=0).max() < 130 else 0.6
    for turn in range(16 if cell < 0.1 else 3):
        got = fights(v, tri, of, paint, cell, turn)
        if got is None or not len(got[0]):
            break
        pairs = {}
        for a, b, g in zip(*(q.tolist() for q in got)):
            p = (a, b)
            pairs[p] = min(pairs.get(p, 1), g)
        n = normals(v, faces, {i for p in pairs for i in p})
        order = []
        for (a, b), g in pairs.items():  # b lies over a now: was it so at first?
            was = float((first[faces[b][0]] - first[faces[a][0]]) @ n[a])
            if was > 0.0002 or was > -0.0002 and b > a:
                order.append((b, a, g))
            else:
                order.append((a, b, -g))
        need = {}
        order.sort()
        for _ in range(3):
            for up, low, g in order:
                need[up] = min(max(need.get(up, 0), need.get(low, 0) + STEP * (1 + 0.1 * turn) - g), MOST)
        shift = np.zeros_like(v)
        for i, h in need.items():
            if h > 0:
                f = list(faces[i])
                shift[f] += np.maximum(h - shift[f] @ n[i], 0)[:, None] * n[i]
        v += shift
    return [tuple(q) for q in v]
