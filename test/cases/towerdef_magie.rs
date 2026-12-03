// ==================== TOWER DEFENSE · Magie ====================
// Plan : à gauche (x 4-8) la zone des joueurs avec la porte ; à droite (x 10-23) le terrain, séparé par une colonne
// vide : les joueurs ne peuvent pas y aller, ils cliquent depuis leur zone.
// Le script construit tout lui-même au lancement : le chemin, les emplacements de tours, la base, la dalle de départ.
//
//   Dalle JAUNE (zone des joueurs) : lancer la partie.
//   Clique un emplacement GRIS     : 4 tours au choix.
//   Clique une tour                : l'améliorer (3 niveaux) ou la vendre.
//
//   Tour noire      (chess16_GRook)        : rapide, une cible
//   Château doré    (chess_gold_castle)    : lent, explose et touche tout autour
//   Tour de glace   (city_tower)           : faibles dégâts, gèle l'ennemi
//   Château diamant (chess_diamond_castle) : l'éclair rebondit sur plusieurs ennemis
//
// Les ennemis sortent en haut à droite, suivent le chemin ORANGE et attaquent la base BLEUE.

// ---------- La carte ----------
COINS = [case(23, 2), case(11, 2), case(11, 5), case(22, 5), case(22, 8), case(11, 8), case(11, 11), case(22, 11), case(22, 13), case(10, 13)]
EMPLACEMENTS = [case(13, 4), case(15, 4), case(17, 4), case(19, 4), case(21, 4),
                case(13, 7), case(15, 7), case(17, 7), case(19, 7), case(21, 7),
                case(13, 10), case(15, 10), case(17, 10), case(19, 10), case(21, 10),
                case(13, 12), case(16, 12), case(19, 12)]
LANCER = case(6, 9)

// ---------- Couleurs des dalles Banzai (à changer ici si une couleur s'affiche mal) ----------
C_CHEMIN = 14       // orange
C_TOUCHE = 4        // magenta : la case d'un ennemi touché flashe
C_DEPART = 5        // violet
C_BASE = 11         // bleu
C_LANCER = 13       // jaune
SOCLE = [1, 8, 10, 13]      // emplacement : vide (gris), niveau 1 (vert), 2 (cyan), 3 (jaune)

// ---------- Les 4 tours (valeurs par niveau 1, 2, 3) ----------
NOMS_T = ["Tour noire", "Château doré", "Tour de glace", "Château diamant"]
ICONES = ["🏹", "💣", "❄", "🔮"]
MODELES = ["chess16_GRook", "chess_gold_castle", "city_tower", "chess_diamond_castle"]
PRIX = [[50, 60, 90], [80, 90, 130], [70, 70, 110], [100, 110, 160]]   // construire, niveau 2, niveau 3
DEGATS = [[1, 2, 3], [2, 4, 7], [0.5, 1, 1.5], [2, 3, 4]]
PORTEE = [[3, 4, 4], [3, 3, 4], [3, 3, 4], [3, 4, 5]]
CADENCE = [[0.7, 0.55, 0.4], [2.0, 1.7, 1.4], [1.5, 1.3, 1.1], [1.6, 1.3, 1.0]]
SPECIAL = [[0, 0, 0], [1, 1, 1], [1.0, 1.5, 2.0], [2, 3, 4]]          // château doré : rayon · glace : secondes · diamant : cibles
TIRS = ["#ffe066", "#e0a800", "#7fdcff", "#c77dff"]
TAILLES = [6, 12, 9, 9]

// ---------- Les ennemis ----------
NOMS_E = ["Zombie", "Costaud", "BOSS"]
LOOKS = ["hd-180-1361.ch-215-1218.lg-275-110.sh-290-110.hr-115-1045",
         "hd-180-1362.ch-215-110.lg-275-110.sh-290-110.hr-115-110",
         "hd-180-1360.ch-215-1408.lg-275-110.sh-290-110.hr-115-1045"]
PRIMES = [6, 15, 60]
DEG_BASE = [1, 2, 5]
VIES_MAX = 20
ENNEMIS_MAX = 30            // jamais plus de 30 bots en même temps (le propriétaire a droit à 40)

