// ================================ LOUP-GAROU ================================
// Un jeu de rôles secret pour 4 à 18 joueurs, sur une place de village ronde autour d'un feu de camp.
// Le script construit la place lui-même. Sans la carte (VILLAGE = faux), il marche dans n'importe quelle room.
// Tout ce qui est secret passe par des fenêtres privées (rôles, choix de la nuit, votes) : le chat reste libre.
//
// Dans le chat :
//   !lg ou !jouer   → s'inscrire          !quitter → se désinscrire        !joueurs → la liste
//   !role           → revoir son rôle (en privé)
//   !start          → lancer la partie    (organisateurs, voir ADMINS ; 4 inscrits au moins)
//   !vote           → finir le débat plus tôt et passer au vote (organisateurs)
//   !reset          → arrêter la partie   (organisateurs)
//
// Rôles : 🐺 Loup-garou (1 à 3), 🔮 Voyante (sonde un joueur chaque nuit), 🧪 Sorcière (une potion de vie, une de
// mort), 🏹 Chasseur (emporte quelqu'un avec lui en mourant), 🧑‍🌾 Villageois.
// Les villageois gagnent quand tous les loups sont morts ; les loups, quand ils sont aussi nombreux que les autres.

// ---------- Réglages ----------
ADMINS = ["DarkZone"]          // qui peut faire !start, !vote et !reset ; [] = tout le monde
MIN_JOUEURS = 4
MAX_JOUEURS = 18
NUIT = 40                      // secondes pour les loups et la voyante
SORCIERE_T = 20                // secondes pour la sorcière
DEBAT = 60                     // secondes de débat le jour
VOTE = 30                      // secondes pour voter
CHASSEUR_T = 20                // secondes pour le tir du chasseur

// ---------- La carte (VILLAGE = faux : pas de place, pas de téléportation) ----------
VILLAGE = vrai
CENTRE_X = 19                  // le feu de camp
CENTRE_Y = 9
RAYON = 6                      // la place du village
RAYON_SIEGES = 5               // le cercle des sièges
CIMETIERE = zone(11, 16, 15, 18)
HALL = zone(4, 2, 8, 13)
C_NUIT = 11                    // couleurs des dalles Banzai : bleu la nuit
C_JOUR = 13                    // jaune le jour
C_SIEGE = 10                   // cyan : un siège occupé
C_MORT = 0                     // noir : le siège d'un mort
C_FEU = 14                     // orange

LOUP = "loup"
VOYANTE = "voyante"
SORCIERE = "sorciere"
CHASSEUR = "chasseur"
VILLAGEOIS = "villageois"

// ---------- État ----------
phase = "lobby"                // lobby → nuit → jour → vote → … → fini
inscrits = []
vivants = []
numero = 0
votes_loups = []               // [loup, cible]
votes_jour = []                // [votant, cible]
voyante_faite = faux
sorciere_faite = faux
potion_vie = vrai
potion_mort = vrai
sauve = faux
empoisonne = rien
tir_chasseur = rien
debat_fin = 0
sol = []                       // les dalles de la place
sol_cases = []                 // leurs cases (même ordre)
sieges = []                    // les cases des sièges, autour du feu
feu = rien

// ============================== les règles (sans room : testées plus bas) ==============================
// les rôles pour n joueurs, à distribuer au hasard
fonction distribuer(n)
  local nb_loups = 1
  si n >= 6 alors nb_loups = 2
  si n >= 10 alors nb_loups = 3
  local roles = []
  repeter nb_loups fois
    ajouter(roles, LOUP)
  fin
  ajouter(roles, VOYANTE)
  si n >= 6 alors ajouter(roles, SORCIERE)
  si n >= 7 alors ajouter(roles, CHASSEUR)
  tant que longueur(roles) < n
    ajouter(roles, VILLAGEOIS)
  fin
  retour roles
fin

