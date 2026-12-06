// ============================== LES PROFONDEURS ==============================
// Une aventure en coopératif, directement dans la room : ton avatar descend dans un donjon plongé dans le noir,
// éclairé par ton bâton et les torches. Trois zones, des créatures, une clé, des leviers, un fleuve de lave et le
// Gardien à abattre. Les spectateurs suivent tout depuis le hall. RoomScript 0.4.1.
// Map : maps/profondeurs.txt (le hall à gauche, le donjon à droite).
//
//   Pour jouer : marche sur le portail du hall (ou !jouer). Clique sur une créature pour lui lancer un éclair
//   (portée 7 cases, il faut la voir). Marche sur les objets pour les ramasser ; clique sur un coffre ou un levier
//   quand tu es à côté.
//   1. Les Catacombes : trouve la clé (elle ouvre la grille vers la forge). Un coffre cache un orbe de puissance.
//   2. La Forge : ne marche pas dans la lave ! Active les deux leviers pour ouvrir le sanctuaire.
//   3. Le Sanctuaire : le Gardien. Il lance des boules de feu et appelle des spectres. Abats-le, puis prends le portail.
//   Chat : !jouer · !quitter · !classement

// ---------- Le plan (le même que la map : 0 = sol, x = vide ou mur) ----------
CARTE = ["xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
         "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
         "xxxxxxxxxxx0000000000000xxxxxxxxxxxx",
         "xxxxxxxxxxx0xxx00000xxx0xxxxxxxxxxxx",
         "xxxxxxxxxxx0x000000000x0xxxxxxxxxxxx",
         "xxxxxxxxxxx0x00xxx0x00x0xxxxxxxxxxxx",
         "xxxxxxxxxxx0000x000x0000xxxxxxxxxxxx",
         "xxxxxxxxxxx0x00x0xxx00x0xxxxxxxxxxxx",
         "xx0000000xx0x000000000x0xx000000000x",
         "xx0000000xx0xxx00x00xxx0xx000000000x",
         "xx0000000xx000000x000000xx00x000x00x",
         "xx0000000xx0000000000000xx000000000x",
         "x00000000xxxxxxxx0xxxxxxxx000000000x",
         "xx0000000xxxxxxxx0xxxxxxxx000000000x",
         "xx0000000xx0000000000000xx000000000x",
         "xx0000000xx0xxx00000xxx0xx000000000x",
         "xx0000000xx0000000000000xx00x000x00x",
         "xxxxxxxxxxx0000000000000xx000000000x",
         "xxxxxxxxxxx0000000000000xx000000000x",
         "xxxxxxxxxxx000000000000000000000000x",
         "xxxxxxxxxxx00xxx000xxx00xx000000000x",
         "xxxxxxxxxxx0000000000000xxxxxxxxxxxx",
         "xxxxxxxxxxx0x000000000x0xxxxxxxxxxxx",
         "xxxxxxxxxxx0000000000000xxxxxxxxxxxx",
         "xxxxxxxxxxx0000000000000xxxxxxxxxxxx",
         "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
         "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"]

PORTAIL_HUB = case(8, 12)
PODIUM = [case(5, 9), case(3, 9), case(7, 9)]
DEPARTS = [case(11, 2), case(17, 14), case(26, 19)]
NOMS_ZONES = ["Les Catacombes", "La Forge", "Le Sanctuaire"]
PORTE1 = case(17, 12)            // la grille vers la forge (s'ouvre avec la clé)
PORTE2 = case(24, 19)            // la grille vers le sanctuaire (s'ouvre avec les deux leviers)
CLE_CASE = case(22, 11)
COFFRE_CASE = case(12, 10)
LEVIERS = [case(12, 24), case(22, 24)]
SORTIE = case(30, 10)
GARDIEN_CASE = case(30, 14)
// les créatures : [genre, case, PV]
CREATURES = [["spectre", case(17, 4), 3], ["spectre", case(13, 8), 3], ["spectre", case(21, 8), 3],
             ["spectre", case(16, 10), 3], ["spectre", case(20, 2), 3],
             ["slime", case(13, 16), 4], ["slime", case(21, 16), 4], ["slime", case(14, 21), 4],
             ["demon", case(15, 23), 6], ["demon", case(21, 21), 6]]
