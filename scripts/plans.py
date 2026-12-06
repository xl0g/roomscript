#!/usr/bin/env python3
"""Génère les plans (maps/*.txt) des jeux d'exemple qui construisent leur décor eux-mêmes.

Tous partagent le même hall à gauche (x 4-8, y 1-14) avec la porte en (3, 5) ; le terrain de jeu est à droite,
entouré de vide pour que personne ne marche dessus (sauf indication). Format : celui de l'éditeur de plan d'Octane
(x = vide, 0-9 puis a-z = hauteur). Usage : python3 scripts/plans.py
"""
import math
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "maps"


def base(w, h):
    g = [["x"] * w for _ in range(h)]
    for y in range(1, 15):
        for x in range(4, 9):
            g[y][x] = "0"      # le hall
    g[5][3] = "0"              # la porte
    return g


def rect(g, x1, y1, x2, y2):
    for y in range(y1, y2 + 1):
        for x in range(x1, x2 + 1):
            g[y][x] = "0"


def chemin(coins):
    out = [coins[0]]
    for (ax, ay), (bx, by) in zip(coins, coins[1:]):
        dx, dy = (bx > ax) - (bx < ax), (by > ay) - (by < ay)
        x, y = ax, ay
        while (x, y) != (bx, by):
            x, y = x + dx, y + dy
            out.append((x, y))
    return out


def towerdef():
    g = base(26, 16)
    coins = [(23, 2), (11, 2), (11, 5), (22, 5), (22, 8), (11, 8), (11, 11), (22, 11), (22, 13), (10, 13)]
    for x, y in chemin(coins):
        g[y][x] = "0"
    for y in (4, 7, 10):
        for x in (13, 15, 17, 19, 21):
            g[y][x] = "0"
    for x in (13, 16, 19):
        g[12][x] = "0"
    return g


def echecs():
    g = base(26, 16)
    rect(g, 12, 3, 19, 10)
    return g


def tetris():
    g = base(30, 22)
    rect(g, 12, 1, 21, 20)
    rect(g, 24, 2, 27, 5)
    return g


def course():
    g = base(34, 16)
    rect(g, 12, 4, 31, 8)
    return g


def loup_garou():
    g = base(27, 20)
    for x in range(9, 13):
        g[9][x] = "0"          # chemin du hall à la place
    cx, cy, r = 19, 9, 6
    for y in range(cy - r, cy + r + 1):
        for x in range(cx - r, cx + r + 1):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r + 1:
                g[y][x] = "0"
    rect(g, 11, 16, 15, 18)    # le cimetière, isolé
    return g


def jeu_2048():
    g = base(24, 16)
    rect(g, 12, 2, 22, 12)
    return g


def cinema():
    g = base(38, 16)
    rect(g, 12, 2, 35, 13)
    return g


def panneau():
    g = base(43, 16)
    rect(g, 12, 4, 41, 10)
    return g


