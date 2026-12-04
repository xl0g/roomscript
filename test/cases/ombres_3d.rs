// ================================ OMBRES 3D ================================
// Un jeu de tir à la première personne en vraie 3D (raycaster) sur un écran de 560 dalles Banzai.
// Des Ombres hantent le donjon : trouve la clé, ouvre la porte violette et atteins la sortie verte. 2 niveaux.
// Même map que le labyrinthe 3D (maps/labyrinthe_3d.txt) : l'écran est posé en damier tourné pour apparaître droit.
//
//   Dalle « ▶ Ombres » dans le hall : jouer.
//   ↑ avancer · ↓ reculer · ← → tourner · Espace : tirer (vise le centre de l'écran, le petit point jaune)
//   (clique dans la room avant : si le champ du chat contient du texte, les touches vont au chat)
//   !reset dans le chat : abandonner
//
// Sur l'écran : murs jaunes / bleus, porte violette, sortie verte ; Ombres magenta aux yeux jaunes ;
// soin vert, munitions orange, clé jaune. La mini-carte montre tout ça vu de dessus (toi en cyan).

// ---------- L'écran (identique au labyrinthe 3D) ----------
U = 40
V = 28
OX = 12
OY = 11
MINI_X = 38
MINI_Y = 25
PLACE_JOUER = case(41, 18)
CHAMP = 0.66
PAS = 0.5
ROTATION = pi() / 8

// ---------- Règles ----------
PV_JOUEUR = 100
MUNITIONS_DEPART = 12
PV_OMBRE = 3
DEGATS_OMBRE = 8
VITESSE_OMBRE = 0.3             // cases par tour d'IA
TOUR_IA = 0.4                   // secondes entre deux tours des Ombres
VUE_OMBRE = 8                   // distance à laquelle une Ombre te repère
SOIN = 25
BOITE_MUNITIONS = 8

// # mur · D porte (s'ouvre avec la clé) · E sortie · S départ · K clé · H soin · A munitions · M Ombre
NIVEAUX = [
  ["################",
   "#S...#....A....#",
   "#.##.#.####.##.#",
   "#.#..M....#..#.#",
   "#.#.####.##.#..#",
   "#...#H...#..#.##",
   "###.#.####.##..#",
   "#K..#....M#....#",
   "#.###.###.#.##.#",
   "#...#...#...#..#",
   "###.###.#####.##",
   "#M....#....A#..#",
   "#.###.#.#####D##",
   "#...#...#.H.#..#",
   "#.#.#.###.###.E#",
   "################"],
  ["################",
   "#S..#.....M...A#",
   "#.#.#.#####.##.#",
   "#.#...#...#..#.#",
   "#.#####.#.##.#.#",
   "#..M#...#H.#...#",
   "##..#.###.##.###",
   "#H..#.#K#..#...#",
   "#.###.#.#.##.#.#",
   "#...M.#...#..#.#",
   "#.#####.###.##.#",
   "#...A.#.#M..#..#",
   "##############D#",
   "#E..M.....A....#",
   "#..............#",
   "################"]]

// ---------- Couleurs (dalles Banzai) ----------
C_PLAFOND = 0
C_SOL = 1
C_VISEUR = 12
MUR_X = [13, 14, 12, 3]
MUR_Y = [10, 11, 9, 3]
MUR_PORTE = [5, 5, 3, 3]
MUR_SORTIE = [8, 7, 6, 6]
C_OMBRE = 4
C_YEUX = 13
C_TOUCHEE = 13
C_OBJET = [8, 14, 13]           // soin, munitions, clé
M_MUR = 1
M_VIDE = 0
M_PORTE = 5
M_SORTIE = 7
M_OMBRE = 4
M_JOUEUR = 10
M_REGARD = 12

