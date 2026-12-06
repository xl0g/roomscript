// ================================ SNAKE MULTIJOUEUR ================================
// De 1 à 6 joueurs sur un plateau de 20 × 14 dalles, chacun avec son serpent, aux flèches du clavier.
// Map : maps/snake.txt (le hall à gauche, le plateau à droite, séparé par du vide : on joue depuis le hall).
//
// Dans le chat :
//   !snake   → s'inscrire          !quitter → se désinscrire
//   !start   → lancer la partie    (organisateurs, voir ADMINS)
//   !reset   → arrêter la partie   (organisateurs)
//
// Règles : 🍎 un fruit (jaune) fait grandir. Bonus rares : ⚡ vitesse pendant quelques secondes, ✂ coupe ta queue
// en deux (pour te sortir d'un piège). Pas de murs : sortir d'un côté fait revenir de l'autre. Toucher son corps ou
// un autre serpent : éliminé, et ton corps se change en fruits pour les autres. Deux têtes qui se cognent : les deux sont éliminés.
// Le dernier en vie gagne ; au bout de DUREE secondes, le plus long gagne. Seul, on joue pour le record.

// ---------- Réglages ----------
ADMINS = ["DarkZone"]          // qui peut faire !start et !reset ; [] = tout le monde
BX = 11                        // le coin du plateau dans la room
BY = 2
W = 20                         // largeur et hauteur du plateau (en cases)
H = 14
TICK = 0.2                     // secondes entre deux pas
DUREE = 180                    // secondes de jeu au plus
NB_FRUITS = 4
CHANCE_BONUS = 12              // % de chances qu'un nouveau fruit soit un bonus
DUREE_VITESSE = 5
LONGUEUR_DEPART = 3
MAX_JOUEURS = 6

// ---------- Couleurs (dalles Banzai) ----------
C_VIDE = 0                     // noir
C_FRUIT = 13                   // jaune
C_VITESSE = 7                  // vert-turquoise
C_CISEAUX = 3                  // gris à pois violets
COULEURS = [11, 8, 4, 10, 14, 5]       // bleu, vert, magenta, cyan, orange, violet
NOMS_COUL = ["bleu", "vert", "magenta", "cyan", "orange", "violet"]

// les départs : [x, y, direction]
DEPARTS = [[3, 2, "droite"], [16, 11, "gauche"], [3, 11, "droite"], [16, 2, "gauche"], [3, 7, "droite"], [16, 6, "gauche"]]

// ---------- État ----------
phase = "lobby"
inscrits = []
serpents = []                  // les joueurs de la partie
plateau = []                   // les dalles, rangée par rangée
vu = []                        // la couleur affichée sur chaque dalle
fruits = []                    // [case, genre] : genre 1 fruit, 2 vitesse, 3 ciseaux
tete_vue = []                  // les dalles qui portent une étiquette de tête
fin_partie_t = 0
pas_n = 0
record = 0
record_nom = ""

// ============================== la grille (testée plus bas) ==============================
fonction idx(x, y)
  retour y * W + x + 1
fin

fonction cx(i)
  retour (i - 1) % W
fin

fonction cy(i)
  retour plancher((i - 1) / W)
fin

// la case voisine dans une direction ; pas de murs : on sort d'un côté et on revient de l'autre
fonction voisine(i, dir)
  local x = cx(i)
  local y = cy(i)
  si dir = "droite" alors x += 1
  si dir = "gauche" alors x -= 1
  si dir = "haut" alors y -= 1
  si dir = "bas" alors y += 1
  retour idx((x + W) % W, (y + H) % H)
fin

fonction oppose(dir)
  si dir = "droite" alors retour "gauche"
  si dir = "gauche" alors retour "droite"
  si dir = "haut" alors retour "bas"
  retour "haut"
fin

fonction fruit_en(i)
  pour chaque f dans fruits
    si f[1] = i alors retour f
  fin
  retour rien
fin

// la liste des cases occupées par un corps (1 = occupé)
fonction cases_occupees()
  local occ = []
  repeter W * H fois
    ajouter(occ, 0)
  fin
  pour chaque s dans serpents
    si s.en_vie alors
      pour chaque c dans s.corps
        occ[c] = 1
      fin
    fin
  fin
  retour occ
