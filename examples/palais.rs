// ============================== LE PALAIS DES MERVEILLES ==============================
// La vitrine de RoomScript : une room, sept attractions, toutes les possibilités du langage.
// Map : maps/palais.txt (le sol à gauche, l'écran géant de 16 × 10 dalles à droite). RoomScript 0.3.1.
//
//   En entrant : un panneau d'accueil avec ton portrait, tes visites (sauvées) et les attractions.
//   Les dalles de couleur du hall lancent les attractions (ou les boutons du panneau) :
//     🎆 Spectacle     la nuit tombe, musique, feux d'artifice (sprites qui montent et explosent)
//     🎭 Cabine        des costumes (portraits cliquables), ton clone, porter la tenue d'un autre joueur
//     ⚔ Arène          un golem (bot) à abattre en cliquant dessus : tirs, barre de vie, record chronométré
//     🔮 Oracle        un quiz en cartes, ton meilleur score sauvé, classement de la room
//     🌸 Jardin        clique sur le sol du jardin pour planter des fleurs ; des papillons volent
//     💎 Trésor        un diamant caché, visible par toi seul : à trouver !
//     📖 Collection    les 6 badges à gagner (sauvés : ils restent d'une visite à l'autre)
//   L'écran géant : un plasma animé et le nom du palais qui défile, calculés en direct.
//   Chat : !menu · !collection

// ---------- La carte ----------
SOL = zone(2, 2, 25, 24)
ECRAN_X = 28                    // l'écran géant (dalles Banzai)
ECRAN_Y = 4
EW = 16
EH = 10
JARDIN = zone(10, 16, 17, 24)
J_X1 = 10                       // (les bords du jardin, pour tirer une case au hasard)
J_X2 = 17
J_Y1 = 16
J_Y2 = 24
ARENE = zone(19, 15, 25, 24)
CIEL_X1 = 11                    // là où partent les feux d'artifice
CIEL_X2 = 24
CIEL_Y1 = 3
CIEL_Y2 = 11
PLACE_GOLEM = case(22, 19)
ENTREE = case(4, 13)

// les attractions : [clé, nom, emoji, couleur, case de la dalle, case où l'on arrive, explication]
ATTRACTIONS = [
  ["spectacle", "Spectacle", "🎆", "#a66bdc", case(4, 4), case(14, 9), "La nuit tombe, la musique monte, le ciel s'illumine."],
  ["cabine", "Cabine d'essayage", "🎭", "#e67e22", case(4, 8), case(6, 8), "Costumes, clone, échange de tenues."],
  ["arene", "Arène", "⚔", "#e74c3c", case(4, 16), case(18, 18), "Abats le golem le plus vite possible."],
  ["oracle", "Oracle", "🔮", "#5dade2", case(4, 20), case(6, 20), "Un quiz en cartes. Ton record est gardé."],
  ["jardin", "Jardin", "🌸", "#2ecc71", case(9, 22), case(9, 20), "Clique sur le sol du jardin pour planter."],
  ["tresor", "Trésor", "💎", "#f1c40f", case(4, 23), case(6, 23), "Un diamant que toi seul vois. Trouve-le !"]]

// ---------- Couleurs (dalles Banzai) ----------
PLASMA = [11, 10, 7, 8, 4, 5, 3, 9]
C_TEXTE = 13
C_NOIR = 0

// ---------- Le texte de l'écran : une police 3 × 5 ----------
FONTE = {A: ["###", "#.#", "###", "#.#", "#.#"], P: ["###", "#.#", "###", "#..", "#.."], L: ["#..", "#..", "#..", "#..", "###"],
         I: ["###", ".#.", ".#.", ".#.", "###"], S: ["###", "#..", "###", "..#", "###"], D: ["##.", "#.#", "#.#", "#.#", "##."],
         E: ["###", "#..", "##.", "#..", "###"], M: ["#.#", "###", "###", "#.#", "#.#"], R: ["##.", "#.#", "##.", "#.#", "#.#"],
         V: ["#.#", "#.#", "#.#", "#.#", ".#."], B: ["##.", "#.#", "##.", "#.#", "##."], N: ["#.#", "###", "###", "###", "#.#"],
         U: ["#.#", "#.#", "#.#", "#.#", "###"], O: ["###", "#.#", "#.#", "#.#", "###"], T: ["###", ".#.", ".#.", ".#.", ".#."],
         C: ["###", "#..", "#..", "#..", "###"], H: ["#.#", "#.#", "###", "#.#", "#.#"], G: ["###", "#..", "#.#", "#.#", "###"]}
