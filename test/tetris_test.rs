// ---------- tests (ajoutés après tetris.rs, lancés sans room) ----------
fonction montrer(titre)
  log "== " + titre + "  score=" + score + " lignes=" + lignes + " niveau=" + niveau
  pour y de 1 a HAUT
    local l = ""
    pour x de 1 a LARG
      local v = cases[(y - 1) * LARG + x].etat
      local ch = "."
      si v != VIDE alors ch = texte(position(TEINTES, v))
      si position(FANTOMES, v) > 0 alors ch = "o"
      l = l + ch
    fin
    si l != ".........." alors log texte(y) + " " + l
  fin
fin

fonction controler()
  // ce qui est affiché doit correspondre à la grille + la pièce
  pour y de 1 a HAUT
    pour x de 1 a LARG
      si cases[(y - 1) * LARG + x].etat != voulu(x, y) alors log "INCOHÉRENCE en " + x + "," + y
    fin
  fin
  si longueur(grille) != HAUT alors log "INCOHÉRENCE : " + longueur(grille) + " rangées"
fin

joueur = moi
en_jeu = vrai
vider_plateau()

// 1) une ligne : on remplit le bas sauf la colonne 10, puis une barre verticale tout à droite
pour x de 1 a 9
  grille[20][x] = 3
fin
tout_rafraichir()
suivante = 1
nouvelle_piece()
action("haut")
repeter 6 fois
  action("droite")
fin
montrer("barre verticale à droite, avant la chute")
action("espace")
montrer("après la chute (une ligne effacée, il reste 3 cases de barre)")
controler()

// 2) un vrai TETRIS : 4 rangées pleines sauf la colonne 1
vider_plateau()
score = 0
lignes = 0
pour y de 17 a 20
  pour x de 2 a 10
    grille[y][x] = 6
  fin
fin
tout_rafraichir()
suivante = 1
nouvelle_piece()
action("haut")
repeter 6 fois
  action("gauche")
fin
action("espace")
montrer("tetris (4 lignes) : la grille doit être vide sauf la nouvelle pièce")
controler()

// 3) rotation de chaque pièce 4 fois : elle revient à sa forme de départ
pour p de 1 a 7
  vider_plateau()
  suivante = p
  nouvelle_piece()
  local depart = piece_abs
  repeter 4 fois
    action("haut")
  fin
  si texte(piece_abs) != texte(depart) alors log "rotation pièce " + p + " : " + texte(depart) + " -> " + texte(piece_abs)
fin

// 4) partie au hasard jusqu'au game over
vider_plateau()
score = 0
lignes = 0
niveau = 1
en_jeu = vrai
suivante = hasard(1, 7)
nouvelle_piece()
local coups = 0
tant que en_jeu et coups < 400
  action(hasard(["gauche", "droite", "haut", "bas", "gauche", "droite", "haut", "espace"]))
  coups += 1
  si coups % 50 = 0 alors controler()
fin
montrer("partie au hasard, après " + coups + " coups (en_jeu=" + en_jeu + ")")