// la cible qui a le plus de voix (rien si égalité ou aucun vote) ; votes = [[votant, cible], …]
fonction majorite(votes)
  local cibles = []
  local voix = []
  pour chaque v dans votes
    local p = position(cibles, v[2])
    si p = 0 alors
      ajouter(cibles, v[2])
      ajouter(voix, 1)
    sinon
      voix[p] += 1
    fin
  fin
  si longueur(cibles) = 0 alors retour rien
  local meilleur = 1
  local egalite = faux
  local i = 1
  pour chaque n dans voix
    si i > 1 alors
      si n > voix[meilleur] alors
        meilleur = i
        egalite = faux
      sinon si n = voix[meilleur] alors
        egalite = vrai
      fin
    fin
    i += 1
  fin
  si egalite alors retour rien
  retour cibles[meilleur]
fin

// « X : 3 voix, Y : 1 voix »
fonction decompte(votes)
  local cibles = []
  local voix = []
  pour chaque v dans votes
    local p = position(cibles, v[2])
    si p = 0 alors
      ajouter(cibles, v[2])
      ajouter(voix, 1)
    sinon
      voix[p] += 1
    fin
  fin
  local t = ""
  local i = 1
  pour chaque c dans cibles
    si t != "" alors t = t + ", "
    t = t + "{texte(c)} : {voix[i]} voix"
    i += 1
  fin
  si t = "" alors retour "aucun vote"
  retour t
fin

// qui a gagné, d'après les rôles des vivants : "loups", "village" ou rien
fonction vainqueur(roles)
  local loups = 0
  pour chaque r dans roles
    si r = LOUP alors loups += 1
  fin
  si loups = 0 alors retour "village"
  si loups >= longueur(roles) - loups alors retour "loups"
  retour rien
fin

fonction nom_role(r)
  si r = LOUP alors retour "🐺 LOUP-GAROU"
  si r = VOYANTE alors retour "🔮 VOYANTE"
  si r = SORCIERE alors retour "🧪 SORCIÈRE"
  si r = CHASSEUR alors retour "🏹 CHASSEUR"
  retour "🧑‍🌾 VILLAGEOIS"
fin

fonction explication(r)
  si r = LOUP alors retour "Chaque nuit, choisis avec les autres loups qui dévorer. Le jour, fais-toi passer pour un villageois."
  si r = VOYANTE alors retour "Chaque nuit, tu découvres le rôle d'un joueur. Aide le village sans te faire repérer par les loups."
  si r = SORCIERE alors retour "Tu as une potion de vie (sauver la victime des loups) et une potion de mort (tuer quelqu'un), une fois chacune."
  si r = CHASSEUR alors retour "Si tu meurs, tu tires sur un joueur de ton choix et il meurt avec toi."
  retour "Trouve les loups pendant le débat et vote pour les éliminer."
fin

fonction est_admin(j)
  si longueur(ADMINS) = 0 alors retour vrai
  retour j.nom dans ADMINS
fin

// ============================== la place du village ==============================
fonction cases_place()
  local out = []
  pour y de CENTRE_Y - RAYON a CENTRE_Y + RAYON
    pour x de CENTRE_X - RAYON a CENTRE_X + RAYON
      si (x - CENTRE_X) * (x - CENTRE_X) + (y - CENTRE_Y) * (y - CENTRE_Y) <= RAYON * RAYON + 1 alors ajouter(out, case(x, y))
    fin
  fin
  retour out
fin

fonction calculer_sieges()
  sieges = []
  pour k de 1 a MAX_JOUEURS
    local a = 2 * pi() * (k - 1) / MAX_JOUEURS
    local c = case(arrondi(CENTRE_X + RAYON_SIEGES * cos(a)), arrondi(CENTRE_Y + RAYON_SIEGES * sin(a)))
    si c pas dans sieges alors ajouter(sieges, c)
  fin
fin

fonction construire_village()
  calculer_sieges()
  sol_cases = cases_place()
  sol = []
  pour chaque c dans sol_cases
    ajouter(sol, poser("bb_patch1", c))
  fin
  feu = sol[position(sol_cases, case(CENTRE_X, CENTRE_Y))]
  ambiance(faux)