MESSAGE = "PALAIS DES MERVEILLES   BIENVENUE   "

// ---------- Les costumes de la cabine ----------
COSTUMES = [["Zombie", "hd-180-1361.ch-215-1218.lg-275-110.sh-290-110.hr-115-1045"],
            ["Fantôme", "hd-180-1370.ch-215-1408.lg-275-1408.sh-290-1408.hr-115-1408"],
            ["Chevalier", "hd-180-1.ch-215-1320.lg-275-1320.sh-290-110.hr-115-110"],
            ["Diable", "hd-180-1360.ch-215-1408.lg-275-110.sh-290-110.hr-115-1045"]]

// ---------- L'oracle ----------
QUESTIONS = [["Combien de pattes a une araignée ?", ["6", "8", "10"], 2],
             ["Quelle planète est la plus proche du Soleil ?", ["Vénus", "Mars", "Mercure"], 3],
             ["Combien font 7 × 8 ?", ["54", "56", "64"], 2],
             ["Quel est le plus grand océan ?", ["Pacifique", "Atlantique", "Indien"], 1],
             ["Combien de côtés a un hexagone ?", ["5", "6", "8"], 2],
             ["Quelle couleur obtient-on avec du bleu et du jaune ?", ["Vert", "Violet", "Orange"], 1],
             ["Combien de minutes dans une journée ?", ["1 440", "1 200", "3 600"], 1],
             ["Quel animal est le plus rapide ?", ["Lion", "Guépard", "Cheval"], 2]]

// ---------- État ----------
dalles = []                     // les dalles des attractions (dans l'ordre d'ATTRACTIONS)
ecran = []
ecran_vu = []
colonnes_msg = []               // le message, colonne par colonne (5 cases de haut)
defilement = 0
fleurs = []
papillons = []
golem = rien
golem_debut = 0
golem_combattant = rien
spectacle_en_cours = faux
clones = {}
tresors = {}
quiz = {}                       // id du joueur → [questions tirées, n° de la question, score]

// ============================== outils ==============================
fonction attraction(cle)
  pour chaque a dans ATTRACTIONS
    si a[1] = cle alors retour a
  fin
  retour rien
fin

// les badges d'un joueur (un dictionnaire sauvé : spectacle, cabine…)
fonction badges(j)
  retour charger(j, "badges", {})
fin

fonction gagner_badge(j, cle)
  local b = badges(j)
  si b[cle] = vrai alors retour rien
  b[cle] = vrai
  sauver(j, "badges", b)
  local a = attraction(cle)
  banniere j, "🏅 BADGE : {majuscules(a[2])} !", 2.5, "#ffe27a"
  particules j, "confettis"
  son_si(j, "son:lg_cloche", 60)
  local n = longueur(cles(b))
  si n = longueur(ATTRACTIONS) alors
    banniere j, "👑 TU AS TOUS LES BADGES !", 4, "#ffd54a"
    annoncer "👑 {j.nom} a réuni les {n} badges du Palais des Merveilles !"
  fin
fin

// un son de la bibliothèque, s'il existe (j = rien : toute la room)
fonction son_si(j, nom, volume)
  si non existe_media(nom) alors retour rien
  si j = rien alors
    son nom, volume
  sinon
    son j, nom, volume
  fin
fin

