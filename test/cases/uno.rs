// =================================== UNO ===================================
// De 2 à 10 joueurs. Les mains sont secrètes : ta main t'est chuchotée, et tu joues dans une fenêtre privée.
// Sur la table, la carte du dessus est montrée avec tes furnis UNO (le furni de la carte s'il existe, sinon un
// furni de la même couleur), son nom écrit au-dessus, et le plateau prend la couleur à jouer.
//
// Dans le chat :
//   !uno           → s'inscrire          !quitter → se désinscrire        !joueurs → la liste
//   !main          → revoir ta main (et ta fenêtre de jeu si c'est ton tour)
//   uno            → à dire quand il ne te reste qu'une carte (sinon : 2 cartes de pénalité !)
//   !start         → lancer la partie    (organisateurs, voir ADMINS ; 2 inscrits au moins)
//   !reset         → arrêter la partie   (organisateurs)
//
// Règles : on pose une carte de la même couleur ou de la même valeur, ou un Joker. Sinon on pioche une carte (et on
// peut la jouer si elle va). Passe : le suivant saute son tour. Inversion : on change de sens (à 2, elle fait passer).
// +2 : le suivant pioche 2 et passe. Joker : on choisit la couleur. +4 : on choisit la couleur, le suivant pioche 4
// et passe. Le premier qui n'a plus de cartes gagne.

// ---------- Réglages ----------
ADMINS = ["DarkZone"]          // qui peut faire !start et !reset ; [] = tout le monde
MIN_JOUEURS = 2
MAX_JOUEURS = 6
CARTES_DEPART = 7
TEMPS_TOUR = 30                // secondes pour jouer, sinon on pioche automatiquement
TEMPS_UNO = 4                  // secondes pour dire « uno »
CENTRE = case(11, 13)          // la défausse, au centre de la table (la case doit être libre)
PIOCHE_CASE = case(13, 13)     // la pioche, à côté (seulement s'il y a un furni « dos de carte »)
// les places des joueurs : des cases libres autour de la table (dans l'ordre où on les remplit)
SIEGES = [case(9, 14), case(13, 14), case(12, 15), case(9, 15), case(13, 15), case(13, 13)]

// les furnis des cartes : « mel_uno_ » + couleur + valeur (red9, bluestop, greenreverse, yellowplustwo…), et
// mel_uno_colorwheel (joker), mel_uno_plusfour (+4). Le script en pose une copie au centre de la table (s'il a le
// droit de les poser : ceux du catalogue, ou ceux que tu possèdes). Au lancement il essaie chaque nom, un toutes
// les 0,5 s (des erreurs « furni inconnu » dans la console pendant ce temps sont normales).
COULEURS_FURNI = ["red", "yellow", "green", "blue"]
ROT_CARTE = 2
FURNI_DOS = "mel_uno_cardplain"

// Une carte = un texte : la couleur (R rouge, J jaune, V vert, B bleu, N noir = joker) suivie de la valeur
// (0 à 9, S = passe, I = inversion, +2, W = joker, +4). Ex. : "R7", "B+2", "JS", "NW", "N+4".
COULEURS = ["R", "J", "V", "B"]
NOMS_COUL = ["🟥 Rouge", "🟨 Jaune", "🟩 Vert", "🟦 Bleu"]
CARRES = ["🟥", "🟨", "🟩", "🟦"]
TABLE_COUL = [4, 13, 8, 11]    // couleur des dalles Banzai de la table pour R, J, V, B
TEXTE_COUL = ["#ff6b6b", "#ffe066", "#7ee787", "#6cb6ff"]

