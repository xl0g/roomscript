"""Génère des animations ASCII 24 x 12 pour le cinéma RoomScript.
Palette : . noir  - gris  m magenta  r rose  v vert  t turquoise  c cyan  b bleu  j jaune  o orange"""
import random
W, H = 24, 12
random.seed(7)

def vide(c="."):
    return [[c] * W for _ in range(H)]

def put(g, x, y, ch):
    if 0 <= x < W and 0 <= y < H and ch != " ":
        g[y][x] = ch

def sprite(g, x0, y0, lignes):
    for dy, l in enumerate(lignes):
        for dx, ch in enumerate(l):
            put(g, x0 + dx, y0 + dy, ch)

def txt(g):
    return ["".join(r) for r in g]

scenes = {}

# ---------- la fusée ----------
etoiles = [(random.randrange(W), random.randrange(H - 2)) for _ in range(14)]
FUSEE = [" r ", " r ", "-c-", "---", "---", "b-b", "b b"]
frames = []
for f in range(16):
    g = vide()
    for i, (x, y) in enumerate(etoiles):
        put(g, x, y, "-" if (i + f) % 3 else "j")
    for x in range(W):
        put(g, x, 11, "v")
    y0 = 4 - max(0, f - 3) * 1          # posée 3 images, puis elle monte
    if f >= 3:
        y0 = 4 - (f - 3)
    sprite(g, 10, y0, FUSEE)
    flamme = ["joj", " o "] if f % 2 == 0 else ["ojo", " j "]
    if f >= 2:
        sprite(g, 10, y0 + 7, flamme)
    if f >= 3:                          # fumée au sol
        for k in range(min(6, f - 2)):
            put(g, 11 - k, 10, "-")
            put(g, 11 + k, 10, "-")
    frames.append(txt(g))
scenes["FUSEE"] = frames

# ---------- l'aquarium ----------
POISSON = [["  ooo ", "jooo.o", "  ooo "], ["  rrr ", "trrr.r", "  rrr "]]
frames = []
bulles = [(3, 10), (15, 8), (20, 11)]
for f in range(18):
    g = vide("b")
    for x in range(W):
        put(g, x, 11, "j")
        if x % 3 == 0:
            put(g, x, 10, "j")
    for i, ax in enumerate([2, 7, 13, 19, 22]):          # algues qui ondulent
        for k in range(3 + i % 2):
            dx = 1 if (k + f + i) % 4 < 2 else 0
            put(g, ax + dx, 10 - k, "v")
    sprite(g, -6 + f * 2, 3, POISSON[0])                 # un poisson vers la droite
    sprite(g, 24 - (f * 3) % 30, 7, [l[::-1] for l in POISSON[1]])   # un autre vers la gauche
    for bx, by in bulles:
        put(g, bx + (f % 2), (by - f) % 11, "c")
    frames.append(txt(g))
scenes["AQUARIUM"] = frames

# ---------- le bonhomme de neige ----------
BONHOMME = ["  bbb  ", " bbbbb ", "  ---  ", " -.-.- ", " --o-- ", "  ---  ", " ----- ",
            "--- ---", " ----- "]
flocons = [(random.randrange(W), random.randrange(H)) for _ in range(22)]
frames = []
for f in range(12):
    g = vide()
    for x in range(W):
        put(g, x, 11, "-")
    for (x, y) in flocons:
        yy = (y + f) % 11
        xx = (x + (1 if (yy + f) % 6 == 0 else 0)) % W
        put(g, xx, yy, "-" if (x + y) % 2 else "c")
    sprite(g, 3, 2, BONHOMME)
    put(g, 2, 6 + f % 2, "o")                   # un bras qui salue
    put(g, 10, 6, "o")
    frames.append(txt(g))
scenes["NEIGE"] = frames

