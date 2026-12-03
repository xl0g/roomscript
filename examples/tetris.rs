// ============================ TETRIS ============================
// Marche sur la dalle JAUNE pour jouer, puis :
//   ← →  déplacer     ↑  tourner     ↓  descendre     Espace  chute directe
// (clique dans la room avant de jouer : si le champ du chat contient du texte, les flèches vont au chat)
// Tags : #grille (200 dalles, rangée par rangée, du haut vers le bas), #apercu (4 x 4), #jouer

LARG = 10
HAUT = 20
VIDE = 1                                   // dalle Banzai grise
TEINTES = [10, 13, 4, 8, 5, 11, 14]        // I cyan · O jaune · T violet · S vert · Z rose · J bleu · L orange
FANTOMES = [9, 12, 3, 6, 3, 9, 12]         // dalles grises à pois de la même couleur : où la pièce va tomber
DELAI_POSE = 0.6                           // secondes pour glisser la pièce une fois qu'elle touche
FORMES = [
  [[0, 1], [1, 1], [2, 1], [3, 1]],        // I
  [[1, 0], [2, 0], [1, 1], [2, 1]],        // O
  [[1, 0], [0, 1], [1, 1], [2, 1]],        // T
  [[1, 0], [2, 0], [0, 1], [1, 1]],        // S
  [[0, 0], [1, 0], [1, 1], [2, 1]],        // Z
  [[0, 0], [0, 1], [1, 1], [2, 1]],        // J
  [[2, 0], [0, 1], [1, 1], [2, 1]]         // L
]
POINTS = [0, 100, 300, 500, 800]           // 0, 1, 2, 3, 4 lignes (× niveau)

cases = #grille
apercu = #apercu
en_jeu = faux
joueur = rien
record = 0
record_nom = "personne"
touches = []
grille = []                                // grille[y][x] : 0 = vide, sinon le numéro de la pièce (1 à 7)
ecran = []                                 // l'état affiché de chaque dalle (pour ne changer que le nécessaire)
fantome = []                               // les cases où la pièce atterrira
au_sol = 0                                 // depuis quand la pièce touche (0 = elle ne touche pas)
piece = 0
suivante = 1
cellules = []                              // la pièce qui tombe, relative à (px, py)
piece_abs = []                             // ses cases sur le plateau
px = 0
py = 0
score = 0
lignes = 0
niveau = 1
prochaine = 0

au demarrage
  vider_plateau()
  hud "TETRIS · marche sur la dalle JAUNE pour jouer"
fin

quand entre
  dire "Bienvenue au Tetris ! Dalle JAUNE pour jouer, puis les flèches du clavier (↑ tourne, Espace fait tomber)."
fin

// ---------------- la partie ----------------
quand marche sur #jouer
  si en_jeu alors
    dire "{joueur.nom} est déjà en train de jouer, attends ton tour !"
    stop
  fin
  joueur = moi
  en_jeu = vrai
  score = 0
  lignes = 0
  niveau = 1
  touches = []
  vider_plateau()
  suivante = hasard(1, 7)
  dire "À toi ! ← → déplacer · ↑ tourner · ↓ descendre · Espace : chute directe."
  annoncer "{moi.nom} commence une partie de Tetris !"
  attendre 1
  nouvelle_piece()
  afficher_hud()
  prochaine = maintenant() + intervalle()
  tant que en_jeu
    tant que en_jeu et longueur(touches) > 0
      action(defiler(touches))
    fin
    si en_jeu et maintenant() >= prochaine alors
      descendre()
      prochaine = maintenant() + intervalle()
      si au_sol > 0 alors prochaine = min(prochaine, au_sol + DELAI_POSE)
    fin
    attendre 0.05
  fin
fin

quand touche
  si en_jeu et moi = joueur et longueur(touches) < 4 alors ajouter(touches, touche)
fin

quand sort
  si en_jeu et moi = joueur alors fin_partie()
fin

fonction action(t)
  si t = "gauche" alors bouger(cellules, px - 1, py)
  si t = "droite" alors bouger(cellules, px + 1, py)
  si t = "haut" alors tourner()
  si t = "bas" alors
    si bouger(cellules, px, py + 1) alors
      score += 1
      au_sol = 0
      prochaine = maintenant() + intervalle()
    sinon
      descendre()
    fin
  fin
  si t = "espace" alors
    tant que bouger(cellules, px, py + 1)
      score += 2
    fin
    figer()
    prochaine = maintenant() + intervalle()
  fin
fin

fonction intervalle()
  retour max(0.15, 1.0 - (niveau - 1) * 0.06)
fin

// ---------------- les pièces ----------------
fonction nouvelle_piece()
  piece = suivante
  suivante = hasard(1, 7)
  cellules = FORMES[piece]
  px = 4
  py = 1
  au_sol = 0
  piece_abs = []
  fantome = []
  dessiner_apercu()
  si non bouger(cellules, px, py) alors fin_partie()
fin

fonction absolues(cells, ox, oy)
  local out = []
  pour chaque c dans cells
    ajouter(out, [ox + c[1], oy + c[2]])
  fin
  retour out
fin

fonction libre(x, y)
  si x < 1 ou x > LARG ou y > HAUT alors retour faux
  si y < 1 alors retour vrai
  retour grille[y][x] = 0
