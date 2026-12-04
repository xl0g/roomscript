// ============================ CINÉMA ASCII · Magie ============================
// Un écran de 24 x 12 dalles Banzai qui passe un film en boucle dès qu'il y a quelqu'un dans la room :
// 13 scènes (cœur, compte à rebours, fusée, balle, aquarium, plasma, canard, ville la nuit, bonhomme de neige,
// alien, smiley, feux d'artifice, et ton film).
// Le script construit l'écran lui-même au lancement (map : maps/cinema_magie.txt ; l'écran est entouré de vide).
//
// Une image = 12 lignes de 24 caractères, un caractère = une dalle :
//   .  noir     -  gris     m  magenta   r  rose     v  vert
//   t  turquoise   c  cyan   b  bleu     j  jaune    o  orange
// Dessine tes propres images dans la liste MON_FILM : elles passent à la fin de la séance.
// « !film » dans le chat relance la séance depuis le début.

// ---------- La place de l'écran ----------
X0 = 12                        // coin en haut à gauche
Y0 = 2

L = 24
H = 12
PAL = ".-mrvtcbjo"
COUL = [0, 1, 4, 5, 8, 7, 10, 11, 13, 14]
ARC = [11, 10, 7, 8, 13, 14, 5, 4]          // arc-en-ciel
MODE_TEST = faux

ecran = []                     // les 288 dalles, rangée par rangée (posées au démarrage)
vu = []
relancer = faux

// ------------------------------ l'écran ------------------------------
fonction pause(s)
  si MODE_TEST alors
    attendre 0
  sinon
    attendre s
  fin
fin

fonction image_vide()
  local img = []
  repeter L * H fois
    ajouter(img, 0)
  fin
  retour img
fin

fonction pixel(img, x, y, c)
  x = arrondi(x)
  y = arrondi(y)
  si x >= 1 et x <= L et y >= 1 et y <= H alors img[(y - 1) * L + x] = c
fin

// n'envoie que les dalles qui changent
fonction montrer(img)
  pour i de 1 a L * H
    si vu[i] != img[i] alors
      vu[i] = img[i]
      etat ecran[i], img[i]
    fin
  fin
fin

fonction depuis_ascii(lignes)
  local img = image_vide()
  pour y de 1 a H
    local l = lignes[y]
    pour x de 1 a L
      local p = position(PAL, l[x])
      si p > 0 alors img[(y - 1) * L + x] = COUL[p]
    fin
  fin
  retour img
fin

fonction projeter(lignes, duree)
  montrer(depuis_ascii(lignes))
  pause(duree)
fin

// ------------------------------ police 3 x 5 ------------------------------
LETTRES = "ABCDEFGHIJKLMNOPQRSTUVWXYZ !"
POLICE = [
  [".#.", "#.#", "###", "#.#", "#.#"], ["##.", "#.#", "##.", "#.#", "##."], [".##", "#..", "#..", "#..", ".##"],
  ["##.", "#.#", "#.#", "#.#", "##."], ["###", "#..", "##.", "#..", "###"], ["###", "#..", "##.", "#..", "#.."],
  [".##", "#..", "#.#", "#.#", ".##"], ["#.#", "#.#", "###", "#.#", "#.#"], ["###", ".#.", ".#.", ".#.", "###"],
  ["..#", "..#", "..#", "#.#", ".#."], ["#.#", "#.#", "##.", "#.#", "#.#"], ["#..", "#..", "#..", "#..", "###"],
  ["#.#", "###", "###", "#.#", "#.#"], ["##.", "#.#", "#.#", "#.#", "#.#"], [".#.", "#.#", "#.#", "#.#", ".#."],
  ["##.", "#.#", "##.", "#..", "#.."], [".#.", "#.#", "#.#", "##.", ".##"], ["##.", "#.#", "##.", "#.#", "#.#"],
  [".##", "#..", ".#.", "..#", "##."], ["###", ".#.", ".#.", ".#.", ".#."], ["#.#", "#.#", "#.#", "#.#", "###"],
  ["#.#", "#.#", "#.#", "#.#", ".#."], ["#.#", "#.#", "###", "###", "#.#"], ["#.#", "#.#", ".#.", "#.#", "#.#"],
  ["#.#", "#.#", ".#.", ".#.", ".#."], ["###", "..#", ".#.", "#..", "###"], ["...", "...", "...", "...", "..."],
  [".#.", ".#.", ".#.", "...", ".#."]
]

// un texte qui défile de droite à gauche, chaque lettre d'une couleur
fonction defiler_texte(msg, vitesse)
  local largeur = longueur(msg) * 4
  pour o de -L a largeur
    local img = image_vide()
    pour x de 1 a L
      local col = o + x
      si col >= 1 et col <= largeur alors
        local n = plancher((col - 1) / 4) + 1
        local cx = (col - 1) % 4 + 1
        local g = position(LETTRES, msg[n])
        si cx <= 3 et g > 0 alors
          local glyphe = POLICE[g]
          pour ligne de 1 a 5
            si glyphe[ligne][cx] = "#" alors pixel(img, x, ligne + 3, ARC[(n - 1) % 8 + 1])
          fin
        fin
      fin
    fin
    montrer(img)
    pause(vitesse)
  fin
fin

// ------------------------------ scène : le cœur ------------------------------
COEUR_PETIT = [
  "........................",
  "........................",
  "........................",
  "........rr....rr........",
  ".......rrrr..rrrr.......",
  ".......rrrrrrrrrr.......",
  "........rrrrrrrr........",
  ".........rrrrrr.........",
  "..........rrrr..........",
  "...........rr...........",
  "........................",
  "........................"
]
COEUR_GRAND = [
  "........................",
  "......mmmm....mmmm......",
  ".....mrrrrm..mrrrrm.....",
  "....mrrrrrrmmrrrrrrm....",
  "....mrrjjrrrrrrrrrrm....",
  "....mrrjrrrrrrrrrrrm....",
  ".....mrrrrrrrrrrrrm.....",
  "......mrrrrrrrrrrm......",
  ".......mrrrrrrrrm.......",
  "........mrrrrrrm........",
  ".........mrrrrm.........",
  "..........mmmm.........."
]