fin

fonction dalle_de(c)
  local i = position(sol_cases, c)
  si i = 0 alors retour rien
  retour sol[i]
fin

// le sol bleu la nuit, jaune le jour ; les sièges des vivants en cyan, ceux des morts en noir
fonction ambiance(de_nuit)
  si non VILLAGE alors retour rien
  si de_nuit alors
    etat sol, C_NUIT
  sinon
    etat sol, C_JOUR
  fin
  si feu != rien alors
    etat feu, C_FEU
    etiquette feu, "🔥", "#ffb347"
  fin
  pour chaque p dans inscrits
    si p.siege != rien et p.siege > 0 alors
      local d = dalle_de(sieges[p.siege])
      si d != rien et p dans vivants alors etat d, C_SIEGE
      si d != rien et p pas dans vivants alors etat d, C_MORT
    fin
  fin
fin

// ============================== le lobby ==============================
fonction inscrire(j)
  si phase != "lobby" alors
    dire j, "Une partie est en cours, attends la suivante."
    retour rien
  fin
  si j dans inscrits alors
    dire j, "Tu es déjà inscrit ({longueur(inscrits)} joueurs)."
    retour rien
  fin
  si longueur(inscrits) >= MAX_JOUEURS alors
    dire j, "La partie est pleine ({MAX_JOUEURS} joueurs)."
    retour rien
  fin
  ajouter(inscrits, j)
  annoncer "🐺 {j.nom} rejoint la partie ({longueur(inscrits)} joueurs)."
  hud_lobby()
fin

fonction hud_lobby()
  hud "🐺 LOUP-GAROU   ·   !lg pour jouer   ·   {longueur(inscrits)} inscrit(s), {MIN_JOUEURS} minimum   ·   !start pour lancer"
fin

fonction liste_noms(l)
  local t = ""
  pour chaque j dans l
    si t != "" alors t = t + ", "
    t = t + j.nom
  fin
  retour t
fin

// ============================== la partie ==============================
fonction lancer(j)
  si phase != "lobby" alors
    dire j, "Une partie est déjà en cours."
    retour rien
  fin
  // ceux qui sont partis entre-temps ne jouent pas
  local presents = []
  pour chaque p dans inscrits
    si p.present alors ajouter(presents, p)
  fin
  inscrits = presents
  si longueur(inscrits) < MIN_JOUEURS alors
    annoncer "Il faut au moins {MIN_JOUEURS} joueurs (!lg pour s'inscrire). Inscrits : {longueur(inscrits)}."
    retour rien
  fin
  phase = "nuit"
  numero = 0
  potion_vie = vrai
  potion_mort = vrai
  vivants = melanger(inscrits)
  local roles = distribuer(longueur(vivants))
  pour i de 1 a longueur(vivants)
    local p = vivants[i]
    p.role = roles[i]
    p.vivant = vrai
    p.siege = i
    etiquette p, rien
    si VILLAGE alors tp p, sieges[i]
  fin
  local loups = []
  pour chaque p dans vivants
    si p.role = LOUP alors ajouter(loups, p)
  fin
  pour chaque p dans vivants
    dire p, "Ton rôle : {nom_role(p.role)}. {explication(p.role)}"
    si p.role = LOUP et longueur(loups) > 1 alors dire p, "🐺 Les loups sont : {liste_noms(loups)}."
  fin
  annoncer "🐺 La partie commence avec {longueur(vivants)} joueurs, dont {longueur(loups)} loup(s) ! Regardez votre rôle (en privé, !role pour le revoir)."
  attendre 5
  tant que phase != "fini" et phase != "lobby"
    nuit()
    si phase = "fini" ou phase = "lobby" alors sortir
    jour()
  fin
fin

