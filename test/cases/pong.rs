// ================================== PONG 1 contre 1 ==================================
// Deux joueurs, chacun sa raquette, aux flèches ↑ ↓. Le premier à 5 points gagne.
// Le script construit l'écran lui-même (map : maps/pong.txt, la même que le cinéma).
//
//   Dalle « 🏓 Joueur 1 » / « 🏓 Joueur 2 » dans le hall : prendre une raquette (la partie part quand les deux sont prises)
//   Dalle « 🤖 Contre l'ordi » : jouer seul contre l'ordinateur
//   Flèches ↑ ↓ : bouger ta raquette   (clique dans la room avant : si le chat contient du texte, les flèches y vont)
//   !reset dans le chat : arrêter la partie (un des deux joueurs, ou un organisateur)
//
// La balle part plus vite à chaque échange ; l'angle dépend de l'endroit où elle touche la raquette.

// ---------- Réglages ----------
X0 = 12                        // l'écran : x 12 → 35, y 2 → 13 (24 x 12)
Y0 = 2
L = 24
H = 12
RAQUETTE = 3                   // hauteur des raquettes
POINTS_GAGNANTS = 5
VITESSE_DEPART = 0.16          // secondes entre deux pas de la balle
VITESSE_MAX = 0.07
ADMINS = ["DarkZone"]          // peuvent aussi faire !reset ; [] = tout le monde
PLACE_J1 = case(5, 9)
PLACE_J2 = case(7, 9)
PLACE_ORDI = case(6, 11)

// ---------- Couleurs (dalles Banzai) ----------
C_FOND = 0                     // noir
C_FILET = 1                    // gris
C_J1 = 10                      // cyan
C_J2 = 14                      // orange
C_BALLE = 13                   // jaune

// ---------- État ----------
ecran = []
vu = []
t_j1 = rien
t_j2 = rien
t_ordi = rien
j1 = rien
j2 = rien
ordi = faux
en_jeu = faux
score1 = 0
score2 = 0
y1 = 5                         // le haut de chaque raquette
y2 = 5
bx = 12                        // la balle (position en cases, peut être décimale)
by = 6
vx = 1
vy = 0.5
vitesse = VITESSE_DEPART
actions = []                   // [1 ou 2, touche]

// ============================== la physique (testée plus bas) ==============================
// place la balle au centre et l'envoie vers « vers » (1 = à gauche, 2 = à droite)
fonction servir(vers)
  bx = L / 2
  by = hasard(4, H - 3)
  vx = 1
  si vers = 1 alors vx = -1
  vy = hasard([-0.5, 0.5])
  vitesse = VITESSE_DEPART
fin

// l'angle de renvoi selon l'endroit touché (0 = haut de la raquette, RAQUETTE - 1 = bas)
fonction angle(decalage)
  si decalage <= 0 alors retour -1
  si decalage >= RAQUETTE - 1 alors retour 1
  retour hasard([-0.5, 0.5])
fin

fonction touche_raquette(y_haut, y_balle)
  retour arrondi(y_balle) >= y_haut et arrondi(y_balle) <= y_haut + RAQUETTE - 1
fin

// un pas de balle : renvoie 0 (rien), 1 (point pour le joueur 1) ou 2 (point pour le joueur 2)
fonction pas_balle()
  local nx = bx + vx
  local ny = by + vy
  // rebond en haut et en bas
  si ny < 1 alors
    ny = 2 - ny
    vy = -vy
  fin
  si ny > H alors
    ny = 2 * H - ny
    vy = -vy
  fin
  // la raquette de gauche est en colonne 1, celle de droite en colonne L
  si nx <= 1 alors
    si touche_raquette(y1, ny) alors
      vx = 1
      vy = angle(arrondi(ny) - y1)
      nx = 2
      vitesse = max(VITESSE_MAX, vitesse - 0.01)
    sinon
      retour 2
    fin
  fin
  si nx >= L alors
    si touche_raquette(y2, ny) alors
      vx = -1
      vy = angle(arrondi(ny) - y2)
      nx = L - 1
      vitesse = max(VITESSE_MAX, vitesse - 0.01)
    sinon
      retour 1
    fin
  fin
  bx = nx
  by = ny
  retour 0
fin

fonction bouger(joueur_n, t)
  local d = 0
  si t = "haut" alors d = -1
  si t = "bas" alors d = 1
  si joueur_n = 1 alors y1 = max(1, min(H - RAQUETTE + 1, y1 + d))
  si joueur_n = 2 alors y2 = max(1, min(H - RAQUETTE + 1, y2 + d))