fonction scene_coeur()
  repeter 6 fois
    projeter(COEUR_PETIT, 0.45)
    projeter(COEUR_GRAND, 0.3)
  fin
fin

// ------------------------------ scène : la balle ------------------------------
fonction scene_balle()
  local x = 2
  local y = 2
  local vx = 0.55
  local vy = 0
  local trace = []
  repeter 70 fois
    vy += 0.35
    x += vx
    y += vy
    si y > H - 1 alors
      y = H - 1
      vy = -vy * 0.82
      si abs(vy) < 1 alors vy = -3.2         // un petit coup de pouce pour qu'elle rebondisse encore
    fin
    si x > L - 1 ou x < 1 alors
      vx = -vx
      x += vx
    fin
    ajouter(trace, [x, y])
    si longueur(trace) > 5 alors defiler(trace)
    local img = image_vide()
    pour i de 1 a L
      pixel(img, i, H, 1)                    // le sol
    fin
    pour chaque t dans trace
      pixel(img, t[1], t[2], 12)             // la traînée (jaune à pois)
    fin
    pixel(img, x, y, 13)
    pixel(img, x + 1, y, 13)
    pixel(img, x, y - 1, 14)
    pixel(img, x + 1, y - 1, 13)
    montrer(img)
    pause(0.17)
  fin
fin

// ------------------------------ scène : le plasma ------------------------------
fonction scene_plasma()
  pour f de 1 a 30
    local t = f * 0.35
    local img = image_vide()
    pour y de 1 a H
      pour x de 1 a L
        local v = sin(x / 3 + t) + sin(y / 2 - t * 0.7) + sin((x + y) / 4 + t * 0.5)
        img[(y - 1) * L + x] = ARC[plancher((v + 3) / 6 * 7.99) + 1]
      fin
    fin
    montrer(img)
    pause(0.33)
  fin
fin

// ------------------------------ scène : feux d'artifice ------------------------------
fonction scene_feux()
  local fusees = []                          // [x, y, vy, hauteur d'explosion, couleur]
  local etincelles = []                      // [x, y, vx, vy, couleur, vie]
  pour f de 1 a 75
    si f % 8 = 1 alors ajouter(fusees, [hasard(4, L - 3), H, -1.1, hasard(2, 5), ARC[hasard(1, 8)]])
    local img = image_vide()
    local restantes = []
    pour chaque r dans fusees
      r[2] += r[3]
      si r[2] <= r[4] alors
        pour k de 1 a 12
          local a = k * pi() / 6
          ajouter(etincelles, [r[1], r[2], cos(a) * 1.1, sin(a) * 0.8, r[5], hasard(5, 8)])
        fin
      sinon
        ajouter(restantes, r)
        pixel(img, r[1], r[2], 13)
        pixel(img, r[1], r[2] + 1, 12)
      fin
    fin
    fusees = restantes
    local vivantes = []
    pour chaque e dans etincelles
      e[1] += e[3]
      e[2] += e[4]
      e[4] += 0.12
      e[6] -= 1
      si e[6] > 0 alors
        ajouter(vivantes, e)
        local c = e[5]
        si e[6] <= 2 alors c = 1
        pixel(img, e[1], e[2], c)
      fin
    fin
    etincelles = vivantes
    montrer(img)
    pause(0.2)
  fin
fin

// ------------------------------ les animations ASCII ------------------------------
// Chaque animation est une liste d'images ; une image = 12 lignes de 24 caractères (palette en haut du script).

FUSEE = [
  [
    "............--....-.....",
    ".j................-.....",
    "..........j.............",
    "..-.............-.......",
    "...........r............",
    "...j.......r............",
    "..........-c--..........",
    "..........---...........",
    "..j.......---...........",
    ".-.....j..b-b...........",
    "..........b.b...........",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "............--....-.....",
    ".-................j.....",
    "..........-.............",
    "..j.............j.......",
    "...........r............",
    "...-.......r............",
    "..........-c--..........",
    "..........---...........",
    "..-.......---...........",
    ".-.....-..b-b...........",
    "..........b.b...........",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "............jj....j.....",
    ".-................-.....",
    "..........-.............",
    "..-.............-.......",
    "...........r............",
    "...-.......r............",
    "..........-c-j..........",
    "..........---...........",
    "..-.......---...........",
    ".j.....-..b-b...........",
    "..........b.b...........",
    "vvvvvvvvvvjojvvvvvvvvvvv"
  ],
  [
    "............--....-.....",
    ".j................-.....",
    "..........j.............",
    "..-.............-.......",
    "...........r............",
    "...j.......r............",
    "..........-c--..........",
    "..........---...........",
    "..j.......---...........",
    ".-.....j..b-b...........",
    "..........b-b...........",
    "vvvvvvvvvvojovvvvvvvvvvv"
  ],
  [
    "............--....-.....",
    ".-................j.....",
    "..........-.............",
    "..j........r....j.......",
    "...........r............",
    "...-......-c-...........",
    "..........----..........",
    "..........---...........",
    "..-.......b-b...........",
    ".-.....-..b.b...........",
    "..........---...........",
    "vvvvvvvvvvvovvvvvvvvvvvv"
  ],
  [
    "............jj....j.....",
    ".-................-.....",
    "..........-r............",
    "..-........r....-.......",
    "..........-c-...........",
    "...-......---...........",
    "..........---j..........",
    "..........b-b...........",
    "..-.......b.b...........",
    ".j.....-..ojo...........",
    ".........-----..........",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "............--....-.....",
    ".j.........r......-.....",
    "..........jr............",
    "..-.......-c-...-.......",
    "..........---...........",
    "...j......---...........",
    "..........b-b-..........",
    "..........b.b...........",
    "..j.......joj...........",
    ".-.....j...o............",
    "........-------.........",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "...........r--....-.....",
    ".-.........r......j.....",
    "..........-c-...........",
    "..j.......---...j.......",
    "..........---...........",
    "...-......b-b...........",
    "..........b.b-..........",
    "..........ojo...........",
    "..-........j............",
    ".-.....-................",
    ".......---------........",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "...........rjj....j.....",
    ".-........-c-.....-.....",
    "..........---...........",
    "..-.......---...-.......",
    "..........b-b...........",
    "...-......b.b...........",
    "..........jojj..........",
    "...........o............",
    "..-.....................",
    ".j.....-................",
    "......-----------.......",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "..........-c--....-.....",
    ".j........---.....-.....",
    "..........---...........",
    "..-.......b-b...-.......",
    "..........b.b...........",
    "...j......ojo...........",
    "...........j.-..........",
    "........................",
    "..j.....................",
    ".-.....j................",
    "......-----------.......",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "..........----....-.....",
    ".-........---.....j.....",
    "..........b-b...........",
    "..j.......b.b...j.......",
    "..........joj...........",
    "...-.......o............",
    ".............-..........",
    "........................",
    "..-.....................",
    ".-.....-................",
    "......-----------.......",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "..........---j....j.....",
    ".-........b-b.....-.....",
    "..........b.b...........",
    "..-.......ojo...-.......",
    "...........j............",
    "...-....................",
    ".............j..........",
    "........................",
    "..-.....................",
    ".j.....-................",
    "......-----------.......",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "..........b-b-....-.....",
    ".j........b.b.....-.....",
    "..........joj...........",
    "..-........o....-.......",
    "........................",
    "...j....................",
    ".............-..........",
    "........................",
    "..j.....................",
    ".-.....j................",
    "......-----------.......",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "..........b.b-....-.....",
    ".-........ojo.....j.....",
    "..........-j............",
    "..j.............j.......",
    "........................",
    "...-....................",
    ".............-..........",
    "........................",
    "..-.....................",
    ".-.....-................",
    "......-----------.......",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "..........jojj....j.....",
    ".-.........o......-.....",
    "..........-.............",
    "..-.............-.......",
    "........................",
    "...-....................",
    ".............j..........",
    "........................",
    "..-.....................",
    ".j.....-................",
    "......-----------.......",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ],
  [
    "...........j--....-.....",
    ".j................-.....",
    "..........j.............",
    "..-.............-.......",
    "........................",
    "...j....................",
    ".............-..........",
    "........................",
    "..j.....................",
    ".-.....j................",
    "......-----------.......",
    "vvvvvvvvvvvvvvvvvvvvvvvv"
  ]
]