// attend jusqu'à l'heure « fin » (ou que la condition soit remplie), en mettant le bandeau à jour
fonction patienter(fin_t, titre, condition)
  tant que maintenant() < fin_t et phase != "lobby"
    si condition = "loups" et nuit_finie() alors sortir
    si condition = "sorciere" et sorciere_faite alors sortir
    si condition = "vote" et longueur(votes_jour) >= longueur(vivants) alors sortir
    si condition = "debat" et maintenant() >= debat_fin alors sortir
    si condition = "chasseur" et tir_chasseur != rien alors sortir
    hud "{titre}   ·   {plancher(fin_t - maintenant())} s   ·   {longueur(vivants)} vivants"
    attendre 1
  fin
fin

fonction nuit_finie()
  si non voyante_faite et role_vivant(VOYANTE) != rien alors retour faux
  pour chaque p dans vivants
    si p.role = LOUP alors
      local a_vote = faux
      pour chaque v dans votes_loups
        si v[1] = p alors a_vote = vrai
      fin
      si non a_vote alors retour faux
    fin
  fin
  retour vrai
fin

fonction role_vivant(r)
  pour chaque p dans vivants
    si p.role = r alors retour p
  fin
  retour rien
fin

// une fenêtre privée avec une liste de joueurs ; la réponse arrive dans « quand choisit id »
fonction menu_cible(j, id, titre, cibles, dernier)
  j.cibles = cibles
  local opts = []
  pour chaque c dans cibles
    ajouter(opts, c.nom)
  fin
  ajouter(opts, dernier)
  menu j, id, titre, opts
fin

fonction nuit()
  numero += 1
  phase = "nuit"
  ambiance(vrai)
  votes_loups = []
  voyante_faite = faux
  sorciere_faite = faux
  sauve = faux
  empoisonne = rien
  annoncer "🌙 Nuit {numero} : le village s'endort… Les loups, la voyante et la sorcière reçoivent une fenêtre."
  pour chaque p dans vivants
    si p.role = LOUP alors
      local proies = []
      pour chaque q dans vivants
        si q.role != LOUP alors ajouter(proies, q)
      fin
      menu_cible(p, "loup", "🐺 Qui dévorer cette nuit ?", proies, "Personne")
    sinon si p.role = VOYANTE alors
      local autres = vivants + []
      retirer(autres, p)
      menu_cible(p, "voyante", "🔮 Quel joueur veux-tu sonder ?", autres, "Personne")
    fin
  fin
  patienter(maintenant() + NUIT, "🌙 Nuit {numero} : les loups chassent", "loups")
  si phase = "lobby" alors retour rien
  local victime = majorite(votes_loups)
  // la sorcière
  local s = role_vivant(SORCIERE)
  si s != rien et (potion_vie ou potion_mort) alors
    local opts = []
    s.actions = []
    si victime != rien et potion_vie alors
      ajouter(opts, "🧪 Sauver {victime.nom} (potion de vie)")
      ajouter(s.actions, "sauver")
    fin
    si potion_mort alors
      ajouter(opts, "☠ Empoisonner quelqu'un (potion de mort)")
      ajouter(s.actions, "poison")
    fin
    ajouter(opts, "Ne rien faire")
    ajouter(s.actions, "rien")
    local titre = "🧪 Personne n'a été attaqué cette nuit"
    si victime != rien alors titre = "🧪 Les loups ont attaqué {victime.nom}"
    menu s, "sorciere", titre, opts
    patienter(maintenant() + SORCIERE_T, "🌙 Nuit {numero} : la sorcière prépare ses potions", "sorciere")
  fin
  si phase = "lobby" alors retour rien
  // le matin
  phase = "jour"
  ambiance(faux)
  local morts = []
  si victime != rien et non sauve alors ajouter(morts, victime)
  si empoisonne != rien et empoisonne pas dans morts alors ajouter(morts, empoisonne)
  si longueur(morts) = 0 alors
    annoncer "☀️ Le jour se lève : personne n'est mort cette nuit !"
  sinon
    annoncer "☀️ Le jour se lève…"
    pour chaque m dans morts
      tuer(m, "dévoré(e) cette nuit")
    fin
  fin
  verifier_fin()