// ---------- État ----------
chemin = []         // toutes les cases du chemin, du départ à la base
chemin_f = []       // la dalle posée sur chaque case du chemin
socles = []         // la dalle de chaque emplacement
types = []          // type de tour par emplacement (0 : vide)
niveaux = []
modeles = []        // la tour posée sur chaque emplacement
recharge = []
depense = []
ennemis = []
flashs = []
base_f = rien
lancer_f = rien
en_jeu = faux
vies = VIES_MAX
argent = 150
vague = 0
tues = 0
a_lancer = 0
prochain = 0
pause_fin = 0
record = 0

// ============================== construction ==============================
fonction calculer_chemin()
  chemin = [COINS[1]]
  pour k de 1 a longueur(COINS) - 1
    local a = COINS[k]
    local b = COINS[k + 1]
    local dx = 0
    local dy = 0
    si b.x > a.x alors dx = 1
    si b.x < a.x alors dx = -1
    si b.y > a.y alors dy = 1
    si b.y < a.y alors dy = -1
    local x = a.x
    local y = a.y
    tant que x != b.x ou y != b.y
      x += dx
      y += dy
      ajouter(chemin, case(x, y))
    fin
  fin
fin

fonction construire()
  calculer_chemin()
  chemin_f = []
  pour i de 1 a longueur(chemin)
    local couleur = C_CHEMIN
    si i = 1 alors couleur = C_DEPART
    si i = longueur(chemin) alors couleur = C_BASE
    local f = poser("bb_patch1", chemin[i])
    ajouter(chemin_f, f)
    si f != rien alors etat f, couleur
  fin
  base_f = chemin_f[-1]
  socles = []
  pour chaque c dans EMPLACEMENTS
    local s = poser("bb_patch1", c)
    ajouter(socles, s)
  fin
  lancer_f = poser("bb_patch1", LANCER)
  si lancer_f != rien alors
    etat lancer_f, C_LANCER
    etiquette lancer_f, "▶ Jouer", "#ffe27a"
  fin
fin

fonction preparer()
  pour chaque z dans bots()
    supprimer z
  fin
  pour chaque m dans modeles
    supprimer m
  fin
  ennemis = []
  flashs = []
  types = []
  niveaux = []
  modeles = []
  recharge = []
  depense = []
  pour i de 1 a longueur(socles)
    ajouter(types, 0)
    ajouter(niveaux, 0)
    ajouter(modeles, rien)
    ajouter(recharge, 0)
    ajouter(depense, 0)
  fin
  etat socles, SOCLE[1]
  etiquette socles, "+", "#dddddd"
  pour i de 2 a longueur(chemin_f) - 1
    etat chemin_f[i], C_CHEMIN
  fin
  si base_f != rien alors barre base_f, VIES_MAX, VIES_MAX, "Base"
fin

au demarrage
  construire()
  preparer()
  hud "TOWER DEFENSE   ·   marche sur la dalle JAUNE pour lancer la partie"
fin

quand entre
  attendre 0.5
  dire "Tower defense ! Dalle JAUNE pour lancer, puis clique sur les dalles grises pour construire des tours."
fin

// ============================== la partie ==============================
quand marche sur lancer_f
  si en_jeu alors
    dire "La partie est déjà lancée !"
    stop
  fin
  preparer()
  en_jeu = vrai
  vies = VIES_MAX
  argent = 150
  vague = 0
  tues = 0
  a_lancer = 0
  pause_fin = maintenant() + 6
  annoncer "{moi.nom} lance la partie ! Construisez vos tours : première vague dans 6 secondes."
  tant que en_jeu
    si longueur(joueurs) = 0 alors
      perdu()
      sortir
    fin
    vagues()
    tick()
    maj_hud()
    attendre 0.2
  fin
fin

fonction vagues()
  local t = maintenant()
  si pause_fin > 0 alors
    si t >= pause_fin alors
      pause_fin = 0
      vague += 1
      a_lancer = 4 + vague * 2
      prochain = t
      si vague % 5 = 0 alors
        annoncer "VAGUE {vague} : un BOSS arrive !"
      sinon
        annoncer "Vague {vague} : {a_lancer} ennemis !"
      fin
    fin
    retour rien
  fin
  si a_lancer > 0 et t >= prochain et longueur(ennemis) < ENNEMIS_MAX alors
    nouvel_ennemi()
    a_lancer -= 1
    prochain = t + max(0.6, 1.6 - vague * 0.08)
  fin
  si a_lancer = 0 et longueur(ennemis) = 0 alors
    local bonus = 20 + vague * 5
    argent += bonus
    annoncer "Vague {vague} terminée ! Bonus : {bonus} $. Prochaine vague dans 6 secondes."
    pause_fin = t + 6
  fin