AQUARIUM = [
  [
    "bbbbbbbbbbbbbbbbbbbbcbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbvbbbbbbbbbbvbbbb",
    "bbvbbbbvbbbbbbvcbbbbvbvb",
    "bbbvbbbvbbbbbvbbbbbbvbbv",
    "jbbcbbjbvjbbjvbjbbjvbjbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "obbbbbbbbbbbbbbbbbbbbbbb",
    ".obbbbbbbbbbbbbbbbbbbbbb",
    "obbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbvbbbbbbbcbbvbbrr",
    "bbvbbbbbvbbbbbvbbbbvbr.r",
    "bbvbcbbvbbbbbbvbbbbbvbrr",
    "jbbvbbjvbjbbjvbjbbjbvcbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "ooobbbbbbbbbbbbbbbbbbbbb",
    "oo.obbbbbbbbbbbbbbbbbbbb",
    "ooobbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbcbbbbbbbb",
    "bbbbbbbvbbbbbbbbbbbrrrbb",
    "bbbcbbbbvbbbbvbbbbr.rrrt",
    "bbvbbbbbvbbbbbvbbbbrcrvb",
    "jbvjbbjvbjbbjbvjbbjbvjvb",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbooobbbbbbbbbbbbbbbbbbb",
    "jooo.obbbbbbbbbbbbbbbbbb",
    "bbooobbbbbbbbbbbcbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbcbbvbbbbbbbbrrrbvbbb",
    "bbbvbbbvbbbbbvbr.rrrtcbv",
    "bbbvbbbbvbbbbvbbrrrvbbbv",
    "jbvjbbjbvjbbjbvjbbjvbjvb",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbooobbbbbbbbbbbbbbbbb",
    "bbjooo.obbbbbbbcbbbbbbbb",
    "bbbbooobbbbbbbbbbbbbbbbb",
    "bbbcbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbvbbbbrrrbbbvcbbb",
    "bbvbbbbvbbbbr.rrrtbbvbvb",
    "bbbvbbbvbbbbbrrrbbbbvbbv",
    "jbbvbbjbvjbbjvbjbbjvbjbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbooobbbbbbbcbbbbbbb",
    "bbbbjooo.obbbbbbbbbbbbbb",
    "bbbbcbooobbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbcbb",
    "bbbbbbbbvbrrrbbbbbbvbbbb",
    "bbvbbbbbvr.rrrtbbbbvbbvb",
    "bbvbbbbvbbrrrbvbbbbbvbvb",
    "jbbvbbjvbjbbjvbjbbjbvjbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbcbbbbbbbb",
    "bbbbbbbbooobbbbbbbbbbbbb",
    "bbbcbbjooo.obbbbbbbbbbbb",
    "bbbbbbbbooobbbbbbbbbcbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbrrrbbbbbbbbbbvbbb",
    "bbbvbbr.rrrtbvbbbbbvbbbv",
    "bbvbbbbrrrbbbbvbbbbvbbvb",
    "jbvjbbjvbjbbjbvjbbjbvjvb",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbcbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbcbbbbbooobbbbbbbbbbb",
    "bbbbbbbbjooo.obbbbbbbcbb",
    "bbbbbbbbbbooobbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbrrrvbbbbbbbbbbbbvbbb",
    "bbbr.rrrtbbbbvbbbbbbvbbv",
    "bbbvrrrbvbbbbvbbbbbvbbbv",
    "jbvjbbjbvjbbjbvjbbjvbjvb",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbcbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbcbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbooobbbbbcbbb",
    "bbbbbbbbbbjooo.obbbbbbbb",
    "bbbbbbbbbbbbooobbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "brrrbbbbvbbbbbbbbbbvbbbb",
    "r.rrrtbvbbbbbbvbbbbbvbvb",
    "brrrbbbvbbbbbvbbbbbbvbbv",
    "jbbvbbjbvjbbjvbjbbjvbjbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbcbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbcbb",
    "bbbbbbbbbbbbbbooobbbbbbb",
    "bbbbbbbbbbbbjooo.obbbbbb",
    "bbbbbbbbbbbbbbooobbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "rbbbbbbbvbbbbbbbbbbvbbbb",
    "rrtbbbbbvbbbbbvbbbbvbbvb",
    "rbvbbbbvbbbbbbvbbbbbvbvb",
    "jbbvbbjvbjbbjvbjcbjbvjbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbcbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbcbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbooobbbbb",
    "bbbbbbbbbbbbbbjooo.obbbb",
    "bbbbbbbbbbbbbbbbooobbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbvbbbbbbbbbbbbvbbb",
    "bbbvbbbbvbbbbvbbbbbvbbbv",
    "bbvbbbbbvbbbbbvcbbbvbbvb",
    "jbvjbbjvbjbbjbvjbbjbvjvb",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbcbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbooobbb",
    "bbbbbbbbbbbbbbbbjooo.obb",
    "bbbbbbbbbbbbbbbbbbooobbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbvbbbbbbbbbbbbvbrr",
    "bbbvbbbvbbbbbvbbcbbbvr.r",
    "bbbvbbbbvbbbbvbbbbbvbbrr",
    "jbvjcbjbvjbbjbvjbbjvbjvb",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbooob",
    "bbbbbbbbbbbbbbbbbbjooo.o",
    "bbbbbbbbbbbbbbbbbbbbooob",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbvbbbbbbcbbbrrrbb",
    "bbvbbbbvbbbbbbvbbbr.rrrt",
    "bbbcbbbvbbbbbvbbbbbrrrbv",
    "jbbvbbjbvjbbjvbjbbjvcjbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbboo",
    "bbbbbbbbbbbbbbbbbbbbjooo",
    "bbbbbbbbbbbbbbbbbbbbbboo",
    "bbbbbbbbbbbbbbbbcbbbbbbb",
    "bbbbbbbbvbbbbbbbrrrvbbbb",
    "bbvbcbbbvbbbbbvr.rrrtbvb",
    "bbvbbbbvbbbbbbvbrrrbvcvb",
    "jbbvbbjvbjbbjvbjbbjbvjbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbjo",
    "bbbbbbbbbbbbbbbcbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbcbbbvbbbbbrrrbbbbvbbb",
    "bbbvbbbbvbbbr.rrrtbvcbbv",
    "bbvbbbbbvbbbbrrrbbbvbbvb",
    "jbvjbbjvbjbbjbvjbbjbvjvb",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbcbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbcbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbvbbrrrbbbbbbbvcbb",
    "bbbvbbbvbr.rrrtbbbbbvbbv",
    "bbbvbbbbvbrrrvbbbbbvbbbv",
    "jbvjbbjbvjbbjbvjbbjvbjvb",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbcbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbcbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbcbbb",
    "bbbbbbbrrrbbbbbbbbbvbbbb",
    "bbvbbbr.rrrtbbvbbbbbvbvb",
    "bbbvbbbrrrbbbvbbbbbbvbbv",
    "jbbvbbjbvjbbjvbjbbjvbjbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ],
  [
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbcbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbcbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbcbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbrrrbvbbbbbbbbbbvbbbb",
    "bbvr.rrrtbbbbbvbbbbvbbvb",
    "bbvbrrrvbbbbbbvbbbbbvbvb",
    "jbbvbbjvbjbbjvbjbbjbvjbv",
    "jjjjjjjjjjjjjjjjjjjjjjjj"
  ]
]

NEIGE = [
  [
    "......c...........c.....",
    ".....c.....c.....c......",
    ".....bbb.....-..........",
    ".c..bbbbbc..........-...",
    "....c---..........c.....",
    "....-.-.-....c-.........",
    "..o.--o--.o........c....",
    ".....---................",
    ".-..-----............-..",
    ".c----.---....-...-.....",
    "....-----........-......",
    "------------------------"
  ],
  [
    ".................-......",
    ".....c...........c......",
    ".....bbb...c.....c......",
    "....bbbbb....-..........",
    ".c...---.c..........-...",
    "....-.-.-..........c....",
    "....--o--.o..c-.........",
    "..o..---..........c.....",
    "....-----...............",
    ".-.---.---...........-..",
    ".c-.-----.....-...-.....",
    "------------------------"
  ],
  [
    ".c-...........-...-.....",
    ".................-......",
    ".....bbb.........c......",
    "....bbbbb..c.....c......",
    ".....---......-.........",
    ".c..-.-.-c..........-...",
    "..o.--o--.o.......c.....",
    ".....---.....c-.........",
    "....-----.........c.....",
    "...-------..............",
    "..-.-----.............-.",
    "------------------------"
  ],
  [
    ".-...................-..",
    ".c-...........-...-.....",
    ".....bbb.........-......",
    "....bbbbb.........c.....",
    ".....---...c.....c......",
    "....-.-.-....-..........",
    ".c..--o--co.........-...",
    "..o.c---..........c.....",
    "....-----....c-.........",
    "...---.---.........c....",
    "....-----...............",
    "------------------------"
  ],
  [
    "......-.................",
    ".-...................-..",
    "..c-.bbb.......-...-....",
    "....bbbbb........-......",
    ".....---.........c......",
    "....-.-.-..c.....c......",
    "..o.--o--.o..-..........",
    ".c...---.c..........-...",
    "....-----..........c....",
    "...---.---...c-.........",
    "....-----.........c.....",
    "------------------------"
  ],
  [
    "..................c.....",
    ".......-................",
    ".-...bbb.............-..",
    ".c-.bbbbb.....-...-.....",
    ".....---.........-......",
    "....-.-.-........c......",
    "....--o--.oc.....c......",
    "..o..---......-.........",
    ".c..-----c..........-...",
    "...---.---........c.....",
    "....-----....c-.........",
    "------------------------"
  ],
  [
    "..............c-........",
    "..................c.....",
    ".....bbb................",
    ".-..bbbbb............-..",
    ".c-..---......-...-.....",
    "....-.-.-........-......",
    "..o.--o--.o.......c.....",
    ".....---...c.....c......",
    "....-----....-..........",
    ".c.---.---..........-...",
    "....-----.........c.....",
    "------------------------"
  ],
  [
    "....c.............c.....",
    ".............c-.........",
    ".....bbb..........c.....",
    "....bbbbb...............",
    ".-...---.............-..",
    "..c--.-.-......-...-....",
    "....--o--.o......-......",
    "..o..---.........c......",
    "....-----..c.....c......",
    "...---.---...-..........",
    ".c..-----c..........-...",
    "------------------------"
  ],
  [
    ".c.......c..........-...",
    "....c.............c.....",
    ".....bbb.....c-.........",
    "....bbbbb.........c.....",
    ".....---................",
    ".-..-.-.-............-..",
    ".co.--o--.o...-...-.....",
    ".....---.........-......",
    "....-----........c......",
    "...---.---.c.....c......",
    "....-----.....-.........",
    "------------------------"
  ],
  [
    ".............-..........",
    ".c.......c..........-...",
    "....cbbb..........c.....",
    "....bbbbb.....c-........",
    ".....---..........c.....",
    "....-.-.-...............",
    ".-..--o--.o..........-..",
    ".co..---......-...-.....",
    "....-----........-......",
    "...---c---........c.....",
    "....-----..c.....c......",
    "------------------------"
  ],
  [
    ".....c.....c.....c......",
    ".............-..........",
    "..c..bbb..c..........-..",
    "....bbbbb.........c.....",
    ".....---.....c-.........",
    "....-.-.-.........c.....",
    "..o.--o--.o.............",
    ".-...---.............-..",
    "..c------......-...-....",
    "...---.---.......-......",
    "....-----........c......",
    "------------------------"
  ],
  [
    ".....c...........c......",
    "......c.....c.....c.....",
    ".....bbb.....-..........",
    ".c..bbbbbc..........-...",
    "....c---..........c.....",
    "....-.-.-....c-.........",
    "....--o--.o.......c.....",
    "..o..---................",
    ".-..-----............-..",
    ".c----.---....-...-.....",
    "....-----........-......",
    "------------------------"
  ]
]

VILLE = [
  [
    "-...................jj..",
    ".cj................jj...",
    "...........-----....jj..",
    "....----...-.-j-........",
    "....-.--...-----....----",
    "....----...-j-.------j--",
    "-----j--...------j------",
    "-.----------.-j------j--",
    "-----.---j-------j------",
    "-j----------j-.------j--",
    "-----j---j-------j------",
    "------------------------"
  ],
  [
    "....................jj..",
    "..-cj..............jj...",
    "...........-----....jj..",
    "....----...-.-j-........",
    "....-.--...-----....----",
    "....----...-j-.------j--",
    "-----j--...------j------",
    "-.----------.-j------j--",
    "-----.---j-------j------",
    "-j----------j-.------j--",
    "-----j---j-------j------",
    "------------------------"
  ],
  [
    "....................jj..",
    "....-cj............jj...",
    "...........-----....jj..",
    "....----...-j-j-........",
    "....-j--...-----....----",
    "....----...-j-j------.--",
    "-----j--...------j------",
    "-j----------j-j------j--",
    "-----j---j-------.------",
    "-j----------j-j------.--",
    "-----j---.-------j------",
    "------------------------"
  ],
  [
    "....................jj..",
    "......-............jj...",
    ".......cj..-----....jj..",
    "....----...-j-j-........",
    "....-j--...-----....----",
    "....----...-j-j------.--",
    "-----j--...------j------",
    "-j----------j-j------j--",
    "-----j---j-------.------",
    "-j----------j-j------.--",
    "-----j---.-------j------",
    "------------------------"
  ],
  [
    "....................jj..",
    "...................jj...",
    "........-cj-----....jj..",
    "....----...-j-.-........",
    "....-j--...-----....----",
    "....----...-.-j------j--",
    "-----.--...------j------",
    "-j----------j-.------j--",
    "-----j---j-------j------",
    "-.----------.-j------j--",
    "-----.---j-------j------",
    "------------------------"
  ],
  [
    "....................jj..",
    "...................jj...",
    "..........-cj---....jj..",
    "....----...-j-.-........",
    "....-j--...-----....----",
    "....----...-.-j------j--",
    "-----.--...------j------",
    "-j----------j-.------j--",
    "-----j---j-------j------",
    "-.----------.-j------j--",
    "-----.---j-------j------",
    "------------------------"
  ],
  [
    "....................jj..",
    "...................jj...",
    "...........-----....jj..",
    "....----...-jcj-........",
    "....-j--...-----....----",
    "....----...-j-j------j--",
    "-----j--...------.------",
    "-j----------j-j------.--",
    "-----j---.-------j------",
    "-j----------j-j------j--",
    "-----j---j-------.------",
    "------------------------"
  ],
  [
    "....................jj..",
    "...................jj...",
    "...........-----....jj..",
    "....----...-j--cj.......",
    "....-j--...-----....----",
    "....----...-j-j------j--",
    "-----j--...------.------",
    "-j----------j-j------.--",
    "-----j---.-------j------",
    "-j----------j-j------j--",
    "-----j---j-------.------",
    "------------------------"
  ],
  [
    "....................jj..",
    "...................jj...",
    "...........-----....jj..",
    "....----...-.-j-........",
    "....-.--...-----....----",
    "....----...-j-.------j--",
    "-----j--...------j------",
    "-.----------.-j------j--",
    "-----.---j-------j------",
    "-j----------j-.------j--",
    "-----j---j-------j------",
    "------------------------"
  ],
  [
    "....................jj..",
    "...................jj...",
    "...........-----....jj..",
    "....----...-.-j-........",
    "....-.--...-----....----",
    "....----...-j-.------j--",
    "-----j--...------j------",
    "-.----------.-j------j--",
    "-----.---j-------j------",
    "-j----------j-.------j--",
    "-----j---j-------j------",
    "------------------------"
  ],
  [
    "....................jj..",
    "...................jj...",
    "...........-----....jj..",
    "....----...-j-j-........",
    "....-j--...-----....----",
    "....----...-j-j------.--",
    "-----j--...------j------",
    "-j----------j-j------j--",
    "-----j---j-------.------",
    "-j----------j-j------.--",
    "-----j---.-------j------",
    "------------------------"
  ],
  [
    "....................jj..",
    "...................jj...",
    "...........-----....jj..",
    "....----...-j-j-........",
    "....-j--...-----....----",
    "....----...-j-j------.--",
    "-----j--...------j------",
    "-j----------j-j------j--",
    "-----j---j-------.------",
    "-j----------j-j------.--",
    "-----j---.-------j------",
    "------------------------"
  ]
]

CANARD = [
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "bcbbbbcbbbbcbbbbcbbbbcbb",
    "cbbbbcbbbbcbbbbcbbbbcbbb",
    "bbbbcbbbbcbbbbcbbbbcbbbb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "jccccccccccccccccccccccc",
    "jocccccccccccccccccccccc",
    "jccccccccccccccccccccccc",
    "jjcccccccccccccccccccccc",
    "cobbbcbbbbcbbbbcbbbbcbbb",
    "bbbbcbbbbcbbbbcbbbbcbbbb",
    "bbbcbbbbcbbbbcbbbbcbbbbc"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cjjccccccccccccccccccccc",
    "j.jocccccccccccccccccccc",
    "jjjccccccccccccccccccccc",
    "jjjjcccccccccccccccccccc",
    "boobcbbbbcbbbbcbbbbcbbbb",
    "bbbcbbbbcbbbbcbbbbcbbbbc",
    "bbcbbbbcbbbbcbbbbcbbbbcb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccjjccccccccccccccccccc",
    "ccj.jocccccccccccccccccc",
    "cjjjjccccccccccccccccccc",
    "ccjjjjcccccccccccccccccc",
    "bbocbobbcbbbbcbbbbcbbbbc",
    "bbcbbbbcbbbbcbbbbcbbbbcb",
    "bcbbbbcbbbbcbbbbcbbbbcbb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccjjccccccccccccccccc",
    "ccccj.jocccccccccccccccc",
    "cccjjjjccccccccccccccccc",
    "ccccjjjjcccccccccccccccc",
    "bbcbboocbbbbcbbbbcbbbbcb",
    "bcbbbbcbbbbcbbbbcbbbbcbb",
    "cbbbbcbbbbcbbbbcbbbbcbbb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccjjccccccccccccccc",
    "ccccccj.jocccccccccccccc",
    "cccccjjjjccccccccccccccc",
    "ccccccjjjjcccccccccccccc",
    "bcbbbbobbobcbbbbcbbbbcbb",
    "cbbbbcbbbbcbbbbcbbbbcbbb",
    "bbbbcbbbbcbbbbcbbbbcbbbb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccjjccccccccccccc",
    "ccccccccj.jocccccccccccc",
    "cccccccjjjjccccccccccccc",
    "ccccccccjjjjcccccccccccc",
    "cbbbbcbbboobbbbcbbbbcbbb",
    "bbbbcbbbbcbbbbcbbbbcbbbb",
    "bbbcbbbbcbbbbcbbbbcbbbbc"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccjjccccccccccc",
    "ccccccccccj.jocccccccccc",
    "cccccccccjjjjccccccccccc",
    "ccccccccccjjjjcccccccccc",
    "bbbbcbbbbcobbocbbbbcbbbb",
    "bbbcbbbbcbbbbcbbbbcbbbbc",
    "bbcbbbbcbbbbcbbbbcbbbbcb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccjjccccccccc",
    "ccccccccccccj.jocccccccc",
    "cccccccccccjjjjccccccccc",
    "ccccccccccccjjjjcccccccc",
    "bbbcbbbbcbbbboobbbcbbbbc",
    "bbcbbbbcbbbbcbbbbcbbbbcb",
    "bcbbbbcbbbbcbbbbcbbbbcbb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccjjccccccc",
    "ccccccccccccccj.jocccccc",
    "cccccccccccccjjjjccccccc",
    "ccccccccccccccjjjjcccccc",
    "bbcbbbbcbbbbcbobbobbbbcb",
    "bcbbbbcbbbbcbbbbcbbbbcbb",
    "cbbbbcbbbbcbbbbcbbbbcbbb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccjjccccc",
    "ccccccccccccccccj.jocccc",
    "cccccccccccccccjjjjccccc",
    "ccccccccccccccccjjjjcccc",
    "bcbbbbcbbbbcbbbbcoobbcbb",
    "cbbbbcbbbbcbbbbcbbbbcbbb",
    "bbbbcbbbbcbbbbcbbbbcbbbb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccjjccc",
    "ccccccccccccccccccj.jocc",
    "cccccccccccccccccjjjjccc",
    "ccccccccccccccccccjjjjcc",
    "cbbbbcbbbbcbbbbcbbobcobb",
    "bbbbcbbbbcbbbbcbbbbcbbbb",
    "bbbcbbbbcbbbbcbbbbcbbbbc"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccjjc",
    "ccccccccccccccccccccj.jo",
    "cccccccccccccccccccjjjjc",
    "ccccccccccccccccccccjjjj",
    "bbbbcbbbbcbbbbcbbbbcboob",
    "bbbcbbbbcbbbbcbbbbcbbbbc",
    "bbcbbbbcbbbbcbbbbcbbbbcb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccj",
    "ccccccccccccccccccccccj.",
    "cccccccccccccccccccccjjj",
    "ccccccccccccccccccccccjj",
    "bbbcbbbbcbbbbcbbbbcbbboc",
    "bbcbbbbcbbbbcbbbbcbbbbcb",
    "bcbbbbcbbbbcbbbbcbbbbcbb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccj",
    "cccccccccccccccccccccccc",
    "bbcbbbbcbbbbcbbbbcbbbbcb",
    "bcbbbbcbbbbcbbbbcbbbbcbb",
    "cbbbbcbbbbcbbbbcbbbbcbbb"
  ],
  [
    "cccccccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "ccjjcccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "cccccccccccccccccccccccc",
    "bcbbbbcbbbbcbbbbcbbbbcbb",
    "cbbbbcbbbbcbbbbcbbbbcbbb",
    "bbbbcbbbbcbbbbcbbbbcbbbb"
  ]
]