fin

fonction jour()
  si phase != "jour" alors retour rien
  debat_fin = maintenant() + DEBAT
  annoncer "☀️ Débat ! Vous avez {DEBAT} secondes pour trouver les loups. Survivants : {liste_noms(vivants)}."
  patienter(debat_fin, "☀️ Jour {numero} : débat", "debat")
  si phase = "lobby" alors retour rien
  phase = "vote"
  votes_jour = []
  pour chaque p dans vivants
    local autres = vivants + []
    retirer(autres, p)
    menu_cible(p, "vote", "🗳 Qui éliminer ?", autres, "Ne pas voter")
  fin
  annoncer "🗳 Votez dans votre fenêtre ({VOTE} s) !"
  patienter(maintenant() + VOTE, "🗳 Jour {numero} : vote", "vote")
  si phase = "lobby" alors retour rien
  local votes_reels = []
  pour chaque v dans votes_jour
    si v[2] != rien alors ajouter(votes_reels, [v[1], v[2].nom])
  fin
  annoncer "🗳 Résultat : {decompte(votes_reels)}."
  local nom = majorite(votes_reels)
  si nom = rien alors
    annoncer "Égalité ou aucun vote : personne n'est éliminé aujourd'hui."
  sinon
    tuer(joueur_vivant(nom), "éliminé(e) par le village")
  fin
  phase = "nuit"
  verifier_fin()
fin

fonction joueur_vivant(nom)
  pour chaque p dans vivants
    si p.nom = nom alors retour p
  fin
  retour rien
fin

fonction tuer(j, raison)
  si j = rien ou j pas dans vivants alors retour rien
  retirer(vivants, j)
  j.vivant = faux
  etiquette j, "💀", "#dddddd"
  si VILLAGE et j.present alors
    tp j, CIMETIERE
    ambiance(phase = "nuit")
  fin
  annoncer "💀 {j.nom} est mort(e), {raison}. C'était : {nom_role(j.role)}."
  si j.role = CHASSEUR et j.present et longueur(vivants) > 0 alors
    tir_chasseur = rien
    menu_cible(j, "chasseur", "🏹 Tu meurs : sur qui tires-tu ?", vivants + [], "Personne")
    annoncer "🏹 {j.nom} était chasseur : il a {CHASSEUR_T} secondes pour tirer…"
    patienter(maintenant() + CHASSEUR_T, "🏹 Le chasseur vise…", "chasseur")
    si tir_chasseur != rien alors tuer(tir_chasseur, "abattu(e) par le chasseur")
  fin
fin

fonction verifier_fin()
  si phase = "lobby" ou phase = "fini" alors retour rien
  local roles = []
  pour chaque p dans vivants
    ajouter(roles, p.role)
  fin
  local v = vainqueur(roles)
  si v = rien alors retour rien
  phase = "fini"
  si v = "village" alors
    annoncer "🎉 Tous les loups sont morts : LE VILLAGE GAGNE !"
  sinon
    annoncer "🐺 Les loups sont aussi nombreux que les villageois : LES LOUPS GAGNENT !"
  fin
  local t = ""
  pour chaque p dans inscrits
    si t != "" alors t = t + " · "
    t = t + "{p.nom} : {nom_role(p.role)}"
  fin
  annoncer "Les rôles : {t}"
  hud "🐺 LOUP-GAROU   ·   victoire : {v}   ·   !lg pour la prochaine partie"
  attendre 8
  revenir_au_lobby()
fin

fonction revenir_au_lobby()
  pour chaque p dans inscrits
    etiquette p, rien
    p.siege = 0
    si VILLAGE et p.present alors tp p, HALL
  fin
  phase = "lobby"
  inscrits = []
  vivants = []
  hud_lobby()
fin