// ============================== accueil et collection ==============================
fonction accueil(j)
  local visites = charger(j, "visites", 0)
  local b = badges(j)
  local cartes = []
  pour chaque a dans ATTRACTIONS
    local etat_b = ""
    si b[a[1]] = vrai alors etat_b = "✅ "
    ajouter(cartes, bouton(carte(etat_b + a[2], a[3], a[7], a[4])))
  fin
  panneau j, "accueil", "🏰 Le Palais des Merveilles", [
    rangee([avatar(j, j.nom), ligne("Bienvenue, {j.nom} !\nC'est ta visite n°{visites}.\nBadges : {longueur(cles(b))}/{longueur(ATTRACTIONS)}", "grand")]),
    ligne("Choisis une attraction (ou marche sur les dalles de couleur du hall) :", "petit", "#c7d2ff"),
    rangee(cartes),
    bouton("📖 Ma collection", "#8e44ad")
  ], "large retourner"
fin

quand choisit "accueil"
  si choix >= 1 et choix <= longueur(ATTRACTIONS) alors
    aller(moi, ATTRACTIONS[choix][1])
  sinon si choix = longueur(ATTRACTIONS) + 1 alors
    collection(moi)
  fin
fin

fonction collection(j)
  local b = badges(j)
  local cartes = []
  pour chaque a dans ATTRACTIONS
    si b[a[1]] = vrai alors
      ajouter(cartes, carte(a[2], a[3], "obtenu ✅", a[4]))
    sinon
      ajouter(cartes, carte("???", "🔒", "à découvrir", "#555b70"))
    fin
  fin
  panneau j, "collection", "📖 Ta collection ({longueur(cles(b))}/{longueur(ATTRACTIONS)})", [rangee(cartes), bouton("Fermer")], "large retourner"
fin

fonction aller(j, cle)
  local a = attraction(cle)
  si a = rien alors retour rien
  tp j, a[6]
  lancer_attraction(j, cle)
fin

fonction lancer_attraction(j, cle)
  si cle = "spectacle" alors spectacle(j)
  si cle = "cabine" alors cabine(j)
  si cle = "arene" alors arene(j)
  si cle = "oracle" alors oracle(j)
  si cle = "jardin" alors
    dire j, "🌸 Clique sur le sol du jardin (à droite de la dalle verte) pour planter des fleurs !"
    gagner_badge(j, "jardin")
  fin
  si cle = "tresor" alors cacher_tresor(j)
fin

// ============================== 🎆 le spectacle ==============================
fonction spectacle(j)
  si spectacle_en_cours alors
    dire j, "Le spectacle est en cours : regarde le ciel !"
    retour rien
  fin
  spectacle_en_cours = vrai
  gagner_badge(j, "spectacle")
  voile "#050818", 0.75, 2
  meteo "neige", 1
  banniere "🎆 LE SPECTACLE COMMENCE", 3, "#e8d0ff"
  si existe_media("son:lg_nuit") alors musique "son:lg_nuit", 45
  attendre 2.5
  pour k de 1 a 12
    fusee(hasard(["🎆", "🎇", "✨", "🌟"]))
    attendre 0.7
  fin
  // le bouquet final
  pour k de 1 a 6
    fusee("🎆")
  fin
  attendre 1.2
  flash "#ffffff", 0.8
  secouer 1
  banniere "✨ BRAVO ✨", 2.5, "#fff3c4"
  attendre 2
  musique rien
  meteo rien
  voile rien, 2
  spectacle_en_cours = faux
fin

// une fusée : un sprite qui monte, puis explose
fonction fusee(icone)
  local depart = case(hasard(CIEL_X1, CIEL_X2), hasard(CIEL_Y1, CIEL_Y2))
  local f = sprite("🔸", depart, 0.6)
  attendre 0.15                 // le temps que les joueurs la voient au sol, puis elle monte
  f.hauteur = 6
  deplacer f, depart, 1
  attendre 1
  local couleur = hasard(["#ff6b6b", "#ffe066", "#7ee787", "#6cb6ff", "#c77dff"])
  f.image = icone
  f.taille = 2.5
  particules f, "explosion", couleur, 90
  particules f, "etincelles", "#ffffff", 30
  flash couleur, 0.3
  son_si(rien, "son:lg_cloche", 25)
  attendre 0.8
  supprimer f