fin

// une case libre au hasard (ni corps, ni fruit) ; 0 s'il n'y en a pas
fonction case_libre()
  local occ = cases_occupees()
  repeter 60 fois
    local i = hasard(1, W * H)
    si occ[i] = 0 et fruit_en(i) = rien alors retour i
  fin
  retour 0
fin

fonction ajouter_fruit(genre)
  local i = case_libre()
  si i > 0 alors ajouter(fruits, [i, genre])
fin

// ============================== un pas de jeu ==============================
// la prochaine direction d'un serpent (les touches en attente, sans demi-tour)
fonction prendre_direction(s)
  tant que longueur(s.file_dir) > 0
    local d = defiler(s.file_dir)
    si d != oppose(s.dir) et d != s.dir alors
      s.dir = d
      retour rien
    fin
  fin
fin

// fait avancer les serpents qui bougent ce pas-ci (« qui ») d'une case, en même temps
fonction avancer(qui)
  // 1. les nouvelles têtes
  pour chaque s dans qui
    prendre_direction(s)
    s.nouvelle = voisine(s.corps[1], s.dir)
  fin
  // 2. les queues libérées : celles des serpents qui avancent sans grandir
  local occ = cases_occupees()
  pour chaque s dans qui
    si s.grandir = 0 alors occ[s.corps[-1]] = 0
  fin
  // 3. les chocs
  local morts = []
  pour chaque s dans qui
    local n = s.nouvelle
    si n = 0 alors
      ajouter(morts, s)
    sinon si occ[n] = 1 alors
      ajouter(morts, s)
    sinon
      pour chaque autre dans qui
        si autre != s et autre.nouvelle = n alors ajouter(morts, s)
      fin
    fin
  fin
  // 4. ceux qui survivent avancent
  pour chaque s dans qui
    si s pas dans morts alors
      local corps = [s.nouvelle] + s.corps
      si s.grandir > 0 alors
        s.grandir -= 1
      sinon
        corps = prendre(corps, longueur(corps) - 1)
      fin
      s.corps = corps
      manger(s)
    fin
  fin
  pour chaque s dans morts
    si s.en_vie alors eliminer(s)
  fin
fin

fonction manger(s)
  local f = fruit_en(s.corps[1])
  si f = rien alors retour rien
  retirer(fruits, f)
  si f[2] = 1 alors
    s.grandir += 1
  sinon si f[2] = 2 alors
    s.vitesse_fin = maintenant() + DUREE_VITESSE
    dire s, "⚡ Vitesse pendant {DUREE_VITESSE} secondes !"
  sinon
    couper(s)
    dire s, "✂ Ta queue est coupée en deux !"
  fin
  // un fruit mangé repousse ailleurs
  si hasard(1, 100) <= CHANCE_BONUS alors
    ajouter_fruit(hasard(2, 3))
  sinon
    ajouter_fruit(1)
  fin
fin

fonction couper(s)
  local garde = max(2, plancher(longueur(s.corps) / 2))
  s.corps = prendre(s.corps, garde)
  s.grandir = 0
fin

fonction eliminer(s)
  s.en_vie = faux
  local n = 0
  // le corps devient des fruits (une case sur deux)
  pour chaque c dans s.corps
    n += 1
    si n % 2 = 1 et fruit_en(c) = rien alors ajouter(fruits, [c, 1])
  fin
  annoncer "💥 {s.nom} est éliminé (longueur {longueur(s.corps)}) !"
  si longueur(s.corps) > record alors
    record = longueur(s.corps)
    record_nom = s.nom
  fin
  s.corps = []
fin

fonction vivants()
  local out = []
  pour chaque s dans serpents
    si s.en_vie alors ajouter(out, s)
  fin
  retour out
fin

// ============================== affichage ==============================
fonction couleur_case(i, occ_coul)
  si occ_coul[i] >= 0 alors retour occ_coul[i]
  local f = fruit_en(i)
  si f != rien alors
    si f[2] = 1 alors retour C_FRUIT
    si f[2] = 2 alors retour C_VITESSE
    retour C_CISEAUX
  fin
  retour C_VIDE
