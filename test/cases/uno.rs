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

// les furnis UNO de la room : la carte qu'ils représentent
// (les noms exacts sont dans « Copier pour l'IA » → Types de furnis présents)
FURNIS_CARTES = [["mel_uno_red9", "R9"], ["mel_uno_red2", "R2"], ["mel_uno_redplustwo", "R+2"],
                 ["mel_uno_yellow3", "J3"], ["mel_uno_yellowreverse", "JI"], ["mel_uno_yellowplustwo", "J+2"],
                 ["mel_uno_green6", "V6"], ["mel_uno_bluestop", "BS"],
                 ["mel_uno_colorwheel", "NW"], ["mel_uno_plusfour", "N+4"]]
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
montre = rien                  // le furni qui montre la carte du dessus
maisons = []                   // [furni, case d'origine] pour ranger les furnis après la partie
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
fonction furni_pour(c)
  pour chaque f dans FURNIS_CARTES
    si f[2] = c alors retour f[1]
  fin
  // pas le furni exact : un furni de la même valeur (un +2 d'une autre couleur…), sinon de la même couleur
  local coul = couleur_de(c)
  pour chaque f dans FURNIS_CARTES
    si coul != "N" et valeur_de(f[2]) = valeur_de(c) et longueur(valeur_de(c)) > 1 alors retour f[1]
  fin
  pour chaque f dans FURNIS_CARTES
    si couleur_de(f[2]) = coul et (coul != "N" ou valeur_de(f[2]) = valeur_de(c)) alors retour f[1]
  fin
  retour rien
fin

fonction ranger_furnis()
  pour chaque m dans maisons
    si m[1].case != m[2] alors deplacer m[1], m[2]
    etiquette m[1], rien
  fin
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
  maisons = []
  pour chaque f dans FURNIS_CARTES
    pour chaque it dans furnis(f[1])
      ajouter(maisons, [it, it.case])
    fin
  fin
  pour chaque it dans furnis(FURNI_DOS)
    ajouter(maisons, [it, it.case])
  fin
fin

fonction montrer_table()
  local c = defausse[-1]
  si couleur_de(c) != "N" ou couleur != "N" alors etat table, TABLE_COUL[position(COULEURS, couleur)]
  local nom = furni_pour(c)
  local f = rien
  si nom != rien alors f = furnis(nom)[1]
  si f != montre alors
    si montre != rien alors
      pour chaque m dans maisons
        si m[1] = montre alors deplacer montre, m[2]
      fin
      etiquette montre, rien
    fin
    si f != rien alors
      deplacer f, CENTRE
      si f.case != CENTRE alors
        // refusé (la raison est dans la console) : on montre la carte par son nom au-dessus de la table
        si non refus_signale alors log "la carte {nom} n'a pas pu aller au centre de la table {CENTRE} : vérifie que la case est libre"
        refus_signale = vrai
        f = rien
      fin
    fin
    montre = f
  fin
  local texte_carte = nom_carte(c)
  si est_joker(c) alors texte_carte = texte_carte + " → " + NOMS_COUL[position(COULEURS, couleur)]
  si montre != rien alors
    etiquette table[2], rien
    etiquette montre, texte_carte, TEXTE_COUL[position(COULEURS, couleur)]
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
  ranger_furnis()
  montre = rien
  etat table, 1
  etiquette table, rien
  phase = "lobby"
  inscrits = []
  ordre = []
  hud_lobby()
fin

// !diag : pourquoi la carte ne se pose pas ? (tout est écrit dans le chat, à recopier)
fonction diagnostic(j)
  dire j, "🔧 Centre de la table : {CENTRE}. Ta case : {j.case}."
  local sur_centre = ""
  pour chaque f dans furnis_en(CENTRE.x, CENTRE.y)
    sur_centre = sur_centre + " " + f.type
  fin
  si sur_centre = "" alors sur_centre = " rien"
  dire j, "🔧 Furnis sur le centre :{sur_centre}"
  local trouves = ""
  local un = rien
  pour chaque fc dans FURNIS_CARTES
    local l = furnis(fc[1])
    trouves = trouves + " {fc[2]}:{longueur(l)}"
    si un = rien et longueur(l) > 0 alors un = l[1]
  fin
  dire j, "🔧 Furnis UNO trouvés dans la room :{trouves}"
  si un = rien alors
    dire j, "🔧 Aucun furni UNO de la liste FURNIS_CARTES n'est dans la room : vérifie leurs noms (Copier pour l'IA)."
    retour rien
  fin
  local avant = un.case
  dire j, "🔧 Essai 1 : déplacer {un.type} de {avant} vers le centre…"
  deplacer un, CENTRE
  si un.case = CENTRE alors
    dire j, "🔧 ✔ déplacé. (Je le remets à sa place.)"
    deplacer un, avant
  sinon
    dire j, "🔧 ✖ refusé : il est resté en {un.case} (la raison exacte est dans la console :script)."
  fin
  dire j, "🔧 Essai 2 : poser une copie de {un.type} au centre…"
  local copie = poser(un.type, CENTRE)
  si copie = rien alors
    dire j, "🔧 ✖ refusé (raison dans la console :script)."
  sinon
    dire j, "🔧 ✔ posé en {copie.case}. (Je l'enlève.)"
    attendre 2
    supprimer copie
  fin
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
  hud_lobby()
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

test "chaque carte trouve un furni pour la montrer"
  pour chaque c dans ["R5", "J7", "V2", "B9", "NW", "N+4", "B+2", "VI", "RS"]
    verifier furni_pour(c) != rien, "{c} a un furni"
  fin
  verifier furni_pour("R9") = "mel_uno_red9" et furni_pour("B+2") = "mel_uno_redplustwo", "le furni exact, sinon la même valeur"
fin