fin

// ============================== 🎭 la cabine d'essayage ==============================
fonction cabine(j)
  gagner_badge(j, "cabine")
  local portraits = []
  pour chaque c dans COSTUMES
    ajouter(portraits, bouton(avatar(c[2], c[1])))
  fin
  local autres = []
  j.autres = []
  pour chaque p dans joueurs
    si p != j et longueur(autres) < 5 alors
      ajouter(autres, bouton(avatar(p, p.nom)))
      ajouter(j.autres, p)
    fin
  fin
  local items = [ligne("Choisis un costume (il ne dure que le temps de ta visite) :"), rangee(portraits)]
  si longueur(autres) > 0 alors
    ajouter(items, ligne("…ou porte la tenue d'un autre joueur :"))
    ajouter(items, rangee(autres))
  fin
  ajouter(items, rangee([bouton("👥 Mon clone", "#2980b9"), bouton("🔄 Mon vrai look", "#555b70")]))
  panneau j, "cabine", "🎭 La cabine d'essayage", items, "large"
fin

quand choisit "cabine"
  local nc = longueur(COSTUMES)
  local na = longueur(moi.autres)
  si choix >= 1 et choix <= nc alors
    costume moi, COSTUMES[choix][2]
    particules moi, "magie", rien, 40, 1.2
    flash moi, "#e67e22", 0.4
    dire "🎭 Costume « {COSTUMES[choix][1]} » !"
  sinon si choix > nc et choix <= nc + na alors
    local p = moi.autres[choix - nc]
    costume moi, p.look
    dire "🎭 Tu portes la tenue de {p.nom} !"
  sinon si choix = nc + na + 1 alors
    basculer_clone(moi)
  sinon si choix = nc + na + 2 alors
    costume moi, rien
    dire "Tu as retrouvé ton vrai look."
  fin
fin

fonction basculer_clone(j)
  local c = clones[j.id]
  si c != rien alors
    supprimer c
    clones[j.id] = rien
    retour rien
  fin
  local lieu = j.case
  si lieu = rien alors lieu = ENTREE
  clones[j.id] = creer_bot(j.nom + " (clone)", j.look, lieu)
  etiquette clones[j.id], "👥", "#9ecbff"
  dire j, "👥 Ton clone te suit partout ! (re-clique « Mon clone » pour le renvoyer)"
fin

// ============================== ⚔ l'arène ==============================
fonction arene(j)
  si golem != rien et golem.present alors
    dire j, "Un combat est en cours : clique sur le golem pour aider !"
    retour rien
  fin
  golem = creer_bot("Golem", "hd-180-1362.ch-215-1320.lg-275-110.sh-290-110.hr-115-110", PLACE_GOLEM)
  golem.pv = 30
  golem.pvmax = 30
  golem_debut = maintenant()
  golem_combattant = j
  barre golem, 30, 30, "👹 Golem"
  banniere "⚔ UN GOLEM APPARAÎT !", 2, "#ff9b9b"
  secouer 2
  son_si(rien, "son:lg_hurlement", 70)
  dire j, "⚔ Clique sur le golem pour lui lancer des boules de feu !"
fin

quand clique bots()
  si cible = golem et golem != rien alors
    frapper_golem(moi)
  sinon si cible = clones[moi.id] alors
    dire "👥 C'est ton clone !"
  fin
fin