fin

fonction dessiner()
  local occ_coul = []
  repeter W * H fois
    ajouter(occ_coul, -1)
  fin
  pour chaque s dans serpents
    si s.en_vie alors
      pour chaque c dans s.corps
        occ_coul[c] = s.couleur
      fin
    fin
  fin
  pour i de 1 a W * H
    local c = couleur_case(i, occ_coul)
    si vu[i] != c alors
      vu[i] = c
      etat plateau[i], c
    fin
  fin
  // les têtes : le nom du joueur au-dessus
  local tetes = []
  pour chaque s dans serpents
    si s.en_vie alors
      local t = plateau[s.corps[1]]
      ajouter(tetes, t)
      etiquette t, "🐍 {s.nom}", "#ffffff"
    fin
  fin
  pour chaque t dans tete_vue
    si t pas dans tetes alors etiquette t, rien
  fin
  tete_vue = tetes
  // les bonus : une icône au-dessus
  pour chaque f dans fruits
    si f[2] = 2 alors etiquette plateau[f[1]], "⚡", "#ffffff"
    si f[2] = 3 alors etiquette plateau[f[1]], "✂", "#ffffff"
  fin
fin

fonction afficher_hud()
  local t = ""
  pour chaque s dans serpents
    si t != "" alors t = t + "   "
    si s.en_vie alors
      t = t + "{s.nom} {longueur(s.corps)}"
      si s.vitesse_fin > maintenant() alors t = t + "⚡"
    sinon
      t = t + "💀 {s.nom}"
    fin
  fin
  local reste = max(0, plancher(fin_partie_t - maintenant()))
  hud "🐍 SNAKE   ·   {t}   ·   ⏱ {reste} s"
fin

// ============================== lobby et partie ==============================
fonction est_admin(j)
  si longueur(ADMINS) = 0 alors retour vrai
  retour j.nom dans ADMINS
fin

fonction hud_lobby()
  local r = ""
  si record > 0 alors r = "   ·   record : {record} ({record_nom})"
  hud "🐍 SNAKE   ·   !snake pour jouer   ·   {longueur(inscrits)} inscrit(s)   ·   !start pour lancer{r}"
fin

fonction inscrire(j)
  si phase != "lobby" alors
    dire j, "Une partie est en cours, attends la suivante."
    retour rien
  fin
  si j dans inscrits alors retour rien
  si longueur(inscrits) >= MAX_JOUEURS alors
    dire j, "La partie est pleine ({MAX_JOUEURS} joueurs)."
    retour rien
  fin
  ajouter(inscrits, j)
  annoncer "🐍 {j.nom} rejoint la partie ({longueur(inscrits)}/{MAX_JOUEURS})."
  hud_lobby()
fin

fonction preparer_serpent(s, k)
  local d = DEPARTS[k]
  s.dir = d[3]
  s.file_dir = []
  s.couleur = COULEURS[k]
  s.en_vie = vrai
  s.grandir = 0
  s.vitesse_fin = 0
  // le corps : la tête puis les cases derrière elle
  s.corps = []
  local c = idx(d[1], d[2])
  ajouter(s.corps, c)
  repeter LONGUEUR_DEPART - 1 fois
    c = voisine(c, oppose(d[3]))
    ajouter(s.corps, c)
  fin
fin

fonction lancer()
  si phase != "lobby" alors retour rien
  local presents = []
  pour chaque p dans inscrits
    si p.present alors ajouter(presents, p)
  fin
  inscrits = presents
  si longueur(inscrits) = 0 alors
    annoncer "Personne n'est inscrit (!snake)."
    retour rien
  fin
  phase = "jeu"
  serpents = melanger(inscrits)
  fruits = []
  pour k de 1 a longueur(serpents)
    local s = serpents[k]
    preparer_serpent(s, k)
    dire s, "🐍 Tu es le serpent {NOMS_COUL[k]} ! Flèches du clavier pour tourner (clique d'abord dans la room)."
  fin
  repeter NB_FRUITS fois
    ajouter_fruit(1)
  fin
  dessiner()
  annoncer "🐍 3…"
  attendre 1
  annoncer "🐍 2…"
  attendre 1
  annoncer "🐍 1… GO !"
  attendre 1
  fin_partie_t = maintenant() + DUREE
  pas_n = 0
  boucle()