ALIEN = [
  [
    "............-.....-.....",
    ".-......................",
    "..........-......mm.....",
    "........v..vv..v-mm.....",
    ".........v.vv.v.........",
    "...-.....vvvvvv.........",
    "........vv.vv.vv........",
    "........vvvvvvvv........",
    "..-......vv..vv.........",
    ".........v....v.........",
    "........................",
    "........................"
  ],
  [
    "............-.....-.....",
    ".-......................",
    "..........-......mm.....",
    "................-mm.....",
    "...........vv...........",
    "...-....v..vv..v........",
    "........vvvvvvvv........",
    "........vv.vv.vv........",
    "..-......vvvvvv.........",
    ".........vv..vv.........",
    "........v......v........",
    "........................"
  ],
  [
    "............-.....-.....",
    ".-......................",
    "..........-.............",
    "........v..vv..v-.......",
    ".........v.vv.v.........",
    "...-.....vvvvvv.........",
    "........vv.vv.vv........",
    "........vvvvvvvv........",
    "..-......vv..vv.........",
    ".........v....v.........",
    "........................",
    "........................"
  ],
  [
    "............-.....-.....",
    ".-......................",
    "..........-.............",
    "................-.......",
    "...........vv...........",
    "...-....v..vv..v........",
    "........vvvvvvvv........",
    "........vv.vv.vv........",
    "..-......vvvvvv.........",
    ".........vv..vv.........",
    "........v......v........",
    "........................"
  ],
  [
    "............-.....-.....",
    ".-......................",
    "..........-......mm.....",
    "........v..vv..v-mm.....",
    ".........v.vv.v.........",
    "...-.....vvvvvv.........",
    "........vv.vv.vv........",
    "........vvvvvvvv........",
    "..-......vv..vv.........",
    ".........v....v.........",
    "........................",
    "........................"
  ],
  [
    "............-.....-.....",
    ".-......................",
    "..........-......mm.....",
    "................-mm.....",
    "...........vv...........",
    "...-....v..vv..v........",
    "........vvvvvvvv........",
    "........vv.vv.vv........",
    "..-......vvvvvv.........",
    ".........vv..vv.........",
    "........v......v........",
    "........................"
  ],
  [
    "............-.....-.....",
    ".-......................",
    "..........-.............",
    "........v..vv..v-.......",
    ".........v.vv.v.........",
    "...-.....vvvvvv.........",
    "........vv.vv.vv........",
    "........vvvvvvvv........",
    "..-......vv..vv.........",
    ".........v....v.........",
    "........................",
    "........................"
  ],
  [
    "............-.....-.....",
    ".-......................",
    "..........-.............",
    "................-.......",
    "...........vv...........",
    "...-....v..vv..v........",
    "........vvvvvvvv........",
    "........vv.vv.vv........",
    "..-......vvvvvv.........",
    ".........vv..vv.........",
    "........v......v........",
    "........................"
  ]
]