// ---------- État ----------
pix_f = []
pix_k = []
pix_v = []
pix_vu = []
mini = []
mini_vu = []
t_jouer = rien
grille = []                     // la carte du niveau : grille[y + 1][x + 1]
ombres = []                     // [x, y, pv, clignote]
objets = []                     // [x, y, type] : "H" soin, "A" munitions, "K" clé
col_haut = []
col_bas = []
col_coul = []
zbuf = []
sprites = []                    // ce qui est visible : [k1, k2, v1, v2, profondeur, genre, indice]
px = 1.5
py = 1.5
ang = 0
pv = PV_JOUEUR
munitions = MUNITIONS_DEPART
cle = faux
niveau = 1
tues = 0
en_jeu = faux
joueur = rien
touches = []
debut = 0
prochain_ia = 0
message_hud = ""
record = 0
record_nom = "personne"

// ============================== le niveau ==============================
fonction charger(n)
  grille = []
  ombres = []
  objets = []
  cle = faux
  local carte = NIVEAUX[n]
  pour y de 0 a 15
    local ligne = []
    pour x de 0 a 15
      local c = carte[y + 1][x + 1]
      si c = "S" alors
        px = x + 0.5
        py = y + 0.5
        c = "."
      sinon si c = "M" alors
        ajouter(ombres, [x + 0.5, y + 0.5, PV_OMBRE, 0])
        c = "."
      sinon si c = "H" ou c = "A" ou c = "K" alors
        ajouter(objets, [x + 0.5, y + 0.5, c])
        c = "."
      fin
      ajouter(ligne, c)
    fin
    ajouter(grille, ligne)
  fin
  ang = 0
fin

fonction case_carte(x, y)
  si x < 0 ou y < 0 ou x > 15 ou y > 15 alors retour "#"
  retour grille[y + 1][x + 1]
fin

fonction est_mur(c)
  retour c = "#" ou c = "D" ou c = "E"
fin

fonction ouvrir_portes()
  pour y de 1 a 16
    pour x de 1 a 16
      si grille[y][x] = "D" alors grille[y][x] = "."
    fin
  fin
fin

// ============================== les rayons ==============================
fonction lancer_rayon(ox, oy, dx, dy)
  local mx = plancher(ox)
  local my = plancher(oy)
  local ddx = 1000000
  si dx != 0 alors ddx = abs(1 / dx)
  local ddy = 1000000
  si dy != 0 alors ddy = abs(1 / dy)
  local sx = 1
  local sdx = (mx + 1 - ox) * ddx
  si dx < 0 alors
    sx = -1
    sdx = (ox - mx) * ddx
  fin
  local sy = 1
  local sdy = (my + 1 - oy) * ddy
  si dy < 0 alors
    sy = -1
    sdy = (oy - my) * ddy
  fin
  local face = 0
  repeter 48 fois
    si sdx < sdy alors
      sdx += ddx
      mx += sx
      face = 0
    sinon
      sdy += ddy
      my += sy
      face = 1
    fin
    local c = case_carte(mx, my)
    si est_mur(c) alors
      local d = sdy - ddy
      si face = 0 alors d = sdx - ddx
      retour [d, face, c]
    fin
  fin
  retour [48, 0, "#"]
fin

fonction couleur_mur(face, d, c)
  local n = 4
  si d < 1.5 alors
    n = 1
  sinon si d < 3 alors
    n = 2
  sinon si d < 6 alors
    n = 3
  fin
  si c = "E" alors retour MUR_SORTIE[n]
  si c = "D" alors retour MUR_PORTE[n]
  si face = 0 alors retour MUR_X[n]
  retour MUR_Y[n]
fin

// les murs : hauteur, couleur et distance (zbuf) de chaque colonne
fonction calculer_vue()
  col_haut = []
  col_bas = []
  col_coul = []
  zbuf = []
  local dx = cos(ang)
  local dy = sin(ang)
  local plx = -dy * CHAMP
  local ply = dx * CHAMP
  pour k de 1 a U
    local cam = 2 * (k - 0.5) / U - 1
    local r = lancer_rayon(px, py, dx + plx * cam, dy + ply * cam)
    local d = max(r[1], 0.15)
    local h = V / d
    ajouter(col_haut, V / 2 - h / 2)
    ajouter(col_bas, V / 2 + h / 2)
    ajouter(col_coul, couleur_mur(r[2], d, r[3]))
    ajouter(zbuf, d)
  fin
  calculer_sprites()