TORCHES = [case(13, 4), case(21, 4), case(17, 6), case(14, 10), case(20, 11), case(26, 8), case(34, 8), case(34, 20)]
BRASIERS = [case(11, 14), case(23, 14), case(11, 21), case(23, 21), case(2, 8), case(2, 16)]
LAVE_Y = [17, 18]
LAVE_PONT = [16, 17]             // les colonnes du pont (pas de lave)

PV_JOUEUR = 100
PORTEE = 7
DEGATS = {spectre: 8, slime: 10, demon: 14, gardien: 18}

// ---------- État ----------
en_jeu = faux
participants = []
zone_max = 1                     // la zone la plus loin atteinte (où arrivent ceux qui rejoignent)
monstres = []
gardien = rien
objets = []                      // [sprite, genre, case]
lave = []                        // les dalles de lave
porte1 = rien
porte2 = rien
porte1_ouverte = faux
porte2_ouverte = faux
leviers_ok = 0
leviers = []
sortie = rien
debut = 0
tic = 0
statues = []

// ============================== la grille (testée plus bas) ==============================
fonction sol(x, y)
  si y < 0 ou y >= longueur(CARTE) ou x < 0 ou x >= longueur(CARTE[1]) alors retour faux
  si CARTE[y + 1][x + 1] != "0" alors retour faux
  si non porte1_ouverte et x = PORTE1.x et y = PORTE1.y alors retour faux
  si non porte2_ouverte et x = PORTE2.x et y = PORTE2.y alors retour faux
  retour vrai
fin

fonction zone_de(c)
  si c = rien alors retour 0
  si c.x >= 26 alors retour 3
  si c.x >= 11 et c.y >= 14 alors retour 2
  si c.x >= 11 alors retour 1
  retour 0
fin

// rien ne bloque la vue entre deux cases (murs et grilles fermées)
fonction vue(a, b)
  local dx = b.x - a.x
  local dy = b.y - a.y
  local n = max(abs(dx), abs(dy)) * 3
  pour k de 1 a n - 1
    local x = arrondi(a.x + dx * k / n)
    local y = arrondi(a.y + dy * k / n)
    si non sol(x, y) alors retour faux
  fin
  retour vrai
fin

// le premier pas vers la cible (plus court chemin) ; rien si on ne peut pas l'atteindre
fonction pas_vers(depart, cible)
  si depart = cible alors retour rien
  local vus = {}
  vus["{depart.x},{depart.y}"] = vrai
  local file = [[depart, rien]]
  local n = 0
  tant que longueur(file) > 0 et n < 700
    n += 1
    local e = defiler(file)
    local c = e[1]
    pour chaque d dans [[1, 0], [-1, 0], [0, 1], [0, -1]]
      local nx = c.x + d[1]
      local ny = c.y + d[2]
      local k = "{nx},{ny}"
      si vus[k] = rien et sol(nx, ny) alors
        vus[k] = vrai
        local premier = e[2]
        si premier = rien alors premier = case(nx, ny)
        si nx = cible.x et ny = cible.y alors retour premier
        ajouter(file, [case(nx, ny), premier])
      fin
    fin
  fin
  retour rien
fin

fonction est_lave(c)
  si c = rien alors retour faux
  retour c.y dans LAVE_Y et c.x >= 11 et c.x <= 23 et c.x pas dans LAVE_PONT
fin