SMILEY = [
  [
    "...........jj...........",
    "........jjjjjjjj........",
    "......jjjjjjjjjjjj......",
    ".....jjj..jjjj..jjj.....",
    ".....jjj..jjjj..jjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jj..jjjjjj..jj.....",
    ".....jjj........jjj.....",
    "......jjjjjjjjjjjj......",
    "........jjjjjjjj........",
    "...........jj..........."
  ],
  [
    "...........jj...........",
    "........jjjjjjjj........",
    "......jjjjjjjjjjjj......",
    ".....jjj..jjjjjjjjj.....",
    ".....jjj..jjjjjjjjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jj..jjjjjj..jj.....",
    ".....jjj........jjj.....",
    "......jjjjjjjjjjjj......",
    "........jjjjjjjj........",
    "...........jj..........."
  ],
  [
    "...........jj...........",
    "........jjjjjjjj........",
    "......jjjjjjjjjjjj......",
    ".....jjj..jjjj..jjj.....",
    ".....jjj..jjjj..jjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jj..jjjjjj..jj.....",
    ".....jjj........jjj.....",
    "......jjjjjjjjjjjj......",
    "........jjjjjjjj........",
    "...........jj..........."
  ],
  [
    "...........jj...........",
    "........jjjjjjjj........",
    "......jjjjjjjjjjjj......",
    ".....jjjjjjjjjjjjjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jj..jjjjjj..jj.....",
    ".....jjj........jjj.....",
    "......jjjjjjjjjjjj......",
    "........jjjjjjjj........",
    "...........jj..........."
  ],
  [
    "...........jj...........",
    "........jjjjjjjj........",
    "......jjjjjjjjjjjj......",
    ".....jjj..jjjj..jjj.....",
    ".....jjj..jjjj..jjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jjjjjjjjjjjjjj.....",
    ".....jjjjrrrrrrjjjj.....",
    ".....jjjjjrrrrjjjjj.....",
    "......jjjjjjjjjjjj......",
    "........jjjjjjjj........",
    "...........jj..........."
  ]
]