fin

fonction type_ennemi()
  si vague % 5 = 0 et a_lancer = 1 alors retour 3
  si vague >= 2 et hasard(1, 4) = 1 alors retour 2
  retour 1
fin

fonction nouvel_ennemi()
  local type = type_ennemi()
  local pv = [2 + vague, (2 + vague) * 3, 25 + vague * 8][type]
  local z = creer_bot(NOMS_E[type], LOOKS[type], COINS[1])
  z.pv = pv
  z.pvmax = pv
  z.nom_e = NOMS_E[type]
  z.prime = PRIMES[type] + vague
  z.degats = DEG_BASE[type]
  z.coin = 2
  z.gel = 0
  barre_ennemi(z)
  ajouter(ennemis, z)
  marcher z, COINS[2]
fin

fonction barre_ennemi(z)
  local nom = ""
  si z.nom_e != "Zombie" alors nom = z.nom_e
  si z.gel > maintenant() alors nom = "❄ " + nom
  barre z, max(0, z.pv), z.pvmax, nom
fin

// toutes les 0,2 s : les ennemis avancent de coin en coin, les tours tirent
fonction tick()
  pour chaque f dans flashs
    etat f, C_CHEMIN
  fin
  flashs = []
  local t = maintenant()
  pour chaque z dans ennemis
    local ici = z.case
    si ici = rien alors
      retirer(ennemis, z)
    sinon si z.gel > t alors
      marcher z, ici
    sinon si ici = COINS[z.coin] alors
      z.coin += 1
      si z.coin > longueur(COINS) alors
        fuite(z)
      sinon
        marcher z, COINS[z.coin]
      fin
    sinon si non z.bouge alors
      si z.gel != 0 alors
        z.gel = 0
        barre_ennemi(z)
      fin
      marcher z, COINS[z.coin]
    fin
  fin
  pour i de 1 a longueur(socles)
    local ty = types[i]
    local n = niveaux[i]
    si ty > 0 et t >= recharge[i] alors
      local cible_t = meilleure_cible(EMPLACEMENTS[i], PORTEE[ty][n])
      si cible_t != rien alors
        recharge[i] = t + CADENCE[ty][n]
        tirer(i, ty, n, cible_t)
      fin
    fin
  fin
fin

// l'ennemi le plus avancé sur le chemin, à portée de « depuis »
fonction meilleure_cible(depuis, portee)
  local meilleur = rien
  local avance = -1
  pour chaque z dans ennemis
    local d = distance(depuis, z)
    si d != rien et d <= portee alors
      local p = position(chemin, z.case)
      si p > avance alors
        avance = p
        meilleur = z
      fin
    fin
  fin
  retour meilleur
fin

fonction tirer(i, ty, n, z)
  local dg = DEGATS[ty][n]
  local sp = SPECIAL[ty][n]
  local source = modeles[i]
  si source = rien alors source = socles[i]
  projectile source, z, TIRS[ty], TAILLES[ty], ty = 2
  si ty = 2 alors
    pour chaque e dans ennemis
      si distance(z, e) <= sp alors toucher(e, dg)
    fin
  sinon si ty = 4 alors
    local deja = [z]
    local actuel = z
    toucher(z, dg)
    repeter sp - 1 fois
      local suivant = rien
      pour chaque e dans ennemis
        si suivant = rien et e pas dans deja et distance(actuel, e) <= 2 alors suivant = e
      fin
      si suivant = rien alors sortir
      projectile actuel, suivant, TIRS[4], 7
      ajouter(deja, suivant)
      toucher(suivant, dg)
      actuel = suivant
    fin
  sinon
    si ty = 3 et z.pvmax < 100 alors
      z.gel = maintenant() + sp
      barre_ennemi(z)
    fin
    toucher(z, dg)
  fin
fin

