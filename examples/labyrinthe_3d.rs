// =============================== LABYRINTHE 3D ===============================
// Une vraie vue 3D à la première personne sur un écran de 560 dalles Banzai (un « raycaster ») : chaque colonne de
// l'écran lance un rayon dans le labyrinthe ; plus le mur est proche, plus il est haut et clair. Trouve la sortie verte !
//
// L'astuce : les dalles de l'écran sont posées en damier tourné (la dalle x, y s'affiche en colonne x - y et en
// rangée x + y), si bien que l'image apparaît bien droite dans la vue de biais de l'hôtel. À côté, une mini-carte
// vue de dessus. Map : maps/labyrinthe_3d.txt.
//
//   Dalle « ▶ 3D » dans le hall : jouer. Puis : ↑ avancer · ↓ reculer · ← → tourner
//   (clique dans la room avant : si le champ du chat contient du texte, les flèches vont au chat)
//   !reset dans le chat : abandonner

// ---------- L'écran et la carte ----------
U = 40                          // colonnes de l'image
V = 28                          // rangées de l'image
OX = 12                         // où l'écran tourné est posé
OY = 11
MINI_X = 38                     // la mini-carte (16 x 16), vue de dessus
MINI_Y = 25
PLACE_JOUER = case(41, 18)
CHAMP = 0.66                    // largeur du champ de vision
PAS = 0.5                       // longueur d'un pas
ROTATION = pi() / 8             // un quart de tour en 4 appuis

CARTE = ["################",
         "#S.....#.......#",
         "#.####.#.#####.#",
         "#.#....#.#...#.#",
         "#.#.####.#.#.#.#",
         "#...#....#.#...#",
         "###.#.####.###.#",
         "#...#.#....#...#",
         "#.###.#.####.#.#",
         "#.#...#.#....#.#",
         "#.#.###.#.####.#",
         "#.#.#...#.#....#",
         "#.#.#.###.#.####",
         "#...#.....#...E#",
         "#.###########..#",
         "################"]

// ---------- Couleurs (dalles Banzai) : du plus proche au plus loin ----------
C_PLAFOND = 0                   // noir
C_SOL = 1                       // gris
MUR_X = [13, 14, 12, 3]         // faces est / ouest : jaune → orange → pointillé → sombre
MUR_Y = [10, 11, 9, 3]          // faces nord / sud : cyan → bleu → pointillé → sombre
MUR_SORTIE = [8, 7, 6, 6]       // la sortie : vert
M_MUR = 11
M_VIDE = 0
M_SORTIE = 8
M_JOUEUR = 13
M_REGARD = 14

// ---------- État ----------
pix_f = []                      // les dalles de l'écran
pix_k = []                      // leur colonne (1 à U)
pix_v = []                      // leur rangée (0 en haut)
pix_vu = []                     // la couleur affichée
col_haut = []                   // par colonne : où commence le mur, où il finit, ses couleurs
col_bas = []
col_coul = []
mini = []
mini_vu = []
t_jouer = rien
px = 1.5
py = 1.5
ang = 0
en_jeu = faux
joueur = rien
pas_faits = 0
debut = 0
touches = []
record = 0
record_nom = "personne"

// ============================== le labyrinthe et les rayons (testés plus bas) ==============================
fonction case_carte(x, y)
  si x < 0 ou y < 0 ou y >= longueur(CARTE) ou x >= longueur(CARTE[1]) alors retour "#"
  retour CARTE[y + 1][x + 1]
fin

fonction est_mur(c)
  retour c = "#" ou c = "E"
fin

fonction depart()
  pour y de 0 a longueur(CARTE) - 1
    pour x de 0 a longueur(CARTE[1]) - 1
      si case_carte(x, y) = "S" alors retour [x + 0.5, y + 0.5]
    fin
  fin
  retour [1.5, 1.5]
fin

// lance un rayon depuis (ox, oy) dans la direction (dx, dy) : renvoie [distance, face (0 = est/ouest, 1 = nord/sud), case touchée]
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
  si face = 0 alors retour MUR_X[n]
  retour MUR_Y[n]
fin

// calcule, pour chaque colonne, la hauteur et la couleur du mur vu
fonction calculer_vue()
  col_haut = []
  col_bas = []
  col_coul = []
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
  fin
fin

fonction couleur_pixel(k, v)
  si v + 0.5 < col_haut[k] alors retour C_PLAFOND
  si v + 0.5 > col_bas[k] alors retour C_SOL
  retour col_coul[k]
fin

// un pas : renvoie "ok", "mur" ou "sortie"
fonction bouger(t)
  si t = "gauche" alors ang -= ROTATION
  si t = "droite" alors ang += ROTATION
  si t = "gauche" ou t = "droite" alors retour "ok"
  local s = PAS
  si t = "bas" alors s = -PAS
  si t != "haut" et t != "bas" alors retour "ok"
  local nx = px + cos(ang) * s
  local ny = py + sin(ang) * s
  // on regarde un peu plus loin que le pas, pour ne pas coller le nez au mur
  local c = case_carte(plancher(px + cos(ang) * s * 1.6), plancher(py + sin(ang) * s * 1.6))
  si c = "E" alors retour "sortie"
  si c = "#" ou case_carte(plancher(nx), plancher(ny)) = "#" alors retour "mur"
  px = nx
  py = ny
  retour "ok"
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
  etat t_jouer, 13
  etiquette t_jouer, "▶ 3D", "#ffe27a"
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
  pour y de 0 a 15
    pour x de 0 a 15
      local c = case_carte(x, y)
      local m = M_VIDE
      si c = "#" alors m = M_MUR
      si c = "E" alors m = M_SORTIE
      si x = rx et y = ry et c != "#" alors m = M_REGARD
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
  local boussole = ["→ est", "↘ sud-est", "↓ sud", "↙ sud-ouest", "← ouest", "↖ nord-ouest", "↑ nord", "↗ nord-est"]
  local n = (arrondi(ang / (pi() / 4)) % 8 + 8) % 8 + 1
  hud "🧭 LABYRINTHE 3D   ·   {joueur.nom}   ·   {boussole[n]}   ·   {pas_faits} pas   ·   {chrono(maintenant() - debut)}   ·   record : {record_txt()}"