fin

fonction boucle()
  local seul = longueur(serpents) = 1
  tant que phase = "jeu"
    pas_n += 1
    // tout le monde avance d'une case ; ceux qui ont ⚡ avancent une case de plus un pas sur deux
    avancer(vivants())
    si pas_n % 2 = 0 alors
      local rapides = []
      pour chaque s dans vivants()
        si s.vitesse_fin > maintenant() alors ajouter(rapides, s)
      fin
      si longueur(rapides) > 0 alors avancer(rapides)
    fin
    // ceux qui ont quitté la room
    pour chaque s dans vivants()
      si non s.present alors eliminer(s)
    fin
    dessiner()
    afficher_hud()
    local v = vivants()
    si longueur(v) = 0 ou (non seul et longueur(v) = 1) ou maintenant() >= fin_partie_t alors
      fin_de_partie()
      retour rien
    fin
    attendre TICK
  fin
fin

fonction fin_de_partie()
  phase = "fini"
  local v = vivants()
  local gagnant = rien
  si longueur(serpents) > 1 et longueur(v) = 1 alors
    gagnant = v[1]
  sinon
    // le plus long (vivants d'abord)
    pour chaque s dans v
      si gagnant = rien ou longueur(s.corps) > longueur(gagnant.corps) alors gagnant = s
    fin
  fin
  pour chaque s dans v
    si longueur(s.corps) > record alors
      record = longueur(s.corps)
      record_nom = s.nom
    fin
  fin
  si gagnant != rien alors
    annoncer "🏆 {gagnant.nom} gagne avec un serpent de {longueur(gagnant.corps)} !"
  sinon si longueur(serpents) = 1 alors
    annoncer "🐍 Partie finie ! Record : {record} ({record_nom})."
  sinon
    annoncer "💥 Tout le monde est éliminé : égalité !"
  fin
  attendre 4
  nettoyer()
fin

fonction nettoyer()
  pour chaque t dans tete_vue
    etiquette t, rien
  fin
  tete_vue = []
  pour chaque f dans fruits
    etiquette plateau[f[1]], rien
  fin
  fruits = []
  pour chaque s dans serpents
    s.en_vie = faux
    s.corps = []
  fin
  serpents = []
  inscrits = []
  phase = "lobby"
  dessiner()
  hud_lobby()
fin

// ============================== événements ==============================
au demarrage
  plateau = remplir(zone(BX, BY, BX + W - 1, BY + H - 1), "bb_patch1", C_VIDE)
  vu = []
  repeter W * H fois
    ajouter(vu, C_VIDE)
  fin
  hud_lobby()
fin

quand entre
  attendre 0.5
  dire "🐍 Snake ! Tape !snake pour t'inscrire, puis joue aux flèches du clavier."
fin

quand touche
  si phase != "jeu" ou moi pas dans serpents ou non moi.en_vie alors stop
  si touche = "espace" alors stop
  si longueur(moi.file_dir) < 2 alors ajouter(moi.file_dir, touche)
fin

quand dit
  local m = minuscules(message)
  si m = "!snake" alors
    inscrire(moi)
  sinon si m = "!quitter" alors
    si phase = "lobby" et moi dans inscrits alors
      retirer(inscrits, moi)
      hud_lobby()
    fin
  sinon si m = "!start" alors
    si non est_admin(moi) alors
      dire "Seuls les organisateurs peuvent lancer la partie."
      stop
    fin
    lancer()
  sinon si m = "!reset" alors
    si non est_admin(moi) alors stop
    annoncer "Partie arrêtée par {moi.nom}."
    nettoyer()
  fin
fin