// ---------- État ----------
phase = "lobby"                // lobby → jeu → fini
inscrits = []
ordre = []                     // les joueurs dans l'ordre du tour
tour = 1                       // l'indice du joueur dont c'est le tour, dans « ordre »
sens = 1                       // 1 ou -1
pioche = []
defausse = []                  // la dernière carte est celle du dessus
couleur = "R"                  // la couleur à jouer (change avec un joker)
actions = []                   // [joueur, action] déposées par les fenêtres et le chat
table = []                     // les 8 dalles de la table, autour du centre (le centre reste libre pour la carte)
refus_signale = faux
carte_sol = rien               // ce qui montre la carte du dessus, au centre : la copie de son furni, ou une dalle
carte_nom = ""                 // le nom du furni montré
carte_dalle = faux             // vrai : c'est une dalle de couleur (pas de furni pour cette carte)
disponibles = []               // les furnis de cartes que le script peut poser (essayés au lancement)
a_essayer = []
dit_uno = rien

// ============================== les cartes (testées plus bas) ==============================
fonction nouveau_paquet()
  local p = []
  pour chaque c dans COULEURS
    ajouter(p, c + "0")
    pour v de 1 a 9
      ajouter(p, c + texte(v))
      ajouter(p, c + texte(v))
    fin
    repeter 2 fois
      ajouter(p, c + "S")
      ajouter(p, c + "I")
      ajouter(p, c + "+2")
    fin
  fin
  repeter 4 fois
    ajouter(p, "NW")
    ajouter(p, "N+4")
  fin
  retour p
fin

fonction couleur_de(c)
  retour c[1]
fin

fonction valeur_de(c)
  local v = ""
  pour k de 2 a longueur(c)
    v = v + c[k]
  fin
  retour v
fin

fonction est_joker(c)
  retour couleur_de(c) = "N"
fin

// peut-on poser c sur la carte « dessus », quand la couleur à jouer est « coul » ?
fonction jouable(c, dessus, coul)
  si est_joker(c) alors retour vrai
  si couleur_de(c) = coul alors retour vrai
  retour valeur_de(c) = valeur_de(dessus)
fin

fonction nom_carte(c)
  local v = valeur_de(c)
  local nom = v
  si v = "S" alors nom = "Passe"
  si v = "I" alors nom = "Inversion"
  si v = "W" alors nom = "Joker"
  si est_joker(c) alors retour "⬛ " + nom
  retour CARRES[position(COULEURS, couleur_de(c))] + " " + nom
fin

fonction nom_main(main)
  local t = ""
  pour chaque c dans main
    si t != "" alors t = t + "  "
    t = t + nom_carte(c)
  fin
  retour t
fin

// l'indice du joueur suivant (en sautant « pas » joueurs), dans le sens du jeu
fonction suivant(i, pas, n)
  retour ((i - 1 + sens * pas) % n + n) % n + 1
fin

// tire une carte de la pioche ; si elle est vide, on remélange la défausse (sauf la carte du dessus)
fonction tirer()
  si longueur(pioche) = 0 alors
    si longueur(defausse) <= 1 alors retour rien
    local dessus = defausse[-1]
    retirer(defausse, dessus)
    pioche = melanger(defausse)
    defausse = [dessus]
  fin
  retour defiler(pioche)
fin

fonction donner(j, n)
  pour k de 1 a n
    local c = tirer()
    si c != rien alors ajouter(j.main, c)
  fin
fin

// la main sans UN exemplaire de la carte c (retirer() enlèverait tous les doublons)
fonction enlever_une(main, c)
  local reste = []
  local deja = faux
  pour chaque x dans main
    si x = c et non deja alors
      deja = vrai
    sinon
      ajouter(reste, x)
    fin
  fin
  retour reste
fin

// les cartes de la main qu'on peut poser
fonction cartes_jouables(main)
  local out = []
  pour chaque c dans main
    si jouable(c, defausse[-1], couleur) et c pas dans out alors ajouter(out, c)
  fin
  retour out
fin

// ============================== la table ==============================
// le nom du furni d'une carte : "R9" → mel_uno_red9, "BS" → mel_uno_bluestop, "V+2" → mel_uno_greenplustwo
fonction nom_furni(c)
  si c = "NW" alors retour "mel_uno_colorwheel"
  si c = "N+4" alors retour "mel_uno_plusfour"
  local base = "mel_uno_" + COULEURS_FURNI[position(COULEURS, couleur_de(c))]
  local v = valeur_de(c)
  si v = "S" alors retour base + "stop"
  si v = "I" alors retour base + "reverse"
  si v = "+2" alors retour base + "plustwo"
  retour base + v