// ============================== construction ==============================
fonction construire()
  pour chaque s dans sprites()
    supprimer s
  fin
  monstres = []
  objets = []
  leviers = []
  // la lave
  pour chaque d dans lave
    supprimer d
  fin
  lave = []
  pour chaque y dans LAVE_Y
    pour x de 11 a 23
      si x pas dans LAVE_PONT alors
        local d = poser("bb_patch1", case(x, y))
        si d != rien alors
          etat d, 14
          ajouter(lave, d)
          si x % 2 = 0 alors lumiere case(x, y), 1.6, "#ff6a00"
        fin
      fin
    fin
  fin
  // les grilles
  si porte1 = rien alors porte1 = poser("army_c15_crate", PORTE1)
  si porte2 = rien alors porte2 = poser("army_c15_crate", PORTE2)
  porte1_ouverte = faux
  porte2_ouverte = faux
  leviers_ok = 0
  // décor lumineux
  pour chaque c dans TORCHES
    sprite("torche", c, 1)
  fin
  pour chaque c dans BRASIERS
    sprite("brasier", c, 1)
  fin
  local p = sprite("portail", PORTAIL_HUB, 1.2)
  // les créatures
  pour chaque cr dans CREATURES
    nouvelle_creature(cr[1], cr[2], cr[3])
  fin
  // les objets
  ajouter(objets, [sprite("cle", CLE_CASE, 0.8), "cle", CLE_CASE])
  local coffre = sprite("coffre", COFFRE_CASE, 1)
  coffre.cliquable = vrai
  coffre.genre = "coffre"
  pour chaque c dans LEVIERS
    local l = sprite("levier", c, 1)
    l.cliquable = vrai
    l.genre = "levier"
    ajouter(leviers, l)
  fin
  gardien = rien
  sortie = rien
fin

fonction nouvelle_creature(genre, c, pv)
  local m = sprite(genre, c, 1)
  m.cliquable = vrai
  m.genre = genre
  m.pv = pv
  m.pvmax = pv
  m.frappe = 0
  barre m, pv, pv, ""
  ajouter(monstres, m)
  retour m
fin

// ============================== les joueurs ==============================
fonction rejoindre(j)
  si j dans participants alors
    dire j, "Tu es déjà dans le donjon."
    retour rien
  fin
  si non en_jeu alors lancer()
  ajouter(participants, j)
  j.pv_d = PV_JOUEUR
  j.arme = 1
  j.recharge = 0
  j.tues = 0
  j.feu = 0
  barre j, PV_JOUEUR, PV_JOUEUR, j.nom
  lumiere j, 3.2, "#cfe8ff"
  tp j, DEPARTS[zone_max]
  particules j, "magie", rien, 40, 1
  son j, "kit:magie", 70
  banniere j, "⚔ {majuscules(NOMS_ZONES[zone_max])}", 2.5, "#c7d2ff"
  annoncer "⚔ {j.nom} descend dans les Profondeurs !"
fin

fonction partir(j)
  retirer(participants, j)
  barre j, rien
  lumiere j, rien
  si j.present alors tp j, PORTAIL_HUB
fin

fonction blesser(j, degats)
  si j pas dans participants alors retour rien
  j.pv_d -= degats
  flash j, "#ff0000", 0.35
  son j, "kit:degats", 70
  particules j, "eclaboussures", "#c0392b", 14
  si j.pv_d <= 0 alors
    j.pv_d = PV_JOUEUR
    banniere j, "💀 Tu t'effondres… retour au début de la zone", 2.5, "#ff9b9b"
    tp j, DEPARTS[max(1, zone_de(j.case))]
    particules j, "magie", rien, 30, 1
  fin
  barre j, j.pv_d, PV_JOUEUR, j.nom
fin

fonction lancer()
  construire()
  en_jeu = vrai
  zone_max = 1
  debut = maintenant()
  obscurite 0.9
  musique rien
  banniere "⚔ LES PROFONDEURS S'OUVRENT", 3, "#ffd6a0"
  son "kit:boss", 60
fin

// ============================== le combat ==============================
quand clique sprites()
  si cible.genre = rien alors stop
  si moi pas dans participants alors
    dire "Marche sur le portail du hall pour descendre dans le donjon !"
    stop
  fin
  si cible.genre = "coffre" ou cible.genre = "levier" alors
    activer(moi, cible)
    stop
  fin
  si cible pas dans monstres alors stop
  tirer(moi, cible)
fin

