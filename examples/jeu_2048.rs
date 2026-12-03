// ================================== 2048 ==================================
// Fais glisser les tuiles aux flèches : deux tuiles identiques qui se touchent fusionnent (2+2=4, 4+4=8…).
// Atteins 2048 ! Une nouvelle tuile (2 ou 4) apparaît après chaque coup ; c'est perdu quand plus rien ne bouge.
// Le script construit le plateau lui-même : 4 x 4 cases de 2 x 2 dalles, le nombre écrit au-dessus de chaque case.
//
//   Marche sur la dalle « ▶ 2048 » pour jouer, puis : ← → ↑ ↓
//   (clique dans la room avant de jouer : si le champ du chat contient du texte, les flèches vont au chat)
//   !reset dans le chat : abandonner la partie en cours
//
// Sur l'écran, ← et → vont en diagonale (haut-gauche / bas-droite), ↑ et ↓ dans l'autre diagonale.

// ---------- La carte ----------
X0 = 12                       // coin du plateau (11 x 11 dalles : 4 cases de 2 + 3 joints)
Y0 = 2
PLACE_JOUER = case(6, 9)

// ---------- Couleurs (dalles Banzai) ----------
C_JOINT = 0                   // noir
VALEURS = [0, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096]
COULEURS = [1, 9, 12, 14, 13, 5, 4, 7, 8, 10, 11, 3, 3]          // une couleur par valeur (0 = case vide, grise)
TEXTE_COUL = ["#ffffff", "#ffffff", "#ffffff", "#ffffff", "#3a2a00", "#ffffff", "#ffffff", "#ffffff",
              "#ffffff", "#003040", "#ffffff", "#ffe27a", "#ffe27a"]

// ---------- État ----------
dalles = []                   // les 121 dalles du plateau, rangée par rangée
grille = []                   // 16 cases : grille[(r - 1) * 4 + c], 0 = vide
affiche = []                  // la valeur affichée sur chaque case (pour ne changer que le nécessaire)
t_jouer = rien
en_jeu = faux
joueur = rien
score = 0
gagne = faux
touches = []
record = 0
record_nom = "personne"
record_tuile = 0

// ============================== la logique (testée plus bas) ==============================
// fait glisser une ligne de 4 vers le début : renvoie [nouvelle ligne, points gagnés]
fonction glisser_ligne(l)
  local vals = []
  pour chaque v dans l
    si v != 0 alors ajouter(vals, v)
  fin
  local out = []
  local points = 0
  local i = 1
  tant que i <= longueur(vals)
    si i < longueur(vals) et vals[i] = vals[i + 1] alors
      ajouter(out, vals[i] * 2)
      points += vals[i] * 2
      i += 2
    sinon
      ajouter(out, vals[i])
      i += 1
    fin
  fin
  tant que longueur(out) < 4
    ajouter(out, 0)
  fin
  retour [out, points]
fin

// les 4 indices d'une ligne, dans le sens où les tuiles glissent
fonction indices_ligne(dir, k)
  local out = []
  pour j de 1 a 4
    si dir = "gauche" alors ajouter(out, (k - 1) * 4 + j)
    si dir = "droite" alors ajouter(out, (k - 1) * 4 + 5 - j)
    si dir = "haut" alors ajouter(out, (j - 1) * 4 + k)
    si dir = "bas" alors ajouter(out, (4 - j) * 4 + k)
  fin
  retour out
fin

// joue un coup sur la grille g (modifiée) : renvoie [a bougé, points]
fonction coup(g, dir)
  local bouge = faux
  local points = 0
  pour k de 1 a 4
    local idx = indices_ligne(dir, k)
    local ligne = []
    pour chaque i dans idx
      ajouter(ligne, g[i])
    fin
    local r = glisser_ligne(ligne)
    points += r[2]
    pour j de 1 a 4
      si g[idx[j]] != r[1][j] alors bouge = vrai
      g[idx[j]] = r[1][j]
    fin
  fin
  retour [bouge, points]
fin