fonction frapper_golem(j)
  si golem = rien ou golem.pv <= 0 alors retour rien
  local degats = hasard(2, 4)
  projectile j, golem, "#ff7a00", 10
  particules golem, "etincelles", "#ffb36b", 18
  golem.pv -= degats
  si golem.pv <= 0 alors
    golem.pv = 0
    local temps = arrondi(maintenant() - golem_debut, 1)
    projectile j, golem, "#ffd54a", 30, vrai
    particules golem, "explosion", rien, 140
    si golem.case != rien alors particules golem.case, "fumee", rien, 30, 3
    barre golem, rien
    flash "#ffb36b", 0.5
    secouer 3
    banniere "🏆 GOLEM VAINCU EN {temps} s !", 3, "#ffe27a"
    gagner_badge(j, "arene")
    local record = charger(j, "arene")
    si record = rien ou temps < record alors
      sauver(j, "arene", temps)
      dire j, "⏱ Nouveau record personnel : {temps} s !"
    fin
    attendre 0.6
    supprimer golem
    golem = rien
  sinon
    barre golem, golem.pv, golem.pvmax, "👹 Golem"
    // le golem riposte
    si hasard(1, 3) = 1 alors projectile golem, j, "#7a1fa2", 8
  fin
fin

// ============================== 🔮 l'oracle ==============================
fonction oracle(j)
  quiz[j.id] = [prendre(melanger(QUESTIONS), 4), 1, 0]
  question(j)
fin

fonction question(j)
  local q = quiz[j.id]
  si q = rien alors retour rien
  local n = q[2]
  si n > longueur(q[1]) alors
    fin_quiz(j)
    retour rien
  fin
  local qq = q[1][n]
  local reponses = []
  local couleurs = ["#5dade2", "#a66bdc", "#e67e22"]
  pour k de 1 a longueur(qq[2])
    ajouter(reponses, bouton(carte(qq[2][k], hasard(["🔮", "✨", "🌙", "⭐"]), "", couleurs[k])))
  fin
  panneau j, "oracle", "🔮 L'Oracle · question {n}/{longueur(q[1])}", [ligne(qq[1], "grand"), rangee(reponses), minuteur(20), jauge(q[3], longueur(q[1]), "Bonnes réponses", "#2ecc71")], "large fixe"
fin

quand choisit "oracle"
  local q = quiz[moi.id]
  si q = rien ou choix < 1 alors stop
  local qq = q[1][q[2]]
  si choix = qq[3] alors
    q[3] += 1
    flash moi, "#2ecc71", 0.3
    dire "✅ Bonne réponse !"
  sinon
    flash moi, "#e74c3c", 0.3
    dire "❌ C'était « {qq[2][qq[3]]} »."
  fin
  q[2] += 1
  attendre 0.6
  question(moi)
fin

fonction fin_quiz(j)
  local q = quiz[j.id]
  local score = q[3]
  quiz[j.id] = rien
  gagner_badge(j, "oracle")
  local record = charger(j, "oracle", 0)
  si score > record alors sauver(j, "oracle", score)
  local top = classement("oracle", 5)
  local lignes = [ligne("Ton score : {score}/{longueur(q[1])}", "titre"), ligne("Les meilleurs de la room :", "petit", "#c7d2ff")]
  local rang = 1
  pour chaque t dans top
    ajouter(lignes, ligne("{rang}. {t[1]} : {t[2]}"))
    rang += 1
  fin
  ajouter(lignes, bouton("Rejouer", "#5dade2"))
  ajouter(lignes, bouton("Fermer", "#555b70"))
  panneau j, "oracle_fin", "🔮 L'Oracle a parlé", lignes
fin

quand choisit "oracle_fin"
  si choix = 1 alors oracle(moi)
fin

// ============================== 🌸 le jardin ==============================
quand clique case
  si cible dans JARDIN alors planter(moi, cible)
fin

fonction planter(j, c)
  si longueur(fleurs) >= 80 alors
    local vieille = defiler(fleurs)
    supprimer vieille
  fin
  ajouter(fleurs, sprite(hasard(["🌸", "🌷", "🌻", "🌹", "🌼", "🍀"]), c, hasard(8, 13) / 10))
  particules c, "etoiles", "#b6ffb0", 10
  sauver(j, "fleurs", charger(j, "fleurs", 0) + 1)