// ============================== les choix dans les fenêtres ==============================
quand choisit "loup"
  si phase != "nuit" ou moi.role != LOUP ou moi pas dans vivants alors stop
  local cibles = moi.cibles
  si choix > longueur(cibles) alors stop
  local c = cibles[choix]
  local garde = []
  pour chaque v dans votes_loups
    si v[1] != moi alors ajouter(garde, v)
  fin
  ajouter(garde, [moi, c])
  votes_loups = garde
  pour chaque p dans vivants
    si p.role = LOUP alors dire p, "🐺 {moi.nom} veut dévorer {c.nom}."
  fin
fin

quand choisit "voyante"
  si phase != "nuit" ou moi.role != VOYANTE ou voyante_faite alors stop
  voyante_faite = vrai
  local cibles = moi.cibles
  si choix > longueur(cibles) alors stop
  local c = cibles[choix]
  dire "🔮 {c.nom} est : {nom_role(c.role)}."
fin

quand choisit "sorciere"
  si moi.role != SORCIERE ou sorciere_faite alors stop
  local action = moi.actions[choix]
  si action = "sauver" et potion_vie alors
    sauve = vrai
    potion_vie = faux
    dire "🧪 Tu as sauvé la victime."
    sorciere_faite = vrai
  sinon si action = "poison" et potion_mort alors
    local autres = vivants + []
    retirer(autres, moi)
    menu_cible(moi, "poison", "☠ Qui empoisonner ?", autres, "Personne")
  sinon
    sorciere_faite = vrai
  fin
fin

quand choisit "poison"
  si moi.role != SORCIERE ou sorciere_faite alors stop
  sorciere_faite = vrai
  local cibles = moi.cibles
  si choix > longueur(cibles) ou non potion_mort alors stop
  empoisonne = cibles[choix]
  potion_mort = faux
  dire "☠ Tu as empoisonné {empoisonne.nom}."
fin

quand choisit "vote"
  si phase != "vote" ou moi pas dans vivants alors stop
  local cibles = moi.cibles
  local c = rien
  si choix <= longueur(cibles) alors c = cibles[choix]
  local garde = []
  pour chaque v dans votes_jour
    si v[1] != moi alors ajouter(garde, v)
  fin
  ajouter(garde, [moi, c])
  votes_jour = garde
  si c = rien alors
    dire "Tu ne votes pas."
  sinon
    dire "Ton vote : {c.nom}."
  fin
fin

quand choisit "chasseur"
  si moi.role != CHASSEUR alors stop
  local cibles = moi.cibles
  si choix <= longueur(cibles) alors tir_chasseur = cibles[choix]
fin

// ============================== le chat ==============================
au demarrage
  si VILLAGE alors construire_village()
  hud_lobby()
fin

quand entre
  attendre 0.5
  dire "🐺 Loup-garou ! Tape !lg pour t'inscrire à la prochaine partie."
fin

quand sort
  si moi dans inscrits et phase = "lobby" alors
    retirer(inscrits, moi)
    hud_lobby()
  fin
  si moi dans vivants alors
    tuer(moi, "a quitté le village")
    verifier_fin()
  fin
fin

quand dit
  local m = minuscules(message)
  si m = "!lg" ou m = "!jouer" alors
    inscrire(moi)
  sinon si m = "!quitter" alors
    si phase = "lobby" et moi dans inscrits alors
      retirer(inscrits, moi)
      annoncer "{moi.nom} quitte la partie ({longueur(inscrits)} joueurs)."
      hud_lobby()
    fin
  sinon si m = "!joueurs" alors
    si phase = "lobby" alors
      dire "Inscrits ({longueur(inscrits)}) : {liste_noms(inscrits)}"
    sinon
      dire "Survivants ({longueur(vivants)}) : {liste_noms(vivants)}"
    fin
  sinon si m = "!role" alors
    si moi dans inscrits et phase != "lobby" alors dire "Ton rôle : {nom_role(moi.role)}. {explication(moi.role)}"
  sinon si m = "!start" alors
    si non est_admin(moi) alors
      dire "Seuls les organisateurs peuvent lancer la partie."
      stop
    fin
    lancer(moi)
  sinon si m = "!vote" alors
    si est_admin(moi) et phase = "jour" alors debat_fin = maintenant()
  sinon si m = "!reset" alors
    si non est_admin(moi) alors
      dire "Seuls les organisateurs peuvent arrêter la partie."
      stop
    fin
    annoncer "Partie arrêtée par {moi.nom}."
    revenir_au_lobby()
  fin