fin

// où se trouve à l'écran un objet placé en (ex, ey) : [colonne du centre, profondeur] (rien s'il est derrière)
fonction projeter_point(ex, ey)
  local dx = cos(ang)
  local dy = sin(ang)
  local plx = -dy * CHAMP
  local ply = dx * CHAMP
  local sx = ex - px
  local sy = ey - py
  local inv = 1 / (plx * dy - dx * ply)
  local tx = inv * (dy * sx - dx * sy)
  local ty = inv * (-ply * sx + plx * sy)
  si ty < 0.2 alors retour rien
  retour [(U / 2) * (1 + tx / ty), ty]
fin

fonction calculer_sprites()
  sprites = []
  local i = 0
  pour chaque o dans ombres
    i += 1
    local p = projeter_point(o[1], o[2])
    si p != rien alors
      local h = V / p[2]
      local w = max(1, h * 0.45)
      ajouter(sprites, [p[1] - w / 2, p[1] + w / 2, V / 2 + h / 2 - h * 0.85, V / 2 + h / 2, p[2], "ombre", i])
    fin
  fin
  i = 0
  pour chaque o dans objets
    i += 1
    local p = projeter_point(o[1], o[2])
    si p != rien alors
      local h = V / p[2]
      local w = max(1, h * 0.25)
      ajouter(sprites, [p[1] - w / 2, p[1] + w / 2, V / 2 + h / 2 - h * 0.3, V / 2 + h / 2, p[2], o[3], i])
    fin
  fin
fin

fonction couleur_pixel(k, v)
  si k = U / 2 et v = V / 2 alors retour C_VISEUR
  local c = C_SOL
  si v + 0.5 < col_haut[k] alors
    c = C_PLAFOND
  sinon si v + 0.5 <= col_bas[k] alors
    c = col_coul[k]
  fin
  // le sprite visible le plus proche, devant le mur
  local x = k - 0.5
  local y = v + 0.5
  local meilleur = rien
  pour chaque s dans sprites
    si x >= s[1] et x <= s[2] et y >= s[3] et y <= s[4] et s[5] < zbuf[k] alors
      si meilleur = rien ou s[5] < meilleur[5] alors meilleur = s
    fin
  fin
  si meilleur = rien alors retour c
  si meilleur[6] = "ombre" alors
    si ombres[meilleur[7]][4] > 0 alors retour C_TOUCHEE
    local rx = (x - meilleur[1]) / max(0.01, meilleur[2] - meilleur[1])
    local ry = (y - meilleur[3]) / max(0.01, meilleur[4] - meilleur[3])
    si ry > 0.15 et ry < 0.35 et (rx < 0.45 ou rx > 0.55) alors retour C_YEUX
    retour C_OMBRE
  fin
  retour C_OBJET[position("HAK", meilleur[6])]
fin

// ============================== le joueur ==============================
// un pas : "ok", "mur", "porte" ou "sortie"
fonction bouger(t)
  si t = "gauche" alors ang -= ROTATION
  si t = "droite" alors ang += ROTATION
  si t = "gauche" ou t = "droite" alors retour "ok"
  local s = PAS
  si t = "bas" alors s = -PAS
  si t != "haut" et t != "bas" alors retour "ok"
  local nx = px + cos(ang) * s
  local ny = py + sin(ang) * s
  local c = case_carte(plancher(px + cos(ang) * s * 1.6), plancher(py + sin(ang) * s * 1.6))
  si c = "E" alors retour "sortie"
  si c = "D" alors retour "porte"
  si c = "#" ou est_mur(case_carte(plancher(nx), plancher(ny))) alors retour "mur"
  px = nx
  py = ny
  retour "ok"
fin