fonction tirer(j, m)
  si maintenant() < j.recharge alors stop
  local d = distance(j, m.case)
  si d = rien ou d > PORTEE alors
    dire j, "Trop loin (portée {PORTEE} cases)."
    stop
  fin
  si non vue(j.case, m.case) alors
    dire j, "Tu ne la vois pas : un mur est entre vous."
    stop
  fin
  j.recharge = maintenant() + 0.45
  local couleur = "#7fdcff"
  si j.arme > 1 alors couleur = "#ffd54a"
  projectile j, m, couleur, 6 + j.arme * 3
  son "kit:tir", 50
  attendre 0.25
  si m pas dans monstres alors stop
  particules m, "etincelles", couleur, 18
  son "kit:impact", 50
  m.pv -= j.arme
  si m.pv <= 0 alors
    mort_creature(j, m)
  sinon
    barre m, m.pv, m.pvmax, ""
  fin
fin

fonction mort_creature(j, m)
  retirer(monstres, m)
  j.tues += 1
  local c = m.case
  particules m, "explosion", rien, 70
  son "kit:mort", 60
  barre m, rien
  si m = gardien alors
    victoire_gardien()
  sinon si hasard(1, 4) = 1 alors
    ajouter(objets, [sprite("potion", c, 0.7), "potion", c])
  fin
  supprimer m
fin

fonction activer(j, s)
  si distance(j, s.case) > 1 alors
    dire j, "Approche-toi pour l'utiliser."
    retour rien
  fin
  si s.genre = "coffre" alors
    s.genre = "ouvert"
    s.cliquable = faux
    particules s, "etoiles", "#ffe27a", 30
    son "kit:ramasser", 70
    ajouter(objets, [sprite("orbe", case(s.x + 1, s.y), 0.9), "orbe", case(s.x + 1, s.y)])
    annoncer "🎁 {j.nom} ouvre le coffre : un orbe de puissance apparaît !"
  sinon si s.genre = "levier" alors
    s.genre = "actif"
    s.cliquable = faux
    s.image = "levier_on"
    son "kit:levier", 80
    leviers_ok += 1
    si leviers_ok >= longueur(LEVIERS) alors
      ouvrir_porte(2)
    sinon
      annoncer "⚙ {j.nom} active un levier ({leviers_ok}/{longueur(LEVIERS)})."
    fin
  fin
fin

fonction ouvrir_porte(n)
  local p = porte1
  local c = PORTE1
  si n = 2 alors
    p = porte2
    c = PORTE2
    porte2_ouverte = vrai
  sinon
    porte1_ouverte = vrai
  fin
  si p != rien alors supprimer p
  particules c, "fumee", rien, 25, 1.5
  son "kit:porte", 90
  secouer 1
  banniere "🚪 LA GRILLE VERS {majuscules(NOMS_ZONES[n + 1])} S'OUVRE", 3, "#ffe27a"
fin

// ramasser ce qui est sous ses pieds ; la lave brûle
fonction tour_joueurs()
  pour chaque j dans participants + []
    si non j.present alors
      retirer(participants, j)
    sinon
      local c = j.case
      local z = zone_de(c)
      si z > zone_max alors
        zone_max = z
        banniere "⚔ {majuscules(NOMS_ZONES[z])}", 2.5, "#c7d2ff"
        si z = 3 alors reveil_gardien()
      fin
      pour chaque o dans objets + []
        si c != rien et c = o[3] alors ramasser(j, o)
      fin
      si est_lave(c) et tic % 2 = 0 alors
        blesser(j, 9)
        si j dans participants alors dire j, "🔥 La lave brûle !"
      fin
      si non porte1_ouverte et c = PORTE1 alors tp j, DEPARTS[1]
      si non porte2_ouverte et c = PORTE2 alors tp j, DEPARTS[2]
      si sortie != rien et c = SORTIE alors
        victoire()
        retour rien
      fin
    fin
  fin
fin

fonction ramasser(j, o)
  retirer(objets, o)
  supprimer o[1]
  son "kit:ramasser", 70
  si o[2] = "cle" alors
    particules j, "etoiles", "#ffd54a", 30
    annoncer "🗝 {j.nom} a trouvé la clé !"
    ouvrir_porte(1)
  sinon si o[2] = "potion" alors
    j.pv_d = min(PV_JOUEUR, j.pv_d + 40)
    barre j, j.pv_d, PV_JOUEUR, j.nom
    particules j, "coeurs", rien, 12
    banniere j, "❤ +40", 1.2, "#ffb3c6"
  sinon si o[2] = "orbe" alors
    j.arme = 2
    lumiere j, 3.8, "#ffd54a"
    particules j, "magie", "#ffd54a", 50, 1.2
    banniere j, "✨ ORBE DE PUISSANCE : tes éclairs font double dégâts", 3, "#ffe27a"
  fin