// ============================== tests ==============================
test "la grille"
  verifier cx(idx(5, 7)) = 5 et cy(idx(5, 7)) = 7, "aller-retour case ↔ numéro"
  verifier voisine(idx(0, 0), "gauche") = idx(W - 1, 0) et voisine(idx(W - 1, 3), "droite") = idx(0, 3), "on traverse les bords gauche et droit"
  verifier voisine(idx(4, 0), "haut") = idx(4, H - 1) et voisine(idx(4, H - 1), "bas") = idx(4, 0), "et ceux du haut et du bas"
  verifier voisine(idx(4, 4), "haut") = idx(4, 3), "vers le haut"
  verifier oppose("haut") = "bas" et oppose("gauche") = "droite", "demi-tour"
fin

test "un serpent avance, mange et grandit"
  serpents = [moi]
  fruits = []
  preparer_serpent(moi, 1)
  verifier longueur(moi.corps) = LONGUEUR_DEPART et moi.corps[1] = idx(3, 2), "3 cases, tête en (3, 2)"
  fruits = [[idx(4, 2), 1]]
  avancer([moi])
  verifier moi.corps[1] = idx(4, 2) et longueur(moi.corps) = 3, "il avance d'une case vers la droite"
  verifier moi.grandir = 1, "il a mangé le fruit"
  avancer([moi])
  verifier longueur(moi.corps) = 4, "et il grandit au pas suivant"
fin

test "pas de demi-tour"
  serpents = [moi]
  fruits = []
  preparer_serpent(moi, 1)
  moi.file_dir = ["gauche"]
  avancer([moi])
  verifier moi.dir = "droite" et moi.en_vie, "la flèche gauche est ignorée (demi-tour)"
  moi.file_dir = ["bas", "gauche"]
  avancer([moi])
  avancer([moi])
  verifier moi.dir = "gauche", "deux touches de suite : bas puis gauche"
fin

test "les chocs"
  serpents = [moi]
  fruits = []
  preparer_serpent(moi, 1)
  moi.file_dir = ["haut"]
  avancer([moi])
  avancer([moi])
  verifier moi.en_vie et cy(moi.corps[1]) = 0, "tout en haut du plateau"
  avancer([moi])
  verifier moi.en_vie et cy(moi.corps[1]) = H - 1, "pas de mur : il ressort en bas du plateau"
  // un deuxième serpent en travers du chemin
  moi.corps = [idx(10, 5), idx(9, 5), idx(8, 5)]
  moi.dir = "droite"
  moi.file_dir = []
  fruits = []
  serpents = [moi]
  moi.corps = moi.corps + [idx(11, 6), idx(11, 5), idx(11, 4)]
  avancer([moi])
  verifier non moi.en_vie, "entrer dans un corps élimine"
  verifier longueur(fruits) >= 1, "le corps devient des fruits"
fin

test "se mordre la queue"
  serpents = [moi]
  fruits = []
  preparer_serpent(moi, 5)
  moi.corps = [idx(5, 5), idx(4, 5), idx(4, 6), idx(5, 6), idx(6, 6), idx(6, 5)]
  moi.dir = "droite"
  moi.file_dir = ["bas"]
  avancer([moi])
  verifier non moi.en_vie, "entrer dans son propre corps élimine"
  preparer_serpent(moi, 5)
  moi.corps = [idx(5, 5), idx(5, 6), idx(4, 6), idx(4, 5)]
  moi.dir = "haut"
  moi.file_dir = ["gauche"]
  avancer([moi])
  verifier moi.en_vie, "mais on peut entrer sur la case que la queue vient de quitter"
fin

test "les bonus"
  serpents = [moi]
  fruits = []
  preparer_serpent(moi, 1)
  moi.corps = [idx(10, 5), idx(9, 5), idx(8, 5), idx(7, 5), idx(6, 5), idx(5, 5), idx(4, 5), idx(3, 5)]
  fruits = [[idx(11, 5), 3]]
  avancer([moi])
  verifier longueur(moi.corps) = 4, "✂ coupe la queue en deux"
  fruits = [[idx(12, 5), 2]]
  avancer([moi])
  verifier moi.vitesse_fin > maintenant(), "⚡ donne de la vitesse"
fin