fonction ramasser()
  local garde = []
  pour chaque o dans objets
    si abs(o[1] - px) < 0.7 et abs(o[2] - py) < 0.7 alors
      si o[3] = "H" alors
        pv = min(PV_JOUEUR, pv + SOIN)
        message_hud = "💚 +{SOIN} PV"
      sinon si o[3] = "A" alors
        munitions += BOITE_MUNITIONS
        message_hud = "🔸 +{BOITE_MUNITIONS} munitions"
      sinon
        cle = vrai
        ouvrir_portes()
        message_hud = "🔑 La clé ! La porte violette est ouverte."
      fin
    sinon
      ajouter(garde, o)
    fin
  fin
  objets = garde
fin

// tirer droit devant : la première Ombre sous le viseur, plus proche que le mur ; renvoie vrai si touchée
fonction tirer()
  si munitions <= 0 alors
    message_hud = "Plus de munitions !"
    retour faux
  fin
  munitions -= 1
  calculer_vue()
  local centre = U / 2 - 0.5
  local cible = rien
  pour chaque s dans sprites
    si s[6] = "ombre" et centre >= s[1] - 0.5 et centre <= s[2] + 0.5 et s[5] < zbuf[U / 2] alors
      si cible = rien ou s[5] < cible[5] alors cible = s
    fin
  fin
  si cible = rien alors
    message_hud = "💥 raté"
    retour faux
  fin
  local o = ombres[cible[7]]
  o[3] -= 1
  o[4] = 2
  si o[3] <= 0 alors
    retirer(ombres, o)
    tues += 1
    message_hud = "💥 Ombre détruite !"
  sinon
    message_hud = "💥 touchée !"
  fin
  retour vrai
fin

// les Ombres te repèrent, s'approchent et attaquent ; renvoie vrai si quelque chose a changé
fonction tour_ombres()
  local change = faux
  pour chaque o dans ombres
    si o[4] > 0 alors
      o[4] -= 1
      change = vrai
    fin
    local dx = px - o[1]
    local dy = py - o[2]
    local d = racine(dx * dx + dy * dy)
    si d < 0.9 alors
      pv -= DEGATS_OMBRE
      message_hud = "😵 Une Ombre t'attaque ! (-{DEGATS_OMBRE})"
      change = vrai
    sinon si d < VUE_OMBRE alors
      local nx = o[1] + dx / d * VITESSE_OMBRE
      local ny = o[2] + dy / d * VITESSE_OMBRE
      si non est_mur(case_carte(plancher(nx), plancher(o[2]))) alors o[1] = nx
      si non est_mur(case_carte(plancher(o[1]), plancher(ny))) alors o[2] = ny
      change = vrai
    fin
  fin
  retour change
fin

// ============================== l'affichage ==============================
fonction construire()
  pix_f = []
  pix_k = []
  pix_v = []
  pix_vu = []
  pour v de 0 a V - 1
    pour u de -U / 2 a U / 2 - 1
      si (u + v) % 2 = 0 alors
        ajouter(pix_f, poser("bb_patch1", case(OX + (u + v) / 2, OY + (v - u) / 2)))
        ajouter(pix_k, u + U / 2 + 1)
        ajouter(pix_v, v)
        ajouter(pix_vu, -1)
      fin
    fin
  fin
  mini = remplir(zone(MINI_X, MINI_Y, MINI_X + 15, MINI_Y + 15), "bb_patch1", M_VIDE)
  mini_vu = []
  repeter 256 fois
    ajouter(mini_vu, -1)
  fin
  t_jouer = poser("bb_patch1", PLACE_JOUER)
  etat t_jouer, 4
  etiquette t_jouer, "▶ Ombres", "#ff8ad8"
fin

fonction dessiner()
  calculer_vue()
  pour i de 1 a longueur(pix_f)
    local c = couleur_pixel(pix_k[i], pix_v[i])
    si pix_vu[i] != c alors
      pix_vu[i] = c
      etat pix_f[i], c
    fin
  fin
  dessiner_mini()