fonction peut_jouer(g)
  pour r de 1 a 4
    pour c de 1 a 4
      local v = g[(r - 1) * 4 + c]
      si v = 0 alors retour vrai
      si c < 4 et g[(r - 1) * 4 + c + 1] = v alors retour vrai
      si r < 4 et g[r * 4 + c] = v alors retour vrai
    fin
  fin
  retour faux
fin

fonction nouvelle_tuile(g)
  local vides = []
  pour i de 1 a 16
    si g[i] = 0 alors ajouter(vides, i)
  fin
  si longueur(vides) = 0 alors retour rien
  local v = 2
  si hasard(1, 10) = 1 alors v = 4
  g[hasard(vides)] = v
fin

fonction plus_grande(g)
  retour max(g)
fin

// ============================== l'affichage ==============================
fonction dalle_xy(x, y)
  retour dalles[(y - Y0) * 11 + (x - X0) + 1]
fin

// les 4 dalles d'une case (c, r) ; la dernière (devant) porte le nombre
fonction dalles_case(c, r)
  local x = X0 + (c - 1) * 3
  local y = Y0 + (r - 1) * 3
  retour [dalle_xy(x, y), dalle_xy(x + 1, y), dalle_xy(x, y + 1), dalle_xy(x + 1, y + 1)]
fin

fonction construire()
  dalles = remplir(zone(X0, Y0, X0 + 10, Y0 + 10), "bb_patch1", C_JOINT)
  affiche = []
  pour i de 1 a 16
    ajouter(affiche, -1)
  fin
  t_jouer = poser("bb_patch1", PLACE_JOUER)
  etat t_jouer, 13
  etiquette t_jouer, "▶ 2048", "#ffe27a"
fin

fonction dessiner()
  pour r de 1 a 4
    pour c de 1 a 4
      local i = (r - 1) * 4 + c
      local v = grille[i]
      si affiche[i] != v alors
        affiche[i] = v
        local p = position(VALEURS, v)
        si p = 0 alors p = longueur(VALEURS)
        local d = dalles_case(c, r)
        etat d, COULEURS[p]
        si v = 0 alors
          etiquette d[4], rien
        sinon
          etiquette d[4], texte(v), TEXTE_COUL[p]
        fin
      fin
    fin
  fin
fin

fonction afficher_hud()
  si joueur = rien alors retour rien
  hud "🔢 2048   ·   {joueur.nom}   ·   score {score}   ·   meilleure tuile {plus_grande(grille)}   ·   record : {record} ({record_nom})"
fin

fonction vider()
  grille = []
  pour i de 1 a 16
    ajouter(grille, 0)
  fin
fin

// ============================== la partie ==============================
au demarrage
  construire()
  vider()
  dessiner()
  hud "🔢 2048   ·   marche sur la dalle « ▶ 2048 » pour jouer"
fin

quand entre
  attendre 0.5
  dire "🔢 2048 ! Marche sur la dalle « ▶ 2048 », puis joue aux flèches du clavier."
fin

quand marche sur t_jouer
  si en_jeu alors
    dire "{joueur.nom} joue déjà, attends ton tour !"
    stop
  fin
  en_jeu = vrai
  joueur = moi
  score = 0
  gagne = faux
  touches = []
  vider()
  nouvelle_tuile(grille)
  nouvelle_tuile(grille)
  dessiner()
  afficher_hud()
  dire "À toi ! Flèches pour faire glisser les tuiles. Objectif : 2048."
  tant que en_jeu
    tant que en_jeu et longueur(touches) > 0
      jouer_touche(defiler(touches))
    fin
    attendre 0.05
  fin
fin

fonction jouer_touche(t)
  si t = "espace" alors retour rien
  local r = coup(grille, t)
  si non r[1] alors retour rien
  score += r[2]
  nouvelle_tuile(grille)
  dessiner()
  afficher_hud()
  si non gagne et plus_grande(grille) >= 2048 alors
    gagne = vrai
    annoncer "🏆 {joueur.nom} atteint 2048 ! (tu peux continuer pour battre le record)"
  fin
  si non peut_jouer(grille) alors fin_partie("plus aucun coup possible")