fonction toucher(z, degats)
  si z pas dans ennemis alors retour rien
  z.pv -= degats
  barre_ennemi(z)
  local p = position(chemin, z.case)
  si p > 1 et p < longueur(chemin) alors
    etat chemin_f[p], C_TOUCHE
    ajouter(flashs, chemin_f[p])
  fin
  si z.pv <= 0 alors
    retirer(ennemis, z)
    argent += z.prime
    tues += 1
    supprimer z
  fin
fin

fonction fuite(z)
  retirer(ennemis, z)
  vies -= z.degats
  supprimer z
  si base_f != rien alors barre base_f, max(0, vies), VIES_MAX, "Base"
  si vies <= 0 alors perdu()
fin

fonction perdu()
  si non en_jeu alors retour rien
  en_jeu = faux
  annoncer "La base est tombée à la vague {vague} ! {tues} ennemis éliminés."
  si vague > record alors
    record = vague
    annoncer "Nouveau record : vague {record} !"
  fin
  pour chaque z dans bots()
    supprimer z
  fin
  ennemis = []
  hud "TOWER DEFENSE   ·   PERDU à la vague {vague} ({tues} ennemis)   ·   record : vague {record}   ·   dalle JAUNE pour rejouer"
fin

fonction maj_hud()
  si non en_jeu alors retour rien
  local restants = longueur(ennemis) + a_lancer
  hud "TOWER DEFENSE   ·   Vague {vague}   ·   Base {max(0, vies)}/{VIES_MAX}   ·   {argent} $   ·   Ennemis : {restants}   ·   Éliminés : {tues}"
fin

// ============================== construire / améliorer / vendre ==============================
quand clique socles
  ouvrir(moi, position(socles, cible))
fin

quand clique modeles
  ouvrir(moi, position(modeles, cible))
fin

fonction ouvrir(j, i)
  si i < 1 alors retour rien
  si non en_jeu alors
    dire j, "Lance d'abord la partie (dalle JAUNE)."
    retour rien
  fin
  j.emplacement = i
  local ty = types[i]
  si ty = 0 alors
    local opts = []
    pour k de 1 a 4
      ajouter(opts, "{ICONES[k]} {NOMS_T[k]} : {PRIX[k][1]} $   (dégâts {DEGATS[k][1]}, portée {PORTEE[k][1]}{description(k)})")
    fin
    ajouter(opts, "Annuler")
    menu j, "construire", "Construire une tour ({argent} $)", opts
  sinon
    local n = niveaux[i]
    local opts = []
    si n < 3 alors
      ajouter(opts, "⬆ Niveau {n + 1} : {PRIX[ty][n + 1]} $   (dégâts {DEGATS[ty][n + 1]}, portée {PORTEE[ty][n + 1]})")
    sinon
      ajouter(opts, "Niveau maximum atteint")
    fin
    ajouter(opts, "💰 Vendre : +{plancher(depense[i] * 0.6)} $")
    ajouter(opts, "Annuler")
    menu j, "tour", "{ICONES[ty]} {NOMS_T[ty]} niveau {n} ({argent} $)", opts
  fin
fin

fonction description(k)
  si k = 2 alors retour ", explose"
  si k = 3 alors retour ", gèle"
  si k = 4 alors retour ", rebondit"
  retour ", rapide"
fin

quand choisit "construire"
  acheter(moi, choix)
fin

quand choisit "tour"
  gerer(moi, choix)
fin

fonction acheter(j, k)
  local i = j.emplacement
  si i = rien ou k > 4 ou non en_jeu alors retour rien
  si types[i] != 0 alors retour rien
  si argent < PRIX[k][1] alors
    dire j, "Il faut {PRIX[k][1]} $ (vous avez {argent} $)."
    retour rien
  fin
  argent -= PRIX[k][1]
  depense[i] = PRIX[k][1]
  types[i] = k
  niveaux[i] = 1
  recharge[i] = 0
  poser_tour(i)
  dire j, "{NOMS_T[k]} construite !"
  maj_hud()
fin