fin

fonction record_txt()
  si record = 0 alors retour "aucun"
  retour "{chrono(record)} ({record_nom})"
fin

fonction remettre()
  local d = depart()
  px = d[1]
  py = d[2]
  ang = 0
  pas_faits = 0
fin

// ============================== la partie ==============================
au demarrage
  construire()
  remettre()
  dessiner()
  hud "🧭 LABYRINTHE 3D   ·   marche sur la dalle « ▶ 3D » pour jouer"
fin

quand entre
  attendre 0.5
  dire "🧭 Labyrinthe en 3D ! Marche sur « ▶ 3D », puis ↑ ↓ pour avancer et ← → pour tourner. Trouve la sortie verte."
fin

quand marche sur t_jouer
  si en_jeu alors
    dire "{joueur.nom} est dans le labyrinthe, attends ton tour !"
    stop
  fin
  en_jeu = vrai
  joueur = moi
  touches = []
  remettre()
  debut = maintenant()
  dessiner()
  annoncer "🧭 {moi.nom} entre dans le labyrinthe…"
  local dernier_hud = 0
  tant que en_jeu
    si longueur(touches) > 0 alors
      local r = bouger(defiler(touches))
      si r = "sortie" alors
        sortie_trouvee()
      sinon
        si r = "ok" alors pas_faits += 1
        dessiner()
        afficher_hud()
      fin
      attendre 0.15
    sinon
      si maintenant() - dernier_hud >= 1 alors
        afficher_hud()
        dernier_hud = maintenant()
      fin
      attendre 0.1
    fin
  fin
fin

fonction sortie_trouvee()
  en_jeu = faux
  local t = maintenant() - debut
  annoncer "🏁 {joueur.nom} sort du labyrinthe en {chrono(t)} ({pas_faits} pas) !"
  si record = 0 ou t < record alors
    record = t
    record_nom = joueur.nom
    annoncer "🏆 Nouveau record : {chrono(t)} !"
  fin
  hud "🧭 LABYRINTHE 3D   ·   {joueur.nom} : {chrono(t)}   ·   record : {record_txt()}   ·   « ▶ 3D » pour rejouer"
  joueur = rien
  remettre()
  dessiner()
fin

quand touche
  si en_jeu et moi = joueur et longueur(touches) < 3 alors ajouter(touches, touche)
fin

quand dit "!reset"
  si en_jeu et moi = joueur alors
    en_jeu = faux
    joueur = rien
    remettre()
    dessiner()
    hud "🧭 LABYRINTHE 3D   ·   marche sur la dalle « ▶ 3D » pour jouer"
  fin
fin

quand sort
  si en_jeu et moi = joueur alors
    en_jeu = faux
    joueur = rien
    remettre()
    dessiner()
  fin
fin

// ============================== tests ==============================
test "le labyrinthe a une sortie atteignable"
  verifier longueur(CARTE) = 16, "16 rangées"
  local ok = vrai
  pour chaque r dans CARTE
    si longueur(r) != 16 alors ok = faux
  fin
  verifier ok, "16 colonnes partout"
  // parcours en largeur depuis le départ
  local d = depart()
  local vus = [[plancher(d[1]), plancher(d[2])]]
  local file = [[plancher(d[1]), plancher(d[2])]]
  local trouve = faux
  tant que longueur(file) > 0 et non trouve
    local c = defiler(file)
    pour chaque m dans [[1, 0], [-1, 0], [0, 1], [0, -1]]
      local n = [c[1] + m[1], c[2] + m[2]]
      local ch = case_carte(n[1], n[2])
      si ch = "E" alors trouve = vrai
      si ch != "#" et ch != "E" et n pas dans vus alors
        ajouter(vus, n)
        ajouter(file, n)
      fin
    fin
  fin
  verifier trouve, "on peut aller du départ à la sortie"
fin

test "les rayons"
  local r = lancer_rayon(1.5, 1.5, 1, 0)
  verifier r[1] = 5.5 et r[2] = 0, "vers l'est : mur à 5,5 cases (face est/ouest)"
  r = lancer_rayon(1.5, 1.5, 0, 1)
  verifier r[1] = 4.5 et r[2] = 1, "vers le sud : mur à 4,5 cases (face nord/sud)"
  r = lancer_rayon(13.5, 13.5, 1, 0)
  verifier r[3] = "E" et r[1] = 0.5, "la sortie est vue comme un mur vert"
fin

test "se déplacer"
  remettre()
  verifier bouger("haut") = "ok" et px = 2 et py = 1.5, "un pas vers l'est"
  ang = pi()
  bouger("haut")
  verifier bouger("haut") = "mur" et px = 1.5, "le mur arrête"
  remettre()
  repeter 4 fois
    bouger("droite")
  fin
  verifier abs(ang - pi() / 2) < 0.001, "4 appuis à droite = un quart de tour"
fin

test "l'image : le mur en face est au milieu de l'écran"
  remettre()
  calculer_vue()
  verifier longueur(col_haut) = U, "une mesure par colonne"
  local k = U / 2
  verifier couleur_pixel(k, V / 2) = col_coul[k], "au centre : le mur"
  verifier couleur_pixel(k, 0) = C_PLAFOND et couleur_pixel(k, V - 1) = C_SOL, "en haut le plafond, en bas le sol"
fin