fin

// tous les noms de furnis de cartes, sans doublon
fonction tous_les_noms()
  local out = []
  pour chaque c dans nouveau_paquet()
    local n = nom_furni(c)
    si n pas dans out alors ajouter(out, n)
  fin
  retour out
fin

fonction preparer_table()
  // la table : 8 dalles autour du centre, qui prennent la couleur à jouer. Le centre reste nu : l'hôtel refuse
  // souvent de poser ou déplacer un furni sur une dalle Banzai, et c'est là que va la carte du dessus.
  table = []
  pour y de CENTRE.y - 1 a CENTRE.y + 1
    pour x de CENTRE.x - 1 a CENTRE.x + 1
      si x != CENTRE.x ou y != CENTRE.y alors ajouter(table, poser("bb_patch1", case(x, y)))
    fin
  fin
  etat table, 1
fin

fonction montrer_table()
  local c = defausse[-1]
  si couleur_de(c) != "N" ou couleur != "N" alors etat table, TABLE_COUL[position(COULEURS, couleur)]
  local nom = nom_furni(c)
  si nom != carte_nom ou carte_sol = rien alors
    si carte_sol != rien alors supprimer carte_sol
    carte_sol = rien
    carte_dalle = faux
    // la copie du furni de cette carte, posée au centre
    si nom dans disponibles alors carte_sol = poser(nom, CENTRE, ROT_CARTE)
    // pas de furni pour cette carte : une dalle de sa couleur
    si carte_sol = rien alors
      carte_sol = poser("bb_patch1", CENTRE)
      carte_dalle = vrai
    fin
    carte_nom = nom
  fin
  local texte_carte = nom_carte(c)
  si est_joker(c) alors texte_carte = texte_carte + " → " + NOMS_COUL[position(COULEURS, couleur)]
  si carte_sol != rien alors
    si carte_dalle alors
      local coul_dalle = 0
      si non est_joker(c) alors coul_dalle = TABLE_COUL[position(COULEURS, couleur_de(c))]
      etat carte_sol, coul_dalle
    fin
    etiquette carte_sol, texte_carte, TEXTE_COUL[position(COULEURS, couleur)]
    etiquette table[2], rien
  sinon
    etiquette table[2], texte_carte, TEXTE_COUL[position(COULEURS, couleur)]
  fin
  local dos = furnis(FURNI_DOS)[1]
  si dos != rien alors
    si dos.case != PIOCHE_CASE alors deplacer dos, PIOCHE_CASE
    etiquette dos, "Pioche ({longueur(pioche)})", "#dddddd"
  fin
fin

fonction etiquettes_joueurs()
  pour i de 1 a longueur(ordre)
    local j = ordre[i]
    si i = tour alors
      etiquette j, "▶ 🃏 {longueur(j.main)}", "#ffe27a"
    sinon
      etiquette j, "🃏 {longueur(j.main)}", "#ffffff"
    fin
  fin
fin

// ============================== le lobby ==============================
fonction est_admin(j)
  si longueur(ADMINS) = 0 alors retour vrai
  retour j.nom dans ADMINS
fin

fonction liste_noms(l)
  local t = ""
  pour chaque j dans l
    si t != "" alors t = t + ", "
    t = t + j.nom
  fin
  retour t
fin

fonction hud_lobby()
  hud "🃏 UNO   ·   !uno pour jouer   ·   {longueur(inscrits)} inscrit(s)   ·   !start pour lancer"
fin

fonction inscrire(j)
  si phase != "lobby" alors
    dire j, "Une partie est en cours, attends la suivante."
    retour rien
  fin
  si j dans inscrits alors retour rien
  si longueur(inscrits) >= MAX_JOUEURS alors
    dire j, "La table est pleine ({MAX_JOUEURS} joueurs)."
    retour rien
  fin
  ajouter(inscrits, j)
  annoncer "🃏 {j.nom} rejoint la table ({longueur(inscrits)} joueurs)."
  hud_lobby()