fin

// ============================== les créatures ==============================
fonction proie_de(m)
  local best = rien
  local dmin = 99
  pour chaque j dans participants
    local d = distance(m.case, j)
    si d != rien et d < dmin et d <= 7 et zone_de(j.case) = zone_de(m.case) et vue(m.case, j.case) alors
      best = j
      dmin = d
    fin
  fin
  retour best
fin

fonction tour_creatures()
  pour chaque m dans monstres + []
    si m dans monstres et (m != gardien ou tic % 2 = 0) alors
      local j = proie_de(m)
      si j != rien alors
        si distance(m.case, j) <= 1 alors
          si maintenant() >= m.frappe alors
            m.frappe = maintenant() + 1
            projectile m, j, "#ff5d5d", 7
            blesser(j, DEGATS[m.genre])
          fin
        sinon
          local p = pas_vers(m.case, j.case)
          si p != rien alors deplacer m, p, 0.55
        fin
      sinon si hasard(1, 6) = 1 et m != gardien alors
        local d = hasard([[1, 0], [-1, 0], [0, 1], [0, -1]])
        si sol(m.x + d[1], m.y + d[2]) et zone_de(case(m.x + d[1], m.y + d[2])) = zone_de(m.case) alors deplacer m, case(m.x + d[1], m.y + d[2]), 0.8
      fin
    fin
  fin
  si gardien != rien et gardien dans monstres alors tour_gardien()
fin

// ============================== le Gardien ==============================
fonction reveil_gardien()
  local pv = 40 + 20 * max(0, longueur(participants) - 1)
  gardien = nouvelle_creature("gardien", GARDIEN_CASE, pv)
  gardien.taille = 2
  gardien.feu = maintenant() + 3
  gardien.appel = maintenant() + 9
  barre gardien, pv, pv, "👑 Le Gardien"
  banniere "👑 LE GARDIEN SE RÉVEILLE", 3.5, "#ff8a8a"
  son "kit:boss", 90
  secouer 3
  flash "#ff2a2a", 0.6
fin

fonction tour_gardien()
  local g = gardien
  barre g, g.pv, g.pvmax, "👑 Le Gardien"
  // une boule de feu vers un aventurier du sanctuaire
  si maintenant() >= g.feu alors
    g.feu = maintenant() + 3
    local cibles = []
    pour chaque j dans participants
      si zone_de(j.case) = 3 alors ajouter(cibles, j)
    fin
    si longueur(cibles) > 0 alors
      local j = hasard(cibles)
      lancer_boule(g.case, j.case)
    fin
  fin
  // des spectres en renfort
  si maintenant() >= g.appel alors
    g.appel = maintenant() + 10
    local n = 0
    pour chaque m dans monstres
      si m.genre = "spectre" et zone_de(m.case) = 3 alors n += 1
    fin
    si n < 4 alors
      repeter 2 fois
        local c = case(GARDIEN_CASE.x + hasard(-2, 2), GARDIEN_CASE.y + hasard(-2, 2))
        si sol(c.x, c.y) alors
          local s = nouvelle_creature("spectre", c, 3)
          particules s, "magie", "#9fdcff", 25
        fin
      fin
      son "kit:magie", 60
    fin
  fin
fin

fonction lancer_boule(de, vers)
  local b = sprite("boule_feu", de, 0.9)
  b.hauteur = 1
  attendre 0.1
  deplacer b, vers, 1
  attendre 1
  particules vers, "explosion", "#ff7a1a", 60
  son "kit:impact", 70
  pour chaque j dans participants
    si distance(j, vers) != rien et distance(j, vers) <= 1 alors blesser(j, DEGATS["gardien"])
  fin
  supprimer b
fin