# ---------- la ville la nuit ----------
immeubles = [(0, 6, 4), (4, 3, 4), (8, 7, 3), (11, 2, 5), (16, 5, 4), (20, 4, 4)]
frames = []
for f in range(12):
    g = vide()
    sprite(g, 19, 0, [" jj", "jj ", " jj"])     # la lune
    for i, (x0, haut, larg) in enumerate(immeubles):
        for y in range(haut, H):
            for x in range(x0, x0 + larg):
                put(g, x, y, "-")
        for y in range(haut + 1, H - 1, 2):
            for x in range(x0 + 1, x0 + larg - 1, 2):
                allume = (x * 7 + y * 3 + i + (f // 2) * 5) % 4 != 0
                put(g, x, y, "j" if allume else ".")
    sx = 2 + f * 2                               # étoile filante
    if sx < 18:
        put(g, sx, 1 + f // 3, "j")
        put(g, sx - 1, 1 + f // 3, "c")
        put(g, sx - 2, 1 + (f - 1) // 3, "-")
    frames.append(txt(g))
scenes["VILLE"] = frames

# ---------- le canard ----------
CANARD = [["  jj  ", " j.jo ", "jjjj  ", " jjjj ", "  oo  "], ["  jj  ", " j.jo ", "jjjj  ", " jjjj ", " o  o "]]
frames = []
for f in range(16):
    g = vide("c")
    for x in range(W):
        for y in range(9, H):
            put(g, x, y, "b" if (x + f + y) % 5 else "c")
    sprite(g, 2, 1, ["jj", "jj"])                # le soleil
    sprite(g, -5 + f * 2, 5, CANARD[f % 2])
    frames.append(txt(g))
scenes["CANARD"] = frames

# ---------- l'alien ----------
ALIEN = [["v  vv  v", " v vv v ", " vvvvvv ", "vv.vv.vv", "vvvvvvvv", " vv  vv ", " v    v "],
         ["   vv   ", "v  vv  v", "vvvvvvvv", "vv.vv.vv", " vvvvvv ", " vv  vv ", "v      v"]]
frames = []
for f in range(8):
    g = vide()
    for i, (x, y) in enumerate(etoiles[:8]):
        put(g, x, y, "-")
    sprite(g, 8, 3 + (f % 2), ALIEN[f % 2])
    if f % 4 < 2:
        sprite(g, 17, 2, ["mm", "mm"])           # une petite soucoupe
    frames.append(txt(g))
scenes["ALIEN"] = frames

# ---------- le smiley ----------
def smiley(oeil_g, oeil_d, bouche):
    g = vide()
    for y in range(H):
        for x in range(W):
            if ((x - 11.5) / 7.5) ** 2 + ((y - 5.5) / 5.6) ** 2 <= 1:
                put(g, x, y, "j")
    sprite(g, 8, 3, [oeil_g, oeil_g])
    sprite(g, 14, 3, [oeil_d, oeil_d])
    sprite(g, 7, 7, bouche)
    return txt(g)
SOURIRE = ["..      ..", " ........ "]
scenes["SMILEY"] = [smiley("..", "..", SOURIRE), smiley("..", "j.", SOURIRE).copy() if False else smiley("..", "jj", SOURIRE), smiley("..", "..", SOURIRE),
                    smiley("jj", "jj", SOURIRE), smiley("..", "..", ["  rrrrrr  ", "   rrrr   "])]

# ---------- compte à rebours ----------
GROS = {"3": ["######", "     #", "  ####", "     #", "     #", "######"],
        "2": ["######", "     #", "######", "#     ", "#     ", "######"],
        "1": ["  ##  ", " ###  ", "  ##  ", "  ##  ", "  ##  ", "######"],
        "G": ["######", "#     ", "# ####", "#    #", "#    #", "######"],
        "O": ["######", "#    #", "#    #", "#    #", "#    #", "######"]}
def gros(g, x0, y0, ch, coul):
    for dy, l in enumerate(GROS[ch]):
        for dx, c in enumerate(l):
            if c == "#":
                put(g, x0 + dx, y0 + dy * 2 - dy // 2 if False else y0 + dy, coul)
frames = []
for ch, coul in [("3", "r"), ("2", "o"), ("1", "j")]:
    g = vide()
    gros(g, 9, 3, ch, coul)
    frames.append(txt(g))
g = vide()
gros(g, 4, 3, "G", "v")
gros(g, 13, 3, "O", "v")
frames.append(txt(g))
scenes["DECOMPTE"] = frames

# ---------- sortie RoomScript ----------
out = []
for nom, imgs in scenes.items():
    for img in imgs:
        assert len(img) == H and all(len(l) == W for l in img), nom
    out.append(f"{nom} = [")
    for k, img in enumerate(imgs):
        out.append("  [")
        out.append(",\n".join(f'    "{l}"' for l in img))
        out.append("  ]" + ("," if k < len(imgs) - 1 else ""))
    out.append("]")
    out.append("")
print("\n".join(out))
import sys
print(f"// {sum(len(v) for v in scenes.values())} images", file=sys.stderr)
for nom in ["FUSEE", "AQUARIUM", "VILLE"]:
    print(f"--- {nom} image 6", file=sys.stderr)
    print("\n".join(scenes[nom][6]), file=sys.stderr)
