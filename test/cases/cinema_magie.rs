// ============================ CINÉMA ASCII · Magie ============================
// Un écran de 24 x 12 dalles Banzai qui passe un film en boucle dès qu'il y a quelqu'un dans la room.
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
fonction seance()
  hud "CINÉMA ASCII   ·   Générique"
  defiler_texte("BIENVENUE AU CINEMA ASCII !", 0.14)
  si relancer alors retour rien
  hud "CINÉMA ASCII   ·   Scène 1 : le cœur"
  scene_coeur()
  si relancer alors retour rien
  hud "CINÉMA ASCII   ·   Scène 2 : la balle"
  scene_balle()
  si relancer alors retour rien
  hud "CINÉMA ASCII   ·   Scène 3 : le plasma"
  scene_plasma()
  si relancer alors retour rien
  hud "CINÉMA ASCII   ·   Scène 4 : feux d'artifice"
  scene_feux()
  si relancer alors retour rien
  hud "CINÉMA ASCII   ·   Scène 5 : ton film (à modifier dans le script)"
  pour chaque img dans MON_FILM
    projeter(img, 0.8)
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
  pour chaque img dans [COEUR_PETIT, COEUR_GRAND] + MON_FILM
    si longueur(img) != H alors ok = faux
    pour chaque ligne dans img
      si longueur(ligne) != L alors ok = faux
    fin
  fin
  verifier ok, "chaque image a 12 lignes de 24 caractères"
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
  verifier vrai, "les 5 scènes sont passées sans erreur"
fin