fin

fonction envoler_papillons()
  pour chaque p dans papillons
    si hasard(1, 2) = 1 alors deplacer p, case(hasard(J_X1, J_X2), hasard(J_Y1, J_Y2)), 1.4
  fin
fin

// ============================== 💎 le trésor ==============================
fonction cacher_tresor(j)
  si tresors[j.id] != rien alors supprimer tresors[j.id]
  local t = sprite("💎", case(hasard(10, 24), hasard(3, 13)), 1.2)
  t.pour = [j]
  t.cliquable = vrai
  t.hauteur = 0.4
  t.chercheur = j.id
  tresors[j.id] = t
  dire j, "💎 Un diamant est caché quelque part dans le palais. Toi seul peux le voir : clique dessus !"
fin

quand clique sprites()
  si cible.chercheur = moi.id alors
    particules cible, "etoiles", "#ffe27a", 40
    attendre 0.2
    supprimer cible
    tresors[moi.id] = rien
    flash moi, "#f1c40f", 0.5
    gagner_badge(moi, "tresor")
    dire "💎 Bravo, tu as trouvé ton trésor !"
  fin
fin

// ============================== 📺 l'écran géant ==============================
fonction preparer_message()
  colonnes_msg = []
  pour chaque k dans liste(longueur(MESSAGE))
    local lettre = majuscules(MESSAGE[k])
    local motif = FONTE[lettre]
    si motif = rien alors
      repeter 2 fois
        ajouter(colonnes_msg, [".", ".", ".", ".", "."])
      fin
    sinon
      pour cx de 1 a 3
        local col = []
        pour ry de 1 a 5
          ajouter(col, motif[ry][cx])
        fin
        ajouter(colonnes_msg, col)
      fin
      ajouter(colonnes_msg, [".", ".", ".", ".", "."])
    fin
  fin
fin

// la couleur d'un pixel de l'écran à l'instant t
fonction pixel(x, y, t)
  // le texte qui défile, sur les rangées 3 à 7
  si y >= 2 et y <= 6 alors
    local c = (x + defilement) % longueur(colonnes_msg) + 1
    si colonnes_msg[c][y - 1] = "#" alors retour C_TEXTE
  fin
  local v = sin(x * 0.45 + t) + sin(y * 0.6 - t * 1.3) + sin((x + y) * 0.3 + t * 0.7)
  local i = plancher((v + 3) / 6 * longueur(PLASMA)) + 1
  retour PLASMA[max(1, min(longueur(PLASMA), i))]
fin

fonction dessiner_ecran()
  local t = maintenant()
  pour y de 0 a EH - 1
    pour x de 0 a EW - 1
      local i = y * EW + x + 1
      local c = pixel(x, y, t)
      si ecran_vu[i] != c alors
        ecran_vu[i] = c
        etat ecran[i], c
      fin
    fin
  fin
  defilement += 1
fin

// ============================== événements ==============================
au demarrage
  // les dalles des attractions
  dalles = []
  pour chaque a dans ATTRACTIONS
    local d = poser("bb_patch1", a[5])
    ajouter(dalles, d)
    si d != rien alors
      etat d, 13
      etiquette d, "{a[3]} {a[2]}", a[4]
    fin
  fin
  // l'écran
  ecran = remplir(zone(ECRAN_X, ECRAN_Y, ECRAN_X + EW - 1, ECRAN_Y + EH - 1), "bb_patch1", C_NOIR)
  ecran_vu = []
  repeter EW * EH fois
    ajouter(ecran_vu, -1)
  fin
  preparer_message()
  // les papillons
  repeter 5 fois
    local p = sprite("🦋", case(hasard(J_X1, J_X2), hasard(J_Y1, J_Y2)), 0.8)
    p.hauteur = 1.2
    ajouter(papillons, p)
  fin
  hud "🏰 LE PALAIS DES MERVEILLES   ·   !menu   ·   marche sur les dalles de couleur   ·   l'écran est à droite →"
  local n = 0
  tant que vrai
    si longueur(joueurs) > 0 alors
      dessiner_ecran()
      n += 1
      si n % 10 = 0 alors envoler_papillons()
      // les clones suivent leur joueur
      si n % 4 = 0 alors
        pour chaque j dans joueurs
          local c = clones[j.id]
          si c != rien et j.case != rien et distance(c, j) > 1 alors marcher c, j.case
        fin
      fin
    fin
    attendre 0.15
  fin