fin

// ============================== la partie ==============================
fonction lancer(j)
  si phase != "lobby" alors retour rien
  local presents = []
  pour chaque p dans inscrits
    si p.present alors ajouter(presents, p)
  fin
  inscrits = presents
  si longueur(inscrits) < MIN_JOUEURS alors
    annoncer "Il faut au moins {MIN_JOUEURS} joueurs (!uno pour s'inscrire)."
    retour rien
  fin
  phase = "jeu"
  ordre = melanger(inscrits)
  sens = 1
  tour = 1
  actions = []
  pioche = melanger(nouveau_paquet())
  defausse = []
  local places = SIEGES
  pour i de 1 a longueur(ordre)
    local p = ordre[i]
    p.main = []
    donner(p, CARTES_DEPART)
    tp p, places[i]
  fin
  // la première carte : une carte numéro
  local premiere = tirer()
  tant que longueur(valeur_de(premiere)) != 1
    ajouter(pioche, premiere)
    premiere = tirer()
  fin
  defausse = [premiere]
  couleur = couleur_de(premiere)
  annoncer "🃏 La partie commence ! Ordre : {liste_noms(ordre)}. Première carte : {nom_carte(premiere)}."
  pour chaque p dans ordre
    dire p, "Ta main : {nom_main(p.main)}"
  fin
  boucle()
fin

fonction boucle()
  tant que phase = "jeu"
    local j = ordre[tour]
    montrer_table()
    etiquettes_joueurs()
    hud "🃏 UNO   ·   au tour de {j.nom}   ·   à jouer : {NOMS_COUL[position(COULEURS, couleur)]} ou {nom_carte(defausse[-1])}   ·   pioche {longueur(pioche)}"
    si non j.present alors
      retirer_joueur(j)
    sinon
      jouer_tour(j)
    fin
  fin
fin

// la fenêtre de jeu : les cartes jouables + piocher
fonction ouvrir_main(j)
  local jouables = cartes_jouables(j.main)
  j.options = prendre(jouables, 9)
  local opts = []
  pour chaque c dans j.options
    ajouter(opts, "Poser " + nom_carte(c))
  fin
  ajouter(opts, "🃏 Piocher une carte")
  local titre = "À toi ! Dessus : {nom_carte(defausse[-1])} · couleur {NOMS_COUL[position(COULEURS, couleur)]}"
  menu j, "main", titre, opts
  dire j, "Ta main ({longueur(j.main)}) : {nom_main(j.main)}"
fin

// attend l'action du joueur j (ou la fin du temps) ; renvoie l'action ou rien
fonction attendre_action(j, genre, duree)
  local fin_t = maintenant() + duree
  tant que maintenant() < fin_t et phase = "jeu"
    pour chaque a dans actions
      si a[1] = j et a[2] = genre alors
        retirer(actions, a)
        retour a[3]
      fin
    fin
    attendre 0.25
  fin
  retour rien
fin

fonction jouer_tour(j)
  actions = []
  ouvrir_main(j)
  local choix_fait = attendre_action(j, "main", TEMPS_TOUR)
  si phase != "jeu" alors retour rien
  si choix_fait = rien ou choix_fait = "piocher" alors
    local c = tirer()
    si c = rien alors
      annoncer "La pioche est vide : {j.nom} passe."
      tour = suivant(tour, 1, longueur(ordre))
      retour rien
    fin
    ajouter(j.main, c)
    si choix_fait = rien alors annoncer "⏱ {j.nom} n'a pas joué à temps et pioche."
    si jouable(c, defausse[-1], couleur) alors
      menu j, "piochee", "Tu as pioché {nom_carte(c)}", ["Poser " + nom_carte(c), "La garder"]
      local garde = attendre_action(j, "piochee", 15)
      si garde = 1 alors
        poser_carte(j, c)
        retour rien
      fin
    sinon
      dire j, "Tu as pioché {nom_carte(c)}."
    fin
    annoncer "🃏 {j.nom} pioche une carte ({longueur(j.main)} en main)."
    tour = suivant(tour, 1, longueur(ordre))
    retour rien
  fin
  poser_carte(j, choix_fait)