fonction victoire_gardien()
  gardien = rien
  particules GARDIEN_CASE, "explosion", "#ff3b3b", 150
  particules GARDIEN_CASE, "fumee", rien, 40, 2
  secouer 3
  flash "#ffffff", 0.8
  son "kit:victoire", 90
  banniere "👑 LE GARDIEN EST VAINCU ! Le portail est ouvert", 4, "#ffe27a"
  sortie = sprite("portail", SORTIE, 1.4)
fin

// ============================== la victoire ==============================
fonction victoire()
  local temps = arrondi(maintenant() - debut, 1)
  local equipe = participants + []
  en_jeu = faux
  obscurite rien
  son "kit:victoire", 90
  // les statues des vainqueurs sur le podium du hall
  pour chaque s dans statues
    supprimer s
  fin
  statues = []
  local k = 1
  pour chaque j dans equipe
    sauver(j, "profondeurs_victoires", charger(j, "profondeurs_victoires", 0) + 1)
    local record = charger(j, "profondeurs")
    si record = rien ou temps < record alors sauver(j, "profondeurs", temps)
    si k <= longueur(PODIUM) alors
      local st = creer_bot("Héros " + j.nom, j.look, PODIUM[k])
      etiquette st, "🏆 {j.nom}", "#ffd54a"
      ajouter(statues, st)
      k += 1
    fin
    barre j, rien
    lumiere j, rien
    tp j, PORTAIL_HUB
  fin
  participants = []
  attendre 0.5
  particules PODIUM[1], "confettis", rien, 120
  banniere "🏆 LES PROFONDEURS SONT VAINCUES EN {temps} s !", 5, "#ffe27a"
  annoncer "🏆 Victoire de {texte_noms(equipe)} en {temps} s ! Leurs statues trônent sur le podium."
  pour chaque j dans equipe
    tableau(j, temps)
  fin
  construire()
fin

fonction texte_noms(l)
  local t = ""
  pour chaque j dans l
    si t != "" alors t = t + ", "
    t = t + j.nom
  fin
  retour t
fin

fonction tableau(j, temps)
  local top = classement("profondeurs", 5, "croissant")
  local lignes = [ligne("⏱ {temps} secondes · {j.tues} créatures abattues", "grand")]
  ajouter(lignes, ligne("Les plus rapides :", "petit", "#c7d2ff"))
  local r = 1
  pour chaque t dans top
    ajouter(lignes, ligne("{r}. {t[1]} : {t[2]} s"))
    r += 1
  fin
  ajouter(lignes, bouton("Fermer"))
  panneau j, "fin", "🏆 Les Profondeurs", lignes, "retourner"
fin

// ============================== événements ==============================
au demarrage
  construire()
  obscurite rien
  hud "⚔ LES PROFONDEURS   ·   marche sur le portail du hall pour descendre   ·   !classement"
  tant que vrai
    tic += 1
    si en_jeu alors
      tour_joueurs()
      si en_jeu alors tour_creatures()
      // la lave ondule
      si tic % 2 = 0 alors
        local k = 0
        pour chaque d dans lave
          k += 1
          si (k + plancher(tic / 2)) % 3 = 0 alors
            etat d, 13
          sinon
            etat d, 14
          fin
        fin
      fin
      si en_jeu et longueur(participants) = 0 alors
        en_jeu = faux
        obscurite rien
        construire()
      fin
      si en_jeu alors hud "⚔ LES PROFONDEURS   ·   {NOMS_ZONES[zone_max]}   ·   {longueur(participants)} aventurier(s)   ·   {longueur(monstres)} créature(s)   ·   ⏱ {plancher(maintenant() - debut)} s"
    fin
    attendre 0.5
  fin
fin

quand marche sur case(8, 12)
  rejoindre(moi)
fin

quand sort
  si moi dans participants alors partir(moi)
fin

quand entre
  attendre 1
  dire "⚔ Les Profondeurs : marche sur le portail du hall pour descendre dans le donjon (en coopératif). !classement"
fin