fin

// l'ordinateur suit la balle, avec un peu de retard pour qu'on puisse le battre
fonction jouer_ordi()
  si vx < 0 ou hasard(1, 10) <= 3 alors retour rien
  local centre = y2 + 1
  si arrondi(by) < centre alors bouger(2, "haut")
  si arrondi(by) > centre alors bouger(2, "bas")
fin

// ============================== l'affichage ==============================
fonction construire()
  ecran = remplir(zone(X0, Y0, X0 + L - 1, Y0 + H - 1), "bb_patch1", C_FOND)
  vu = []
  repeter L * H fois
    ajouter(vu, C_FOND)
  fin
  t_j1 = poser("bb_patch1", PLACE_J1)
  t_j2 = poser("bb_patch1", PLACE_J2)
  t_ordi = poser("bb_patch1", PLACE_ORDI)
  etat t_j1, C_J1
  etat t_j2, C_J2
  etat t_ordi, C_FILET
  etiquette t_j1, "🏓 Joueur 1", "#7fe7ff"
  etiquette t_j2, "🏓 Joueur 2", "#ffb36b"
  etiquette t_ordi, "🤖 Contre l'ordi", "#dddddd"
fin

fonction couleur_voulue(x, y)
  si en_jeu et x = arrondi(bx) et y = arrondi(by) alors retour C_BALLE
  si x = 1 et y >= y1 et y < y1 + RAQUETTE alors retour C_J1
  si x = L et y >= y2 et y < y2 + RAQUETTE alors retour C_J2
  si (x = L / 2 ou x = L / 2 + 1) et y % 2 = 1 alors retour C_FILET
  retour C_FOND
fin

fonction dessiner()
  pour y de 1 a H
    pour x de 1 a L
      local c = couleur_voulue(x, y)
      local i = (y - 1) * L + x
      si vu[i] != c alors
        vu[i] = c
        etat ecran[i], c
      fin
    fin
  fin
fin

fonction nom(n)
  si n = 1 alors retour j1.nom
  si ordi alors retour "l'ordi"
  retour j2.nom
fin

fonction afficher_score()
  hud "🏓 PONG   ·   {nom(1)}  {score1}  –  {score2}  {nom(2)}   ·   premier à {POINTS_GAGNANTS}"
fin

// ============================== la partie ==============================
au demarrage
  construire()
  dessiner()
  hud "🏓 PONG   ·   prends une raquette dans le hall (dalles Joueur 1 / Joueur 2) ou joue contre l'ordi"
fin

quand entre
  attendre 0.5
  dire "🏓 Pong 1 contre 1 ! Marche sur « Joueur 1 » ou « Joueur 2 » (ou « Contre l'ordi »), puis ↑ ↓."
fin

quand marche sur t_j1
  prendre_place(moi, 1)
fin

quand marche sur t_j2
  prendre_place(moi, 2)
fin

quand marche sur t_ordi
  si en_jeu alors stop
  j1 = moi
  j2 = rien
  ordi = vrai
  partie()
fin

fonction prendre_place(j, n)
  si en_jeu alors
    dire j, "Une partie est en cours, attends la fin !"
    retour rien
  fin
  ordi = faux
  si n = 1 alors
    si j2 = j alors j2 = rien
    j1 = j
  sinon
    si j1 = j alors j1 = rien
    j2 = j
  fin
  annoncer "🏓 {j.nom} prend la raquette {n}."
  si j1 != rien et j2 != rien alors partie()
fin

fonction partie()
  en_jeu = vrai
  score1 = 0
  score2 = 0
  y1 = H / 2 - 1
  y2 = H / 2 - 1
  actions = []
  annoncer "🏓 {nom(1)} contre {nom(2)} ! Premier à {POINTS_GAGNANTS} points."
  pour k de 1 a 3
    hud "🏓 PONG   ·   départ dans {4 - k}…   ·   flèches ↑ ↓"
    attendre 1
    si non en_jeu alors retour rien
  fin
  servir(hasard(1, 2))
  afficher_score()
  tant que en_jeu
    tant que longueur(actions) > 0
      local a = defiler(actions)
      bouger(a[1], a[2])
    fin
    si ordi alors jouer_ordi()
    local point = pas_balle()
    si point > 0 alors
      si point = 1 alors score1 += 1
      si point = 2 alors score2 += 1
      afficher_score()
      dessiner()
      si score1 >= POINTS_GAGNANTS ou score2 >= POINTS_GAGNANTS alors
        fin_partie(point, "")
        retour rien
      fin
      attendre 1
      servir(3 - point)
    fin
    dessiner()
    attendre vitesse
  fin