fin

fonction poser_carte(j, c)
  si c pas dans j.main ou non jouable(c, defausse[-1], couleur) alors
    dire j, "Cette carte ne peut pas être posée."
    retour rien
  fin
  j.main = enlever_une(j.main, c)
  ajouter(defausse, c)
  local v = valeur_de(c)
  si est_joker(c) alors
    menu j, "couleur", "Quelle couleur ?", NOMS_COUL
    local k = attendre_action(j, "couleur", 15)
    si k = rien alors k = hasard(1, 4)
    couleur = COULEURS[k]
  sinon
    couleur = couleur_de(c)
  fin
  annoncer "🃏 {j.nom} pose {nom_carte(c)}" + texte_couleur(c)
  montrer_table()
  // UNO !
  si longueur(j.main) = 1 alors
    dit_uno = rien
    local fin_t = maintenant() + TEMPS_UNO
    tant que maintenant() < fin_t et dit_uno != j
      attendre 0.25
    fin
    si dit_uno = j alors
      annoncer "📣 {j.nom} : UNO !"
    sinon
      annoncer "😬 {j.nom} a oublié de dire UNO : 2 cartes de pénalité !"
      donner(j, 2)
    fin
  fin
  si longueur(j.main) = 0 alors
    victoire(j)
    retour rien
  fin
  // les effets
  local n = longueur(ordre)
  si v = "I" alors
    sens = -sens
    annoncer "🔄 Changement de sens !"
    si n = 2 alors
      tour = suivant(tour, 2, n)
    sinon
      tour = suivant(tour, 1, n)
    fin
  sinon si v = "S" alors
    annoncer "⛔ {ordre[suivant(tour, 1, n)].nom} passe son tour."
    tour = suivant(tour, 2, n)
  sinon si v = "+2" ou v = "+4" alors
    local cible = ordre[suivant(tour, 1, n)]
    local nb = 2
    si v = "+4" alors nb = 4
    donner(cible, nb)
    annoncer "➕ {cible.nom} pioche {nb} cartes et passe son tour."
    dire cible, "Ta main ({longueur(cible.main)}) : {nom_main(cible.main)}"
    tour = suivant(tour, 2, n)
  sinon
    tour = suivant(tour, 1, n)
  fin
fin

fonction texte_couleur(c)
  si est_joker(c) alors retour " et choisit le " + NOMS_COUL[position(COULEURS, couleur)] + " !"
  retour "."
fin

fonction victoire(j)
  phase = "fini"
  j.victoires += 1
  annoncer "🏆 {j.nom} n'a plus de cartes : {j.nom} GAGNE ! ({j.victoires} victoire(s))"
  local t = ""
  pour chaque p dans ordre
    si p != j alors t = t + " · {p.nom} : {longueur(p.main)} carte(s)"
  fin
  annoncer "Il restait{t}"
  hud "🃏 UNO   ·   {j.nom} gagne !   ·   !uno pour la prochaine partie"
  attendre 6
  revenir_au_lobby()
fin

fonction retirer_joueur(j)
  annoncer "{j.nom} a quitté la table."
  local i = position(ordre, j)
  retirer(ordre, j)
  si longueur(ordre) < 2 alors
    si longueur(ordre) = 1 alors
      victoire(ordre[1])
    sinon
      revenir_au_lobby()
    fin
    retour rien
  fin
  si tour > longueur(ordre) alors tour = 1
fin

fonction revenir_au_lobby()
  pour chaque p dans inscrits
    etiquette p, rien
  fin
  si carte_sol != rien alors supprimer carte_sol
  carte_sol = rien
  carte_nom = ""
  etat table, 1
  etiquette table, rien
  phase = "lobby"
  inscrits = []
  ordre = []
  hud_lobby()
fin