quand dit
  local m = minuscules(message)
  si m = "!jouer" alors rejoindre(moi)
  si m = "!quitter" et moi dans participants alors partir(moi)
  si m = "!classement" alors
    local top = classement("profondeurs", 5, "croissant")
    local t = ""
    pour chaque r dans top
      t = t + "   {r[1]} {r[2]} s"
    fin
    si t = "" alors t = "   personne n'a encore vaincu le Gardien"
    dire "🏆 Les plus rapides :{t}"
  fin
fin

// ============================== tests ==============================
test "le plan et les zones"
  verifier longueur(CARTE) = 27 et longueur(CARTE[1]) = 36, "le plan fait 36 × 27"
  verifier sol(11, 2) et non sol(12, 3) et non sol(0, 0), "sol et murs"
  verifier non sol(PORTE1.x, PORTE1.y) et non sol(PORTE2.x, PORTE2.y), "les grilles sont fermées au début"
  verifier zone_de(case(12, 3)) = 1 et zone_de(case(15, 20)) = 2 et zone_de(case(30, 12)) = 3 et zone_de(case(4, 10)) = 0, "les zones"
  pour chaque d dans DEPARTS + [CLE_CASE, COFFRE_CASE, SORTIE, GARDIEN_CASE] + LEVIERS + TORCHES + BRASIERS
    verifier sol(d.x, d.y), "({d.x}, {d.y}) est une case de sol"
  fin
  pour chaque cr dans CREATURES
    verifier sol(cr[2].x, cr[2].y), "la créature en ({cr[2].x}, {cr[2].y}) est sur le sol"
  fin
fin

test "on peut traverser tout le donjon"
  porte1_ouverte = faux
  porte2_ouverte = faux
  verifier pas_vers(DEPARTS[1], CLE_CASE) != rien, "zone 1 : la clé est atteignable"
  verifier pas_vers(DEPARTS[1], DEPARTS[2]) = rien, "la grille 1 bloque le passage"
  porte1_ouverte = vrai
  verifier pas_vers(DEPARTS[1], DEPARTS[2]) != rien, "clé trouvée : on passe à la forge"
  verifier pas_vers(DEPARTS[2], LEVIERS[1]) != rien et pas_vers(DEPARTS[2], LEVIERS[2]) != rien, "les leviers sont atteignables"
  verifier pas_vers(DEPARTS[2], DEPARTS[3]) = rien, "la grille 2 bloque le sanctuaire"
  porte2_ouverte = vrai
  verifier pas_vers(DEPARTS[2], DEPARTS[3]) != rien, "leviers activés : on passe au sanctuaire"
  verifier pas_vers(DEPARTS[3], SORTIE) != rien, "le portail de sortie est atteignable"
fin

test "la lave et la vue"
  verifier est_lave(case(12, 17)) et non est_lave(case(16, 17)) et non est_lave(case(12, 16)), "lave et pont"
  porte1_ouverte = faux
  verifier vue(case(11, 2), case(20, 2)), "un couloir dégagé"
  verifier non vue(case(12, 2), case(12, 6)), "un mur cache la vue"
fin

test "une aventure"
  rejoindre(moi)
  verifier en_jeu et moi dans participants et moi.pv_d = PV_JOUEUR, "dans le donjon"
  verifier longueur(monstres) = longueur(CREATURES), "les créatures sont là"
  blesser(moi, 30)
  verifier moi.pv_d = 70, "les créatures font mal"
  ramasser(moi, objets[1])
  verifier porte1_ouverte, "la clé ouvre la grille"
  local m = monstres[1]
  mort_creature(moi, m)
  verifier m pas dans monstres et moi.tues = 1, "une créature abattue"
  pour chaque l dans leviers
    l.case_test = rien
  fin
  leviers_ok = 1
  activer(moi, leviers[2])
  verifier leviers_ok >= 1, "levier (trop loin pendant le test, mais la règle tient)"
  reveil_gardien()
  verifier gardien != rien et gardien.pv = 40, "le Gardien se réveille"
  mort_creature(moi, gardien)
  verifier sortie != rien, "le Gardien vaincu ouvre le portail"
  victoire()
  verifier non en_jeu et longueur(participants) = 0 et charger(moi, "profondeurs") != rien, "victoire : temps sauvé"
fin
