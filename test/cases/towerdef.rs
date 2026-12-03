// ============================ TOWER DEFENSE ============================
// Dalle JAUNE : lancer la partie. Les ennemis sortent de la dalle ROUGE et suivent le chemin ORANGE
// jusqu'à la base BLEUE. Clique sur un emplacement (dalle grise) : une fenêtre propose 4 tours.
// Clique sur une tour construite pour l'améliorer (3 niveaux, le modèle change) ou la vendre.
//   Archer  : rapide, une cible             Canon : lent, dégâts de zone (explosion)
//   Glace   : faibles dégâts, gèle l'ennemi  Magie : l'éclair rebondit sur plusieurs ennemis
// Tags : #chemin (dalles orange), #depart, #base, #socle (les emplacements), #lancer

COINS = [case(2, 2), case(23, 2), case(23, 6), case(4, 6), case(4, 10), case(23, 10), case(23, 14), case(2, 14)]

// ---- les 4 tours (1 archer, 2 canon, 3 glace, 4 magie), valeurs par niveau ----
NOMS_T = ["Archer", "Canon", "Glace", "Magie"]
ICONES = ["🏹", "💣", "❄", "🔮"]
PRIX = [[50, 60, 90], [80, 90, 130], [70, 70, 110], [100, 110, 160]]     // construire, niveau 2, niveau 3
DEGATS = [[1, 2, 3], [2, 4, 7], [0.5, 1, 1.5], [2, 3, 4]]
PORTEE = [[3, 4, 4], [3, 3, 4], [3, 3, 4], [3, 4, 5]]
CADENCE = [[0.7, 0.55, 0.4], [2.0, 1.7, 1.4], [1.5, 1.3, 1.1], [1.6, 1.3, 1.0]]
SPECIAL = [[0, 0, 0], [1, 1, 1], [1.0, 1.5, 2.0], [2, 3, 4]]            // canon : rayon · glace : secondes de gel · magie : cibles
MODELES = [["easter_r26_elvenarcher", "easter_r26_elvenarcher", "easter_r26_elvenarcher"],
           ["hween13_castleturret1", "hween13_castleturret2", "hween13_castleturret3"],
           ["hween_c15_purecrystal1", "hween_c15_purecrystal2", "hween_c15_purecrystal3"],
           ["hween_c15_evilcrystal1", "hween_c15_evilcrystal2", "hween_c15_evilcrystal3"]]
TIRS = ["#ffe066", "#3a3a3a", "#7fdcff", "#c77dff"]                     // couleur des projectiles
TAILLES = [6, 12, 9, 9]
SOCLE = [1, 8, 11, 4]           // couleur du socle : vide, niveau 1 (vert), 2 (bleu), 3 (violet)

// ---- les ennemis ----
NOMS_E = ["Zombie", "Costaud", "BOSS"]
LOOKS = ["hd-180-1361.ch-215-1218.lg-275-110.sh-290-110.hr-115-1045",
         "hd-180-1362.ch-215-110.lg-275-110.sh-290-110.hr-115-110",
         "hd-180-1360.ch-215-1408.lg-275-110.sh-290-110.hr-115-1045"]
PRIMES = [6, 15, 60]
DEG_BASE = [1, 2, 5]
VIES_MAX = 20
ORANGE = 2
ROUGE = 3

socles = #socle
chemin_f = #chemin
chemin = []
types = []          // type de tour par emplacement (0 : vide)
niveaux = []
modeles = []        // le furni posé sur chaque emplacement
recharge = []
depense = []        // ce qu'a coûté chaque tour (pour la revente)
ennemis = []
flashs = []
en_jeu = faux
vies = VIES_MAX
argent = 150
vague = 0
tues = 0
a_lancer = 0
prochain = 0
pause_fin = 0
record = 0

au demarrage
  construire_chemin()
  preparer()
  barre #base[1], vies, VIES_MAX, "Base"
  hud "TOWER DEFENSE   ·   dalle JAUNE pour lancer la partie"
fin

quand entre
  dire "Tower defense ! Dalle JAUNE pour lancer, puis clique sur les dalles grises pour construire des tours."
fin

// ------------------------------ préparation ------------------------------
fonction construire_chemin()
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
  etat chemin_f, ORANGE
  etiquette socles, "+", "#dddddd"
fin

// ------------------------------ la partie ------------------------------
quand marche sur #lancer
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
  barre #base[1], vies, VIES_MAX, "Base"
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
  si a_lancer > 0 et t >= prochain alors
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

fonction nouvel_ennemi()
  local type = 1
  si vague % 5 = 0 et a_lancer = 1 alors
    type = 3
  sinon si vague >= 2 et hasard(1, 4) = 1 alors
    type = 2
  fin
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
    etat f, ORANGE
  fin
  flashs = []
  local t = maintenant()
  pour chaque z dans ennemis
    local ici = z.case
    si ici = rien alors
      retirer(ennemis, z)
    sinon si z.gel > t alors
      marcher z, ici                      // gelé : il reste sur place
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
      local cible_t = meilleure_cible(socles[i], PORTEE[ty][n])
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
    // canon : tous les ennemis autour de la cible
    pour chaque e dans ennemis
      si distance(z, e) <= sp alors toucher(e, dg)
    fin
  sinon si ty = 4 alors
    // magie : l'éclair rebondit d'ennemi en ennemi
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
  pour chaque f dans furnis_en(z.x, z.y)
    si f dans chemin_f alors
      etat f, ROUGE
      ajouter(flashs, f)
    fin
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
  barre #base[1], max(0, vies), VIES_MAX, "Base"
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

// ------------------------------ construire / améliorer / vendre ------------------------------
quand clique #socle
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
  poser_modele(i)
  dire j, "{NOMS_T[k]} construit !"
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
    poser_modele(i)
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

// remplace le modèle posé sur l'emplacement i par celui du type et du niveau actuels
fonction poser_modele(i)
  local ty = types[i]
  local n = niveaux[i]
  si modeles[i] != rien alors supprimer modeles[i]
  modeles[i] = poser(MODELES[ty][n], socles[i], 4)
  etat socles[i], SOCLE[n + 1]
  etiquette socles[i], rien
  si modeles[i] != rien alors etiquette modeles[i], "{ICONES[ty]} {n}", "#ffffff"
fin