// !diag : quelles cartes ont leur furni ?
fonction diagnostic(j)
  local manquants = ""
  pour chaque n dans tous_les_noms()
    si n pas dans disponibles et n pas dans a_essayer alors manquants = manquants + " " + n
  fin
  dire j, "🔧 Cartes avec leur furni : {longueur(disponibles)} sur {longueur(tous_les_noms())} (encore {longueur(a_essayer)} à essayer)."
  si manquants != "" alors dire j, "🔧 Sans furni (montrées par une dalle de couleur) :{manquants}"
  dire j, "🔧 Centre de la table : {CENTRE} (doit rester libre)."
fin

// ============================== fenêtres et chat ==============================
quand choisit "main"
  si phase != "jeu" alors stop
  local opts = moi.options
  si choix <= longueur(opts) alors
    ajouter(actions, [moi, "main", opts[choix]])
  sinon
    ajouter(actions, [moi, "main", "piocher"])
  fin
fin

quand choisit "piochee"
  ajouter(actions, [moi, "piochee", choix])
fin

quand choisit "couleur"
  ajouter(actions, [moi, "couleur", choix])
fin

au demarrage
  preparer_table()
  a_essayer = tous_les_noms()
  hud_lobby()
fin

// essai d'un nom de furni de carte toutes les 0,5 s (si le nom n'existe pas, ce tour s'arrête sur une erreur
// « furni inconnu » : c'est normal, le suivant continue)
toutes les 0.5 secondes
  si longueur(a_essayer) = 0 ou phase != "lobby" alors stop
  local nom = defiler(a_essayer)
  si longueur(a_essayer) = 0 alors log "cartes UNO : essai terminé, tape !diag pour le résultat"
  local f = poser(nom, CENTRE, ROT_CARTE)
  si f != rien alors
    ajouter(disponibles, nom)
    supprimer f
  fin
fin

quand entre
  attendre 0.5
  dire "🃏 UNO ! Tape !uno pour t'inscrire à la prochaine partie."
fin

quand sort
  si phase = "lobby" et moi dans inscrits alors
    retirer(inscrits, moi)
    hud_lobby()
  fin
fin

quand dit
  local m = minuscules(message)
  si m = "uno" ou m = "uno !" ou m = "uno!" alors
    si phase = "jeu" alors dit_uno = moi
  sinon si m = "!uno" alors
    inscrire(moi)
  sinon si m = "!quitter" alors
    si phase = "lobby" et moi dans inscrits alors
      retirer(inscrits, moi)
      hud_lobby()
    fin
  sinon si m = "!joueurs" alors
    si phase = "lobby" alors
      dire "Inscrits ({longueur(inscrits)}) : {liste_noms(inscrits)}"
    sinon
      local t = ""
      pour chaque p dans ordre
        t = t + " {p.nom} ({longueur(p.main)})"
      fin
      dire "À la table :{t}"
    fin
  sinon si m = "!main" alors
    si phase = "jeu" et moi dans ordre alors
      si ordre[tour] = moi alors
        ouvrir_main(moi)
      sinon
        dire "Ta main ({longueur(moi.main)}) : {nom_main(moi.main)}"
      fin
    fin
  sinon si m = "!diag" alors
    diagnostic(moi)
  sinon si m = "!start" alors
    si non est_admin(moi) alors
      dire "Seuls les organisateurs peuvent lancer la partie."
      stop
    fin
    lancer(moi)
  sinon si m = "!reset" alors
    si non est_admin(moi) alors stop
    annoncer "Partie arrêtée par {moi.nom}."
    revenir_au_lobby()
  fin
fin

// ============================== tests ==============================
test "le paquet"
  local p = nouveau_paquet()
  verifier longueur(p) = 108, "108 cartes"
  local rouges = 0
  local jokers = 0
  pour chaque c dans p
    si couleur_de(c) = "R" alors rouges += 1
    si est_joker(c) alors jokers += 1
  fin
  verifier rouges = 25 et jokers = 8, "25 cartes par couleur, 8 jokers"
fin