DECOMPTE = [
  [
    "........................",
    "........................",
    "........................",
    ".........rrrrrr.........",
    "..............r.........",
    "...........rrrr.........",
    "..............r.........",
    "..............r.........",
    ".........rrrrrr.........",
    "........................",
    "........................",
    "........................"
  ],
  [
    "........................",
    "........................",
    "........................",
    ".........oooooo.........",
    "..............o.........",
    ".........oooooo.........",
    ".........o..............",
    ".........o..............",
    ".........oooooo.........",
    "........................",
    "........................",
    "........................"
  ],
  [
    "........................",
    "........................",
    "........................",
    "...........jj...........",
    "..........jjj...........",
    "...........jj...........",
    "...........jj...........",
    "...........jj...........",
    ".........jjjjjj.........",
    "........................",
    "........................",
    "........................"
  ],
  [
    "........................",
    "........................",
    "........................",
    "....vvvvvv...vvvvvv.....",
    "....v........v....v.....",
    "....v.vvvv...v....v.....",
    "....v....v...v....v.....",
    "....v....v...v....v.....",
    "....vvvvvv...vvvvvv.....",
    "........................",
    "........................",
    "........................"
  ]
]


// passe une animation : chaque image reste « duree » secondes ; « tours » fois de suite
fonction film(images, duree, tours)
  repeter tours fois
    pour chaque img dans images
      si relancer alors retour rien
      projeter(img, duree)
    fin
  fin