def labyrinthe_3d():
    # l'écran tourné (pixel u, v -> dalle 12 + (u+v)/2, 11 + (v-u)/2), la mini-carte 16 x 16, le hall et la porte
    g = [["x"] * 56 for _ in range(42)]
    for v in range(28):
        for u in range(-20, 20):
            if (u + v) % 2 == 0:
                g[11 + (v - u) // 2][12 + (u + v) // 2] = "0"
    rect(g, 38, 25, 53, 40)    # mini-carte
    rect(g, 38, 14, 44, 22)    # hall
    g[18][45] = "0"            # porte
    return g


def bombes():
    # arène 13 x 11 en (12, 2) : les piliers (cases impaires) sont des trous ; hall x 2-8 y 3-11, porte (1, 7)
    g = [["x"] * 26 for _ in range(14)]
    for gy in range(11):
        for gx in range(13):
            if not (gx % 2 == 1 and gy % 2 == 1):
                g[2 + gy][12 + gx] = "0"
    rect(g, 2, 3, 8, 11)
    g[7][1] = "0"
    return g


def rpg():
    # village x 1-13 y 2-21 (porte (0, 12)), pont y 11-13, forêt x 16-30 y 8-22, couloir x 27-28 y 7, grotte x 25-30 y 1-6
    g = [["x"] * 32 for _ in range(24)]
    rect(g, 1, 2, 13, 21)
    g[12][0] = "0"
    rect(g, 14, 11, 15, 13)
    rect(g, 16, 8, 30, 22)
    rect(g, 27, 7, 28, 7)
    rect(g, 25, 1, 30, 6)
    return g


def labo03():
    # 14 × 12 cases (x 1-14, y 1-12), porte à gauche en (0, 6)
    g = [["x"] * 16 for _ in range(14)]
    rect(g, 1, 1, 14, 12)
    g[6][0] = "0"
    return g


def snake():
    # plateau 20 × 14 en (11, 2), séparé du hall (x 4-8) par deux colonnes vides : personne ne marche dessus
    g = base(32, 18)
    for y in range(2, 16):
        for x in range(11, 31):
            g[y][x] = "0"
    return g


def palais():
    # le palais : un grand sol x 2-25 y 2-24 (porte à gauche en (1, 13)) ; l'écran géant 16 × 10 en (28, 4), séparé
    # du sol par deux colonnes vides
    g = [["x"] * 46 for _ in range(27)]
    rect(g, 2, 2, 25, 24)
    g[13][1] = "0"
    rect(g, 28, 4, 43, 13)
    return g


# Les Profondeurs : le hall des spectateurs à gauche, puis 3 zones de donjon (« # » = mur, donc vide dans le plan)
PROFONDEURS = {
    "z1": (11, 2, [".............",
                   ".###.....###.",
                   ".#.........#.",
                   ".#..###.#..#.",
                   "....#...#....",
                   ".#..#.###..#.",
                   ".#.........#.",
                   ".###..#..###.",
                   "......#......",
                   "............."]),
    "z2": (11, 14, [".............",
                    ".###.....###.",
                    ".............",
                    ".............",
                    ".............",
                    ".............",
                    "..###...###..",
                    ".............",
                    ".#.........#.",
                    ".............",
                    "............."]),
    "z3": (26, 8, [".........",
                   ".........",
                   "..#...#..",
                   ".........",
                   ".........",
                   ".........",
                   ".........",
                   ".........",
                   "..#...#..",
                   ".........",
                   ".........",
                   ".........",
                   "........."]),
}


def profondeurs():
    g = [["x"] * 36 for _ in range(27)]
    rect(g, 2, 8, 8, 16)            # le hall des spectateurs
    g[12][1] = "0"                  # la porte
    for x0, y0, rows in PROFONDEURS.values():
        for dy, row in enumerate(rows):
            for dx, c in enumerate(row):
                if c != "#":
                    g[y0 + dy][x0 + dx] = "0"
    g[12][17] = g[13][17] = "0"     # couloir zone 1 → zone 2 (porte de la clé en (17, 12))
    g[19][24] = g[19][25] = "0"     # couloir zone 2 → zone 3 (porte des leviers en (24, 19))
    return g


PLANS = {"towerdef_magie": towerdef, "echecs_magie": echecs, "tetris_magie": tetris, "course_paris": course,
         "loup_garou": loup_garou, "jeu_2048": jeu_2048, "panneau": panneau, "cinema_magie": cinema, "pong": cinema,
         "labyrinthe_3d": labyrinthe_3d, "bombes": bombes, "rpg": rpg, "labo03": labo03, "snake": snake, "palais": palais, "profondeurs": profondeurs}

if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    for nom, f in PLANS.items():
        txt = "\n".join("".join(r) for r in f()) + "\n"
        (OUT / f"{nom}.txt").write_text(txt, encoding="utf-8")
        print(f"maps/{nom}.txt")