test "lire les cartes"
  verifier couleur_de("B+2") = "B" et valeur_de("B+2") = "+2", "B+2"
  verifier valeur_de("R7") = "7" et valeur_de("N+4") = "+4", "R7 et N+4"
  verifier nom_carte("JS") = "🟨 Passe" et nom_carte("NW") = "⬛ Joker" et nom_carte("V+2") = "🟩 +2", "les noms"
fin

test "jouer un doublon n'enlève qu'une carte"
  verifier texte(enlever_une(["R5", "B2", "R5"], "R5")) = texte(["B2", "R5"]), "un seul R5 enlevé"
fin

test "ce qui est jouable"
  verifier jouable("R3", "R7", "R"), "même couleur"
  verifier jouable("B7", "R7", "R"), "même valeur"
  verifier non jouable("B3", "R7", "R"), "ni l'un ni l'autre"
  verifier jouable("N+4", "R7", "R") et jouable("NW", "B2", "B"), "un joker va toujours"
  verifier jouable("V5", "NW", "V") et non jouable("R5", "NW", "V"), "après un joker, c'est la couleur choisie qui compte"
  verifier jouable("B+2", "R+2", "R"), "+2 sur +2"
fin

test "le tour et le sens"
  sens = 1
  verifier suivant(1, 1, 4) = 2 et suivant(4, 1, 4) = 1, "dans le sens"
  verifier suivant(3, 2, 4) = 1, "une passe saute un joueur"
  sens = -1
  verifier suivant(1, 1, 4) = 4 et suivant(2, 1, 4) = 1, "après une inversion"
  sens = 1
fin

test "piocher et remélanger"
  pioche = ["R1"]
  defausse = ["B2", "J3", "V4"]
  verifier tirer() = "R1", "on tire la carte de la pioche"
  local c = tirer()
  verifier c dans ["B2", "J3"], "pioche vide : on tire dans la défausse remélangée"
  verifier texte(defausse) = texte(["V4"]), "la carte du dessus reste sur la table"
  verifier longueur(pioche) = 1, "il reste une carte dans la pioche"
fin

test "une partie simulée sans les fenêtres"
  // tout le monde joue la première carte jouable, ou pioche ; jusqu'à ce qu'un joueur ait fini
  pioche = melanger(nouveau_paquet())
  local mains = [[], [], []]
  pour k de 1 a 3
    repeter 7 fois
      ajouter(mains[k], tirer())
    fin
  fin
  local premiere = tirer()
  tant que longueur(valeur_de(premiere)) != 1
    ajouter(pioche, premiere)
    premiere = tirer()
  fin
  defausse = [premiere]
  couleur = couleur_de(premiere)
  sens = 1
  local t = 1
  local coups = 0
  local gagnant = 0
  tant que gagnant = 0 et coups < 2000
    local main = mains[t]
    local js = cartes_jouables(main)
    si longueur(js) > 0 alors
      local c = js[1]
      main = enlever_une(main, c)
      mains[t] = main
      ajouter(defausse, c)
      couleur = couleur_de(c)
      si est_joker(c) alors couleur = hasard(COULEURS)
      si longueur(main) = 0 alors gagnant = t
    sinon
      local p = tirer()
      si p != rien alors ajouter(main, p)
    fin
    t = suivant(t, 1, 3)
    coups += 1
    si coups % 100 = 0 alors attendre 0
  fin
  verifier gagnant > 0, "quelqu'un finit par gagner ({coups} coups)"
fin

test "le nom du furni de chaque carte"
  verifier nom_furni("R9") = "mel_uno_red9" et nom_furni("BS") = "mel_uno_bluestop", "chiffre et passe"
  verifier nom_furni("JI") = "mel_uno_yellowreverse" et nom_furni("V+2") = "mel_uno_greenplustwo", "inversion et +2"
  verifier nom_furni("NW") = "mel_uno_colorwheel" et nom_furni("N+4") = "mel_uno_plusfour", "jokers"
  verifier longueur(tous_les_noms()) = 54, "54 furnis différents"
fin