fin

fonction possible(cells, ox, oy)
  pour chaque c dans absolues(cells, ox, oy)
    si non libre(c[1], c[2]) alors retour faux
  fin
  retour vrai
fin

// déplace (ou tourne) la pièce si la place est libre, et ne repeint que les dalles qui changent
fonction bouger(cells, ox, oy)
  si non possible(cells, ox, oy) alors retour faux
  local avant = piece_abs + fantome
  cellules = cells
  px = ox
  py = oy
  piece_abs = absolues(cellules, px, py)
  local fy = py
  tant que possible(cellules, px, fy + 1)
    fy += 1
  fin
  fantome = absolues(cellules, px, fy)
  rafraichir(avant + fantome + piece_abs)
  retour vrai
fin

fonction tourner()
  si piece = 2 alors retour faux                // le carré ne tourne pas
  local n = 2
  si piece = 1 alors n = 3                       // la barre tourne dans un carré de 4
  local r = []
  pour chaque c dans cellules
    ajouter(r, [n - c[2], c[1]])
  fin
  pour chaque d dans [0, -1, 1, -2, 2]           // si ça cogne, on essaie de décaler un peu
    si bouger(r, px + d, py) alors retour vrai
  fin
  retour faux
fin

// la pièce descend d'une case ; quand elle touche, on lui laisse DELAI_POSE secondes avant de la figer
fonction descendre()
  si bouger(cellules, px, py + 1) alors
    au_sol = 0
  sinon si au_sol = 0 alors
    au_sol = maintenant()
  sinon si maintenant() - au_sol >= DELAI_POSE alors
    figer()
  fin
fin

// la pièce se fige : lignes complètes, score, pièce suivante
fonction figer()
  pour chaque c dans piece_abs
    si c[2] < 1 alors
      fin_partie()
      retour rien
    fin
    grille[c[2]][c[1]] = piece
  fin
  piece_abs = []
  fantome = []
  au_sol = 0
  local reste = []
  pour chaque l dans grille
    si 0 dans l alors ajouter(reste, l)
  fin
  local pleines = HAUT - longueur(reste)
  si pleines > 0 alors
    local nouvelles = []
    repeter pleines fois
      ajouter(nouvelles, ligne_vide())
    fin
    grille = nouvelles + reste
    lignes += pleines
    score += POINTS[pleines + 1] * niveau
    local ancien = niveau
    niveau = 1 + plancher(lignes / 10)
    tout_rafraichir()
    si pleines = 4 alors annoncer "TETRIS ! {joueur.nom} efface 4 lignes d'un coup !"
    si niveau > ancien alors annoncer "Niveau {niveau} : ça accélère !"
  fin
  afficher_hud()
  nouvelle_piece()
fin

fonction fin_partie()
  si non en_jeu alors retour rien
  en_jeu = faux
  annoncer "GAME OVER ! {joueur.nom} : {score} points, {lignes} lignes, niveau {niveau}."
  si score > record alors
    record = score
    record_nom = joueur.nom
    annoncer "NOUVEAU RECORD : {record} points !"
  fin
  hud "TETRIS · Game over : {score} pts · Record : {record} ({record_nom}) · dalle JAUNE pour rejouer"
  joueur = rien
fin

// ---------------- affichage ----------------
fonction ligne_vide()
  local l = []
  repeter LARG fois
    ajouter(l, 0)
  fin
  retour l
fin

fonction teinte(v)
  si v = 0 alors retour VIDE
  retour TEINTES[v]
fin

// l'état que doit afficher la dalle (x, y) : la pièce, son fantôme, ou la grille
fonction voulu(x, y)
  local c = [x, y]
  si c dans piece_abs alors retour TEINTES[piece]
  si c dans fantome alors retour FANTOMES[piece]
  retour teinte(grille[y][x])
fin

fonction vider_plateau()
  grille = []
  ecran = []
  repeter HAUT fois
    ajouter(grille, ligne_vide())
    local e = []
    repeter LARG fois
      ajouter(e, VIDE)
    fin
    ajouter(ecran, e)
  fin
  piece_abs = []
  fantome = []
  etat cases, VIDE
  etat apercu, VIDE
fin

fonction rafraichir(liste)
  pour chaque c dans liste
    local x = c[1]
    local y = c[2]
    si y >= 1 et y <= HAUT et x >= 1 et x <= LARG alors
      local v = voulu(x, y)
      si ecran[y][x] != v alors
        ecran[y][x] = v
        etat cases[(y - 1) * LARG + x], v
      fin
    fin
  fin
fin

fonction tout_rafraichir()
  pour y de 1 a HAUT
    pour x de 1 a LARG
      local v = voulu(x, y)
      si ecran[y][x] != v alors
        ecran[y][x] = v
        etat cases[(y - 1) * LARG + x], v
      fin
    fin
  fin
fin

fonction dessiner_apercu()
  etat apercu, VIDE
  pour chaque c dans FORMES[suivante]
    etat apercu[c[2] * 4 + c[1] + 1], TEINTES[suivante]
  fin
fin

fonction afficher_hud()
  hud "TETRIS · {joueur.nom}    Score : {score}    Lignes : {lignes}    Niveau : {niveau}    ·    Record : {record} ({record_nom})"
fin