fin

fonction fin_partie(gagnant, raison)
  si non en_jeu alors retour rien
  en_jeu = faux
  annoncer "🏆 {nom(gagnant)} gagne {max(score1, score2)} à {min(score1, score2)} !{raison}"
  si gagnant = 1 alors j1.victoires += 1
  si gagnant = 2 et non ordi alors j2.victoires += 1
  hud "🏓 PONG   ·   {nom(gagnant)} gagne !   ·   prends une raquette pour rejouer"
  j1 = rien
  j2 = rien
  ordi = faux
  dessiner()
fin

quand touche
  si non en_jeu alors stop
  local n = 0
  si moi = j1 alors n = 1
  si moi = j2 alors n = 2
  si n = 0 ou (touche != "haut" et touche != "bas") alors stop
  si longueur(actions) < 6 alors ajouter(actions, [n, touche])
fin

quand dit "!reset"
  local admin = longueur(ADMINS) = 0 ou moi.nom dans ADMINS
  si non (admin ou moi = j1 ou moi = j2) alors stop
  en_jeu = faux
  j1 = rien
  j2 = rien
  ordi = faux
  annoncer "Partie de pong arrêtée par {moi.nom}."
  dessiner()
  hud "🏓 PONG   ·   prends une raquette pour jouer"
fin

quand sort
  si en_jeu et moi = j1 alors fin_partie(2, " ({moi.nom} est parti)")
  si en_jeu et moi = j2 alors fin_partie(1, " ({moi.nom} est parti)")
  si non en_jeu et moi = j1 alors j1 = rien
  si non en_jeu et moi = j2 alors j2 = rien
fin

// ============================== tests ==============================
test "l'écran se construit"
  construire()
  verifier longueur(ecran) = L * H, "24 x 12 dalles"
  verifier ecran[1].x = X0 et ecran[L * H].y = Y0 + H - 1, "rangée par rangée"
fin

test "rebonds en haut et en bas"
  y1 = 1
  y2 = 1
  bx = 10
  by = 1
  vx = 1
  vy = -1
  pas_balle()
  verifier by = 2 et vy = 1, "la balle rebondit sur le bord du haut"
  by = H
  vy = 1
  pas_balle()
  verifier by = H - 1 et vy = -1, "et sur le bord du bas"
fin

test "la raquette renvoie, sinon c'est le point"
  y1 = 5
  bx = 2
  by = 6
  vx = -1
  vy = 0
  verifier pas_balle() = 0 et vx = 1, "la raquette de gauche renvoie la balle"
  bx = 2
  by = 10
  vx = -1
  vy = 0
  verifier pas_balle() = 2, "raquette ratée : point pour le joueur 2"
  y2 = 1
  bx = L - 1
  by = 2
  vx = 1
  vy = 0
  verifier pas_balle() = 0 et vx = -1 et abs(vy) = 0.5, "la raquette de droite renvoie (touchée au milieu : angle doux)"
fin

test "l'angle et les raquettes au bord"
  verifier angle(0) = -1 et angle(RAQUETTE - 1) = 1, "haut de la raquette : vers le haut, bas : vers le bas"
  y1 = 1
  bouger(1, "haut")
  verifier y1 = 1, "la raquette ne sort pas en haut"
  y1 = H - RAQUETTE + 1
  bouger(1, "bas")
  verifier y1 = H - RAQUETTE + 1, "ni en bas"
fin

test "une partie contre l'ordi va au bout"
  y1 = 5
  y2 = 5
  score1 = 0
  score2 = 0
  servir(1)
  local tours = 0
  tant que score1 < POINTS_GAGNANTS et score2 < POINTS_GAGNANTS et tours < 5000
    jouer_ordi()
    // le joueur 1 suit la balle parfaitement
    si arrondi(by) < y1 + 1 alors bouger(1, "haut")
    si arrondi(by) > y1 + 1 alors bouger(1, "bas")
    local p = pas_balle()
    si p = 1 alors score1 += 1
    si p = 2 alors score2 += 1
    si p > 0 alors servir(3 - p)
    tours += 1
    si tours % 200 = 0 alors attendre 0
  fin
  verifier score1 = POINTS_GAGNANTS ou score2 = POINTS_GAGNANTS, "quelqu'un atteint {POINTS_GAGNANTS} points"
fin