fin

fonction dessiner_mini()
  local jx = plancher(px)
  local jy = plancher(py)
  local rx = plancher(px + cos(ang) * 0.9)
  local ry = plancher(py + sin(ang) * 0.9)
  local cases_ombres = []
  pour chaque o dans ombres
    ajouter(cases_ombres, plancher(o[2]) * 16 + plancher(o[1]))
  fin
  pour y de 0 a 15
    pour x de 0 a 15
      local c = case_carte(x, y)
      local m = M_VIDE
      si c = "#" alors m = M_MUR
      si c = "D" alors m = M_PORTE
      si c = "E" alors m = M_SORTIE
      pour chaque o dans objets
        si plancher(o[1]) = x et plancher(o[2]) = y alors m = C_OBJET[position("HAK", o[3])]
      fin
      si (y * 16 + x) dans cases_ombres alors m = M_OMBRE
      si x = rx et y = ry et non est_mur(c) alors m = M_REGARD
      si x = jx et y = jy alors m = M_JOUEUR
      local i = y * 16 + x + 1
      si mini_vu[i] != m alors
        mini_vu[i] = m
        etat mini[i], m
      fin
    fin
  fin
fin

fonction afficher_hud()
  si joueur = rien alors retour rien
  local c = "non"
  si cle alors c = "oui"
  local t = "🕯 OMBRES 3D   ·   niveau {niveau}/{longueur(NIVEAUX)}   ·   ❤ {max(0, pv)}   ·   🔸 {munitions}   ·   🔑 {c}   ·   Ombres : {longueur(ombres)}"
  si message_hud != "" alors t = t + "   ·   " + message_hud
  hud t
fin

// ============================== la partie ==============================
au demarrage
  construire()
  charger(1)
  dessiner()
  hud "🕯 OMBRES 3D   ·   marche sur la dalle « ▶ Ombres » pour jouer"
fin

quand entre
  attendre 0.5
  dire "🕯 Ombres 3D ! Marche sur « ▶ Ombres », puis ↑ ↓ ← → pour bouger et Espace pour tirer."
fin

quand marche sur t_jouer
  si en_jeu alors
    dire "{joueur.nom} est dans le donjon, attends ton tour !"
    stop
  fin
  en_jeu = vrai
  joueur = moi
  touches = []
  niveau = 1
  tues = 0
  pv = PV_JOUEUR
  munitions = MUNITIONS_DEPART
  charger(niveau)
  debut = maintenant()
  message_hud = "trouve la clé jaune"
  dessiner()
  afficher_hud()
  annoncer "🕯 {moi.nom} descend dans le donjon des Ombres…"
  prochain_ia = maintenant() + 1
  tant que en_jeu
    local change = faux
    si longueur(touches) > 0 alors
      local t = defiler(touches)
      si t = "espace" alors
        tirer()
      sinon
        local r = bouger(t)
        si r = "sortie" alors
          niveau_suivant()
        sinon si r = "porte" alors
          message_hud = "🔒 La porte est fermée : il faut la clé."
        fin
        ramasser()
      fin
      change = vrai
    fin
    si en_jeu et maintenant() >= prochain_ia alors
      si tour_ombres() alors change = vrai
      prochain_ia = maintenant() + TOUR_IA
      si pv <= 0 alors mort()
    fin
    si en_jeu et change alors
      dessiner()
      afficher_hud()
    fin
    attendre 0.1
  fin
fin

fonction niveau_suivant()
  si niveau >= longueur(NIVEAUX) alors
    victoire()
    retour rien
  fin
  niveau += 1
  charger(niveau)
  pv = min(PV_JOUEUR, pv + 30)
  munitions += 6
  message_hud = "Niveau {niveau} ! (+30 PV, +6 munitions)"
  annoncer "🕯 {joueur.nom} passe au niveau {niveau} !"
fin