fonction gerer(j, k)
  local i = j.emplacement
  si i = rien ou non en_jeu alors retour rien
  local ty = types[i]
  local n = niveaux[i]
  si ty = 0 alors retour rien
  si k = 1 et n < 3 alors
    local prix = PRIX[ty][n + 1]
    si argent < prix alors
      dire j, "Il faut {prix} $ (vous avez {argent} $)."
      retour rien
    fin
    argent -= prix
    depense[i] += prix
    niveaux[i] = n + 1
    poser_tour(i)
    dire j, "{NOMS_T[ty]} niveau {n + 1} !"
  sinon si k = 2 alors
    argent += plancher(depense[i] * 0.6)
    supprimer modeles[i]
    modeles[i] = rien
    types[i] = 0
    niveaux[i] = 0
    depense[i] = 0
    etat socles[i], SOCLE[1]
    etiquette socles[i], "+", "#dddddd"
    dire j, "Tour vendue."
  fin
  maj_hud()
fin

// pose (ou remplace) la tour de l'emplacement i ; la tour de glace change d'état avec son niveau
fonction poser_tour(i)
  local ty = types[i]
  local n = niveaux[i]
  si modeles[i] != rien alors supprimer modeles[i]
  modeles[i] = poser(MODELES[ty], EMPLACEMENTS[i], 2)
  si modeles[i] != rien et ty = 3 alors etat modeles[i], n - 1
  etat socles[i], SOCLE[n + 1]
  etiquette socles[i], rien
  si modeles[i] != rien alors etiquette modeles[i], "{ICONES[ty]} {n}", "#ffffff"
fin

// ============================== tests ==============================
test "le chemin est continu, du départ à la base"
  calculer_chemin()
  local ok = vrai
  pour i de 2 a longueur(chemin)
    si distance(chemin[i - 1], chemin[i]) != 1 alors ok = faux
  fin
  verifier ok, "chaque case touche la suivante"
  verifier chemin[1] = COINS[1] et chemin[-1] = COINS[-1], "il va du départ à la base"
  verifier longueur(chemin) = 69, "69 cases"
fin

test "les emplacements sont hors du chemin et à portée"
  calculer_chemin()
  local hors = vrai
  local portee = vrai
  pour chaque e dans EMPLACEMENTS
    si e dans chemin alors hors = faux
    local proche = 99
    pour chaque c dans chemin
      proche = min(proche, distance(e, c))
    fin
    si proche > 2 alors portee = faux
  fin
  verifier hors, "aucun emplacement sur le chemin"
  verifier portee, "chaque emplacement voit le chemin à 2 cases ou moins"
  verifier non (LANCER dans chemin), "la dalle de départ est dans la zone des joueurs"
fin

test "construire, améliorer, vendre"
  construire()
  preparer()
  en_jeu = vrai
  argent = 150
  moi.emplacement = 3
  acheter(moi, 2)
  verifier types[3] = 2 et argent = 70, "château doré à 80 $"
  gerer(moi, 1)
  verifier niveaux[3] = 1 et argent = 70, "pas assez pour le niveau 2 (90 $)"
  argent = 500
  gerer(moi, 1)
  gerer(moi, 1)
  verifier niveaux[3] = 3 et depense[3] = 300, "niveau 3, 300 $ dépensés"
  gerer(moi, 2)
  verifier types[3] = 0 et argent = 500 - 220 + 180, "vendu 60 % : +180 $"
  moi.emplacement = 5
  acheter(moi, 3)
  acheter(moi, 1)
  verifier types[5] = 3, "un second achat au même endroit est ignoré"
fin

test "les vagues"
  construire()
  preparer()
  en_jeu = vrai
  pause_fin = maintenant() - 1
  vagues()
  verifier vague = 1 et a_lancer = 6, "vague 1 : 6 ennemis"
  repeter 10 fois
    prochain = 0
    vagues()
  fin
  verifier longueur(ennemis) = 6 et a_lancer = 0, "les 6 sont sortis"
  vague = 5
  a_lancer = 1
  verifier type_ennemi() = 3, "le dernier de la vague 5 est un boss"
fin

test "les dégâts"
  construire()
  preparer()
  en_jeu = vrai
  local z = creer_bot("Zombie", LOOKS[1], COINS[1])
  z.pv = 3
  z.pvmax = 3
  z.prime = 7
  z.nom_e = "Zombie"
  ajouter(ennemis, z)
  argent = 0
  toucher(z, 1)
  verifier z.pv = 2, "un coup enlève 1 PV"
  toucher(z, 5)
  verifier z pas dans ennemis et argent = 7 et tues = 1, "mort : la prime est versée"
fin