fin

// ------------------------------ ton film ------------------------------
// Ajoute des images ici (12 lignes de 24 caractères chacune), elles passent à la fin de la séance.
MON_FILM = [
  [
    "........................",
    "........................",
    "...jjj..................",
    "..jjjjj.................",
    "...jjj..................",
    "........................",
    "........................",
    "........................",
    "vvvvvvvvvvvvvvvvvvvvvvvv",
    "vvvvvvvvvvvvvvvvvvvvvvvv",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb"
  ],
  [
    "........................",
    "........................",
    "........jjj.............",
    ".......jjjjj............",
    "........jjj.............",
    "........................",
    "........................",
    "........................",
    "vvvvvvvvvvvvvvvvvvvvvvvv",
    "vvvvvvvvvvvvvvvvvvvvvvvv",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb"
  ],
  [
    "........................",
    "........................",
    ".............jjj........",
    "............jjjjj.......",
    ".............jjj........",
    "........................",
    "........................",
    "........................",
    "vvvvvvvvvvvvvvvvvvvvvvvv",
    "vvvvvvvvvvvvvvvvvvvvvvvv",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb"
  ],
  [
    "........................",
    "........................",
    "........................",
    "........................",
    "...................ooo..",
    "..................ooooo.",
    "...................ooo..",
    "........................",
    "oooooooooooooooooooooooo",
    "vvvvvvvvvvvvvvvvvvvvvvvv",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbbbbbb"
  ]
]