fin

// ============================== tests ==============================
test "les rôles selon le nombre de joueurs"
  pour chaque n dans [4, 6, 7, 10, 18]
    local r = distribuer(n)
    local loups = 0
    pour chaque x dans r
      si x = LOUP alors loups += 1
    fin
    verifier longueur(r) = n, "{n} joueurs : {n} rôles"
    verifier VOYANTE dans r, "{n} joueurs : une voyante"
    si n = 4 alors verifier loups = 1 et SORCIERE pas dans r, "4 joueurs : 1 loup, pas de sorcière"
    si n = 7 alors verifier loups = 2 et SORCIERE dans r et CHASSEUR dans r, "7 joueurs : 2 loups, sorcière et chasseur"
    si n = 10 alors verifier loups = 3, "10 joueurs : 3 loups"
  fin
fin

test "la majorité des votes"
  verifier majorite([["a", "x"], ["b", "x"], ["c", "y"]]) = "x", "2 voix contre 1"
  verifier majorite([["a", "x"], ["b", "y"]]) = rien, "égalité : personne"
  verifier majorite([]) = rien, "aucun vote : personne"
  verifier majorite([["a", "x"], ["b", "x"], ["c", "x"]]) = "x", "tout le monde vote pareil : éliminé"
  verifier decompte([]) = "aucun vote", "décompte vide"
  verifier majorite([["a", "y"], ["b", "x"], ["c", "x"], ["d", "y"], ["e", "x"]]) = "x", "3 voix contre 2"
  verifier decompte([["a", "x"], ["b", "x"], ["c", "y"]]) = "x : 2 voix, y : 1 voix", "le décompte"
fin

test "qui gagne"
  verifier vainqueur([VILLAGEOIS, VOYANTE]) = "village", "plus de loups : le village gagne"
  verifier vainqueur([LOUP, VILLAGEOIS]) = "loups", "1 loup contre 1 : les loups gagnent"
  verifier vainqueur([LOUP, LOUP, VILLAGEOIS, CHASSEUR]) = "loups", "2 contre 2 : les loups gagnent"
  verifier vainqueur([LOUP, VILLAGEOIS, VOYANTE]) = rien, "1 contre 2 : la partie continue"
fin

test "le lobby"
  phase = "lobby"
  inscrits = []
  inscrire(moi)
  inscrire(moi)
  verifier longueur(inscrits) = 1, "on ne s'inscrit qu'une fois"
  phase = "nuit"
  inscrits = []
  inscrire(moi)
  verifier longueur(inscrits) = 0, "pas d'inscription pendant une partie"
  phase = "lobby"
fin

test "la place du village"
  calculer_sieges()
  verifier longueur(sieges) = MAX_JOUEURS, "{MAX_JOUEURS} sièges, tous différents"
  local place = cases_place()
  local dedans = vrai
  pour chaque c dans sieges
    si c pas dans place alors dedans = faux
  fin
  verifier dedans, "les sièges sont sur la place"
  verifier case(CENTRE_X, CENTRE_Y) pas dans sieges, "personne n'est assis dans le feu"
  local isole = vrai
  pour chaque c dans place
    si distance(c, case(11, 16)) < 2 ou distance(c, case(15, 16)) < 2 alors isole = faux
  fin
  verifier isole, "le cimetière ne touche pas la place (les morts ne reviennent pas)"
fin