fonction mort()
  annoncer "💀 {joueur.nom} a été dévoré par les Ombres au niveau {niveau}… On recommence le niveau."
  charger(niveau)
  pv = PV_JOUEUR
  munitions = max(munitions, MUNITIONS_DEPART)
  message_hud = "💀 tu es mort : le niveau recommence"
fin

fonction victoire()
  en_jeu = faux
  local t = maintenant() - debut
  annoncer "🏆 {joueur.nom} a vaincu le donjon en {chrono(t)} ({tues} Ombres détruites) !"
  si record = 0 ou t < record alors
    record = t
    record_nom = joueur.nom
    annoncer "Nouveau record : {chrono(t)} !"
  fin
  hud "🕯 OMBRES 3D   ·   {joueur.nom} : {chrono(t)}   ·   record : {chrono(record)} ({record_nom})   ·   « ▶ Ombres » pour rejouer"
  joueur = rien
  charger(1)
  dessiner()
fin

fonction abandon()
  en_jeu = faux
  joueur = rien
  charger(1)
  dessiner()
  hud "🕯 OMBRES 3D   ·   marche sur la dalle « ▶ Ombres » pour jouer"
fin

quand touche
  si en_jeu et moi = joueur et longueur(touches) < 3 alors ajouter(touches, touche)
fin

quand dit "!reset"
  si en_jeu et moi = joueur alors abandon()
fin

quand sort
  si en_jeu et moi = joueur alors abandon()
fin

// ============================== tests ==============================
test "les niveaux se chargent"
  pour n de 1 a longueur(NIVEAUX)
    verifier longueur(NIVEAUX[n]) = 16, "niveau {n} : 16 rangées"
    charger(n)
    verifier longueur(ombres) > 0 et longueur(objets) > 0, "niveau {n} : des Ombres et des objets"
    local cles = 0
    pour chaque o dans objets
      si o[3] = "K" alors cles += 1
    fin
    verifier cles = 1, "niveau {n} : une clé"
  fin
fin

test "la porte et la clé"
  charger(1)
  verifier case_carte(13, 12) = "D", "la porte est fermée au départ"
  verifier lancer_rayon(13.5, 11.5, 0, 1)[3] = "D", "on la voit comme un mur"
  px = 1.5
  py = 7.5
  ramasser()
  verifier cle et case_carte(13, 12) = ".", "la clé ouvre la porte"
fin

test "voir et tirer sur une Ombre"
  charger(1)
  ombres = [[4.5, 1.5, 2, 0]]
  objets = []
  px = 1.5
  py = 1.5
  ang = 0
  munitions = 5
  calculer_vue()
  local p = projeter_point(4.5, 1.5)
  verifier p != rien et abs(p[1] - U / 2) < 0.01 et abs(p[2] - 3) < 0.01, "l'Ombre est au centre de l'écran, à 3 cases"
  verifier couleur_pixel(U / 2 + 1, V / 2 + 2) = C_OMBRE, "on la voit au milieu de l'écran"
  verifier tirer() et ombres[1][3] = 1 et munitions = 4, "touchée : elle perd 1 PV, il reste 4 munitions"
  tirer()
  verifier longueur(ombres) = 0 et tues >= 1, "deuxième tir : détruite"
  ang = pi()
  ombres = [[4.5, 1.5, 2, 0]]
  verifier non tirer(), "dos tourné : raté"
fin

test "les Ombres approchent et attaquent"
  charger(1)
  objets = []
  px = 1.5
  py = 1.5
  pv = PV_JOUEUR
  ombres = [[3.5, 1.5, 3, 0]]
  tour_ombres()
  verifier ombres[1][1] < 3.5, "elle s'approche"
  ombres = [[2, 1.5, 3, 0]]
  tour_ombres()
  verifier pv = PV_JOUEUR - DEGATS_OMBRE, "au contact, elle mord"
fin

test "la sortie et la victoire"
  charger(1)
  ouvrir_portes()
  px = 13.5
  py = 14.5
  ang = 0
  verifier bouger("haut") = "sortie", "on atteint la sortie"
fin