// ------------------------------ la séance ------------------------------
// la séance : chaque scène avec son titre dans le bandeau ; « !film » la relance depuis le début
SCENES = ["le cœur", "compte à rebours", "la fusée", "la balle", "l'aquarium", "le plasma", "le canard",
          "la ville la nuit", "le bonhomme de neige", "l'alien", "le smiley", "feux d'artifice", "ton film"]

fonction jouer_scene(n)
  si n = 1 alors scene_coeur()
  si n = 2 alors film(DECOMPTE, 0.8, 1)
  si n = 3 alors film(FUSEE, 0.25, 1)
  si n = 4 alors scene_balle()
  si n = 5 alors film(AQUARIUM, 0.25, 2)
  si n = 6 alors scene_plasma()
  si n = 7 alors film(CANARD, 0.25, 1)
  si n = 8 alors film(VILLE, 0.4, 2)
  si n = 9 alors film(NEIGE, 0.3, 2)
  si n = 10 alors film(ALIEN, 0.35, 3)
  si n = 11 alors film(SMILEY, 0.6, 2)
  si n = 12 alors scene_feux()
  si n = 13 alors film(MON_FILM, 0.8, 1)
fin

fonction seance()
  hud "CINÉMA ASCII   ·   Générique"
  defiler_texte("BIENVENUE AU CINEMA ASCII !", 0.14)
  pour n de 1 a longueur(SCENES)
    si relancer alors retour rien
    hud "CINÉMA ASCII   ·   Scène {n}/{longueur(SCENES)} : {SCENES[n]}"
    jouer_scene(n)
  fin
  si relancer alors retour rien
  hud "CINÉMA ASCII   ·   Fin"
  defiler_texte("FIN", 0.14)
fin

au demarrage
  ecran = remplir(zone(X0, Y0, X0 + L - 1, Y0 + H - 1), "bb_patch1", 0)
  vu = []
  repeter L * H fois
    ajouter(vu, -1)
  fin
  tant que vrai
    si longueur(joueurs) = 0 alors
      hud rien
      attendre 2
    sinon
      relancer = faux
      seance()
      attendre 1
    fin
  fin
fin

quand dit "!film"
  relancer = vrai
  annoncer "{moi.nom} relance la séance !"
fin

quand entre
  dire "Bienvenue au Cinéma ASCII ! Regarde l'écran de dalles. « !film » pour relancer la séance."
fin

// ------------------------------ tests ------------------------------
test "l'écran se construit"
  ecran = remplir(zone(X0, Y0, X0 + L - 1, Y0 + H - 1), "bb_patch1", 0)
  verifier longueur(ecran) = 288, "24 x 12 dalles"
  verifier ecran[1].x = X0 et ecran[1].y = Y0 et ecran[288].x = X0 + 23 et ecran[288].y = Y0 + 11, "rangée par rangée"
fin

test "toutes les images font 24 x 12"
  local ok = vrai
  pour chaque img dans [COEUR_PETIT, COEUR_GRAND] + MON_FILM + FUSEE + AQUARIUM + NEIGE + VILLE + CANARD + ALIEN + SMILEY + DECOMPTE
    si longueur(img) != H alors ok = faux
    pour chaque ligne dans img
      si longueur(ligne) != L alors ok = faux
    fin
  fin
  verifier ok, "chaque image a 12 lignes de 24 caractères"
  verifier longueur(FUSEE) + longueur(AQUARIUM) + longueur(NEIGE) + longueur(VILLE) + longueur(CANARD) + longueur(ALIEN) + longueur(SMILEY) + longueur(DECOMPTE) = 91, "91 images d'animation"
fin

test "la séance passe en entier"
  MODE_TEST = vrai
  ecran = remplir(zone(X0, Y0, X0 + L - 1, Y0 + H - 1), "bb_patch1", 0)
  vu = []
  repeter L * H fois
    ajouter(vu, -1)
  fin
  seance()
  verifier ecran[1].etat != rien, "les dalles ont été coloriées"
  verifier vrai, "les {longueur(SCENES)} scènes sont passées sans erreur"
fin