fin

fonction fin_partie(raison)
  si non en_jeu alors retour rien
  en_jeu = faux
  local tuile = plus_grande(grille)
  annoncer "🔢 Fin de partie pour {joueur.nom} ({raison}) : {score} points, meilleure tuile {tuile}."
  si score > record alors
    record = score
    record_nom = joueur.nom
    record_tuile = tuile
    annoncer "🏆 Nouveau record : {score} points !"
  fin
  hud "🔢 2048   ·   dernier score : {score}   ·   record : {record} ({record_nom})   ·   dalle « ▶ 2048 » pour rejouer"
  joueur = rien
fin

quand touche
  si en_jeu et moi = joueur et longueur(touches) < 4 alors ajouter(touches, touche)
fin

quand dit "!reset"
  si en_jeu et moi = joueur alors fin_partie("abandon")
fin

quand sort
  si en_jeu et moi = joueur alors fin_partie("parti(e) de la room")
fin

// ============================== tests ==============================
test "glisser une ligne"
  verifier texte(glisser_ligne([2, 2, 2, 2])) = texte([[4, 4, 0, 0], 8]), "2 2 2 2 → 4 4 (8 points)"
  verifier texte(glisser_ligne([2, 0, 2, 4])[1]) = texte([4, 4, 0, 0]), "2 _ 2 4 → 4 4"
  verifier texte(glisser_ligne([4, 4, 8, 0])[1]) = texte([8, 8, 0, 0]), "une tuile ne fusionne qu'une fois par coup"
  verifier texte(glisser_ligne([2, 4, 8, 16])[1]) = texte([2, 4, 8, 16]), "rien à fusionner"
  verifier texte(glisser_ligne([0, 0, 0, 2])[1]) = texte([2, 0, 0, 0]), "glisse jusqu'au bord"
fin

test "les quatre directions"
  local g = [2, 2, 0, 0,  0, 0, 0, 0,  0, 0, 0, 0,  0, 0, 0, 2]
  local r = coup(g, "droite")
  verifier r[1] et r[2] = 4, "à droite : 2+2 fusionnent"
  verifier g[4] = 4 et g[16] = 2, "la tuile fusionnée est au bord droit"
  coup(g, "bas")
  verifier g[16] = 2 et g[12] = 4 et g[4] = 0, "en bas : le 4 descend sur le 2 sans fusionner"
  local h = [0, 0, 0, 0,  0, 0, 0, 0,  0, 0, 0, 0,  0, 0, 0, 0]
  verifier non coup(h, "gauche")[1], "grille vide : rien ne bouge"
fin

test "la fin de partie"
  local pleine = [2, 4, 2, 4,  4, 2, 4, 2,  2, 4, 2, 4,  4, 2, 4, 2]
  verifier non peut_jouer(pleine), "pleine et sans paire : perdu"
  pleine[2] = 2
  verifier peut_jouer(pleine), "une paire côte à côte : on peut encore jouer"
  local g = [2, 0, 0, 0,  0, 0, 0, 0,  0, 0, 0, 0,  0, 0, 0, 0]
  nouvelle_tuile(g)
  local n = 0
  pour chaque v dans g
    si v != 0 alors n += 1
  fin
  verifier n = 2, "une nouvelle tuile apparaît sur une case vide"
fin

test "le plateau et l'affichage"
  construire()
  verifier longueur(dalles) = 121, "11 x 11 dalles"
  verifier dalles_case(4, 4)[4].x = X0 + 10 et dalles_case(4, 4)[4].y = Y0 + 10, "la case en bas à droite"
  vider()
  grille[1] = 2048
  dessiner()
  verifier dalles_case(1, 1)[1].etat = COULEURS[position(VALEURS, 2048)], "la case 2048 a sa couleur"
  verifier dalles_case(2, 1)[1].etat = COULEURS[1], "une case vide est grise"
fin