fin

quand marche sur dalles
  local k = position(dalles, furni)
  si k > 0 alors lancer_attraction(moi, ATTRACTIONS[k][1])
fin

quand entre
  attendre 1
  sauver(moi, "visites", charger(moi, "visites", 0) + 1)
  banniere moi, "🏰 BIENVENUE AU PALAIS", 2.5, "#ffe9a8"
  accueil(moi)
fin

quand sort
  si clones[moi.id] != rien alors supprimer clones[moi.id]
  clones[moi.id] = rien
  si tresors[moi.id] != rien alors supprimer tresors[moi.id]
  tresors[moi.id] = rien
  quiz[moi.id] = rien
fin

quand dit
  local m = minuscules(message)
  si m = "!menu" alors accueil(moi)
  si m = "!collection" alors collection(moi)
fin

// ============================== tests ==============================
test "les attractions et les badges"
  verifier longueur(ATTRACTIONS) = 6 et attraction("arene")[2] = "Arène", "6 attractions"
  verifier longueur(cles(badges(moi))) = 0, "aucun badge au début"
  gagner_badge(moi, "jardin")
  gagner_badge(moi, "jardin")
  verifier longueur(cles(badges(moi))) = 1 et badges(moi).jardin, "un badge, gagné une seule fois"
  pour chaque a dans ATTRACTIONS
    gagner_badge(moi, a[1])
  fin
  verifier longueur(cles(badges(moi))) = 6, "tous les badges"
fin

test "l'écran géant"
  preparer_message()
  verifier longueur(colonnes_msg) > 50, "le message est découpé en colonnes"
  local couleurs_ok = vrai
  pour y de 0 a EH - 1
    pour x de 0 a EW - 1
      local c = pixel(x, y, 1.5)
      si c != C_TEXTE et c pas dans PLASMA alors couleurs_ok = faux
    fin
  fin
  verifier couleurs_ok, "chaque pixel a une couleur de la palette"
  verifier FONTE.P[1] = "###" et FONTE["a"][2] = "#.#", "la police (dictionnaire)"
fin

test "l'oracle"
  oracle(moi)
  verifier longueur(quiz[moi.id][1]) = 4, "4 questions tirées"
  local q = quiz[moi.id]
  q[3] = 3
  q[2] = 5
  question(moi)
  verifier quiz[moi.id] = rien et charger(moi, "oracle") = 3, "fin du quiz : score sauvé"
  verifier classement("oracle", 5)[1][2] = 3, "classement"
fin

test "l'arène"
  arene(moi)
  verifier golem != rien et golem.pv = 30, "le golem apparaît avec 30 PV"
  repeter 20 fois
    frapper_golem(moi)
  fin
  verifier golem = rien, "il finit par tomber"
  verifier charger(moi, "arene") != rien et badges(moi).arene, "record et badge"
fin

test "la cabine, le jardin et le trésor"
  cabine(moi)
  costume moi, COSTUMES[1][2]
  verifier moi.costume = COSTUMES[1][2], "costume"
  basculer_clone(moi)
  verifier clones[moi.id] != rien, "clone"
  planter(moi, case(12, 18))
  verifier longueur(fleurs) = 1 et charger(moi, "fleurs") = 1, "une fleur plantée et comptée"
  cacher_tresor(moi)
  verifier tresors[moi.id].pour = [moi] et tresors[moi.id].cliquable, "le trésor n'est que pour moi"
  accueil(moi)
  collection(moi)
fin
