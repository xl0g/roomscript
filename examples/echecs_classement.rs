// ============================== ÉCHECS · avec classement ==============================
// Plan : à gauche (x 4-8) la zone des joueurs avec la porte ; à droite l'échiquier 8 x 8 (x 12-19, y 3-10), entouré
// de vide : personne ne marche dessus, on clique depuis la zone des joueurs. Plan : maps/echecs_magie.txt.
// Le script construit tout lui-même : l'échiquier (dalles Banzai), les pièces et les dalles de choix.
//
//   « ♔ Blancs » / « ♚ Noirs » : prendre une couleur (la partie démarre quand les deux sont prises)
//   « Contre l'ordi »          : jouer les Blancs contre l'ordinateur (niveau facile ou moyen)
//   « Nouvelle partie »        : tout remettre en place     ·     « 🏆 Classement » : les meilleurs joueurs
// Jouer : clique sur une de tes pièces (sa case devient jaune, ses coups sont à pois verts, les prises en orange),
// puis clique sur la case d'arrivée. Ou tape ton coup dans le chat : « e2e4 » (ou « e2 e4 », « e2-e4 »).
// Chat : !abandon · !classement · !stats
// Règles : échec, mat, pat, roque, prise en passant, promotion (en dame), nulle s'il ne reste que les deux rois ou
// après 50 coups sans prise ni coup de pion.
//
// Classement (points) : victoire contre un joueur 3, contre l'ordi moyen 2, contre l'ordi facile 1, nulle 1.
// Il est gardé tant que le script tourne (il repart de zéro si le script est relancé).
//
// Les pièces : les vrais furnis d'échecs (PIECES = "furnis"), ou des bots habillés en blanc et noir (PIECES = "bots")
// si le script n'a pas le droit de poser ces furnis (la console dit alors « poser : … »).
//
// Le plateau : B[i] pour la case i = (y - 1) * 8 + x ; x de 1 (colonne a) à 8 (h), y de 1 (rangée 8) à 8 (rangée 1).
// Pièces : 1 pion, 2 cavalier, 3 fou, 4 tour, 5 dame, 6 roi ; positif = blanc, négatif = noir.

// ---------- Réglages ----------
PIECES = "furnis"
// les furnis des pièces, dans l'ordre : pion, cavalier, fou, tour, dame, roi
FURNI_BLANC = ["chess_pawn", "chess_knight", "chess_bishop", "chess_rook", "chess_queen", "chess_king"]
FURNI_NOIR = ["BPchess", "BKchess", "BSchess", "RKchess", "BQchess", "chess_blueking"]
ROT_BLANC = 2
ROT_NOIR = 2

// ---------- La carte ----------
ECHIQUIER = zone(12, 3, 19, 10)
PLACE_BLANC = case(5, 9)
PLACE_NOIR = case(7, 9)
PLACE_ORDI = case(5, 11)
PLACE_RESET = case(7, 11)
PLACE_TOP = case(6, 13)

NOMS = ["Pion", "Cavalier", "Fou", "Tour", "Dame", "Roi"]
SYMB_B = ["♙", "♘", "♗", "♖", "♕", "♔"]
SYMB_N = ["♟", "♞", "♝", "♜", "♛", "♚"]
VALEURS = [1, 3, 3, 5, 9, 100]
LOOK_BLANC = "hd-180-1.ch-215-1408.lg-275-1408.sh-290-1408.hr-115-1408"
LOOK_NOIR = "hd-180-1.ch-215-110.lg-275-110.sh-290-110.hr-115-110"
DROIT = [[1, 0], [-1, 0], [0, 1], [0, -1]]
DIAG = [[1, 1], [1, -1], [-1, 1], [-1, -1]]
CAVALIER = [[1, 2], [2, 1], [-1, 2], [-2, 1], [1, -2], [2, -1], [-1, -2], [-2, -1]]
DEPART = [-4, -2, -3, -5, -6, -3, -2, -4]

// couleurs des dalles Banzai
CLAIRE = 1
FONCEE = 0
C_SELECTION = 13      // jaune
C_COUP = 6            // gris à pois verts
C_PRISE = 14          // orange
C_ECHEC = 5           // rose
C_DERNIER = 10        // bleu clair

cases = []           // les 64 dalles de l'échiquier, rangée par rangée
t_blanc = rien
t_noir = rien
t_ordi = rien
t_reset = rien
t_top = rien
B = []
piece_a = []          // la pièce (furni ou bot) posée sur chaque case
toutes_pieces = []    // les mêmes, pour « quand clique »
trait = 1             // 1 : aux Blancs, -1 : aux Noirs
r_bk = vrai
r_bq = vrai
r_nk = vrai
r_nq = vrai
ep = 0                // case de prise en passant possible (0 : aucune)
dernier = []
selection = 0
cibles = []
echec = faux
en_jeu = faux
ordi = faux
niveau = 1            // l'ordinateur : 1 facile, 2 moyen
joueur_blanc = rien
joueur_noir = rien
ecran = []
coups_joues = 0
coups_calmes = 0      // demi-coups sans prise ni coup de pion (règle des 50 coups)
trajets = []          // les bots en route : [bot, case d'arrivée, heure du départ]
en_preparation = faux // une nouvelle partie est en train d'être posée
prep_depuis = 0

// le classement : une ligne par joueur, dans ces listes
cl_noms = []
cl_points = []
cl_victoires = []
cl_nulles = []
cl_defaites = []

// ------------------------------ construction ------------------------------
fonction construire()
  cases = remplir(ECHIQUIER, "bb_patch1", CLAIRE)
  t_blanc = poser("bb_patch1", PLACE_BLANC)
  t_noir = poser("bb_patch1", PLACE_NOIR)
  t_ordi = poser("bb_patch1", PLACE_ORDI)
  t_reset = poser("bb_patch1", PLACE_RESET)
  t_top = poser("bb_patch1", PLACE_TOP)
  etat t_blanc, 10
  etat t_noir, 0
  etat t_ordi, 13
  etat t_reset, 4
  etat t_top, 14
  etiquette t_blanc, "♔ Blancs", "#ffffff"
  etiquette t_noir, "♚ Noirs", "#1b1b1b"
  etiquette t_ordi, "Contre l'ordi", "#ffe27a"
  etiquette t_reset, "Nouvelle partie", "#ff8a8a"
  etiquette t_top, "🏆 Classement", "#ffcf4a"
fin

// l'échiquier existe-t-il ? (sinon le plan de la room n'est pas le bon)
fonction plan_ok()
  si longueur(cases) = 64 alors retour vrai
  hud "♟ ÉCHECS   ·   il manque l'échiquier : importe le plan maps/echecs_magie.txt (éditeur de plan), puis relance le script"
  log "L'échiquier n'a que {longueur(cases)} case(s) sur 64 : le plan de la room n'a pas les cases x 12 à 19, y 3 à 10. Importe le plan maps/echecs_magie.txt avec l'éditeur de plan, puis relance le script."
  retour faux
fin

au demarrage
  construire()
  si plan_ok() alors nouvelle_partie()
fin

quand entre
  dire "♟ Bienvenue aux échecs ! Dalle « Blancs » ou « Noirs » pour jouer à deux, « Contre l'ordi » pour jouer seul."
  dire "Clique ta pièce puis sa case d'arrivée (ou tape ton coup : e2e4). !abandon · !classement · !stats"
fin

// ------------------------------ les places ------------------------------
quand marche sur t_blanc
  si en_jeu alors
    dire "Une partie est en cours."
    stop
  fin
  joueur_blanc = moi
  si joueur_noir = moi alors joueur_noir = rien
  ordi = faux
  annoncer "{moi.nom} prend les Blancs."
  si joueur_noir != rien alors commencer()
  si joueur_noir = rien alors afficher_hud()
fin

quand marche sur t_noir
  si en_jeu alors
    dire "Une partie est en cours."
    stop
  fin
  joueur_noir = moi
  si joueur_blanc = moi alors joueur_blanc = rien
  ordi = faux
  annoncer "{moi.nom} prend les Noirs."
  si joueur_blanc != rien alors commencer()
  si joueur_blanc = rien alors afficher_hud()
fin

quand marche sur t_ordi
  si en_jeu alors
    dire "Une partie est en cours."
    stop
  fin
  menu moi, "niveau", "Contre l'ordinateur", ["Facile (1 point si tu gagnes)", "Moyen (2 points si tu gagnes)", "Annuler"]
fin

quand choisit "niveau"
  si en_jeu ou choix < 1 ou choix > 2 alors stop
  niveau = choix
  joueur_blanc = moi
  joueur_noir = rien
  ordi = vrai
  commencer()
fin

quand marche sur t_reset
  si en_jeu et moi != joueur_blanc et moi != joueur_noir alors
    dire "Seuls les joueurs peuvent arrêter la partie."
    stop
  fin
  si en_jeu alors abandonner(moi)
  joueur_blanc = rien
  joueur_noir = rien
  ordi = faux
  si non plan_ok() alors
    dire "Il manque l'échiquier : le propriétaire doit importer le plan des échecs (éditeur de plan)."
    stop
  fin
  nouvelle_partie()
fin

quand marche sur t_top
  montrer_classement(moi)
fin

quand sort
  si en_jeu et (moi = joueur_blanc ou moi = joueur_noir) alors
    annoncer "{moi.nom} a quitté la room : il abandonne."
    abandonner(moi)
  fin
  si non en_jeu et (moi = joueur_blanc ou moi = joueur_noir) alors
    joueur_blanc = rien
    joueur_noir = rien
    afficher_hud()
  fin
fin

fonction commencer()
  si non plan_ok() alors
    annoncer "Il manque l'échiquier : le propriétaire doit importer le plan des échecs (éditeur de plan)."
    stop
  fin
  nouvelle_partie()
  en_jeu = vrai
  si ordi alors
    local n = "facile"
    si niveau = 2 alors n = "moyen"
    annoncer "{joueur_blanc.nom} (Blancs) contre l'ordinateur {n} (Noirs). Aux Blancs de jouer !"
  sinon
    annoncer "{joueur_blanc.nom} (Blancs) contre {joueur_noir.nom} (Noirs). Aux Blancs de jouer !"
  fin
  afficher_hud()
fin

// ------------------------------ les clics ------------------------------
quand clique cases
  local i = position(cases, cible)
  cliquer(moi, i)
fin

quand clique toutes_pieces
  local i = position(piece_a, cible)
  si i > 0 alors cliquer(moi, i)
fin

// ------------------------------ le chat ------------------------------
quand dit
  local m = minuscules(message)
  si m = "!abandon" alors
    si en_jeu et (moi = joueur_blanc ou moi = joueur_noir) alors
      annoncer "{moi.nom} abandonne."
      abandonner(moi)
    sinon
      dire "Tu ne joues pas de partie en ce moment."
    fin
    stop
  fin
  si m = "!classement" ou m = "!top" alors
    montrer_classement(moi)
    stop
  fin
  si m = "!stats" alors
    local k = position(cl_noms, moi.nom)
    si k = 0 alors
      dire "Tu n'as pas encore fini de partie."
    sinon
      dire "📊 {moi.nom} : {cl_points[k]} points · {cl_victoires[k]} victoire(s), {cl_nulles[k]} nulle(s), {cl_defaites[k]} défaite(s)."
    fin
    stop
  fin
  // un coup : « e2e4 », « e2 e4 » ou « e2-e4 »
  local t = ""
  si longueur(m) < 4 alors stop
  pour k de 1 a longueur(m)
    si m[k] != " " et m[k] != "-" alors t = t + m[k]
  fin
  si longueur(t) != 4 alors stop
  local de = case_de_nom(t[1] + t[2])
  local a = case_de_nom(t[3] + t[4])
  si de = 0 ou a = 0 alors stop
  selection = 0
  cibles = []
  cliquer(moi, de)
  si selection = de alors cliquer(moi, a)
fin

// « e2 » → numéro de case (0 si ce n'est pas une case)
fonction case_de_nom(n)
  local c = position("abcdefgh", n[1])
  local r = position("12345678", n[2])
  si c = 0 ou r = 0 alors retour 0
  retour idx(c, 9 - r)
fin

fonction nom_case(i)
  si i < 1 alors retour "?"
  retour "abcdefgh"[col(i)] + texte(9 - ran(i))
fin

fonction camp_de(j)
  si j = joueur_blanc et j = joueur_noir alors retour trait
  si j = joueur_blanc alors retour 1
  si j = joueur_noir alors retour -1
  retour 0
fin

fonction cliquer(j, i)
  si i < 1 alors retour rien
  si non en_jeu alors
    dire j, "Pas de partie en cours : prends une place (Blancs, Noirs ou Contre l'ordi)."
    retour rien
  fin
  local s = camp_de(j)
  si s = 0 alors
    dire j, "Tu regardes la partie : ce n'est pas toi qui joues."
    retour rien
  fin
  si s != trait alors
    dire j, "Ce n'est pas ton tour."
    retour rien
  fin
  si selection != 0 et i dans cibles alors
    jouer_depuis(selection, i)
    retour rien
  fin
  si B[i] * s > 0 et i != selection alors
    selection = i
    cibles = []
    pour chaque m dans coups_legaux(trait)
      si m[1] = i alors ajouter(cibles, m[2])
    fin
    si longueur(cibles) = 0 alors
      dire j, "Cette pièce ne peut pas bouger."
    sinon
      dire j, "{NOMS[abs(B[i])]} sélectionné : clique une case à pois verts (orange pour prendre)."
    fin
  sinon
    selection = 0
    cibles = []
  fin
  repeindre()
fin

fonction jouer_depuis(de, a)
  pour chaque m dans coups_legaux(trait)
    si m[1] = de et m[2] = a alors
      jouer(m)
      si ordi et en_jeu et trait = -1 alors
        attendre 1
        coup_ordi()
      fin
      retour rien
    fin
  fin
fin

// ------------------------------ les pièces : furnis ou bots ------------------------------
fonction creer_piece(i)
  si i < 1 ou i > longueur(piece_a) ou i > longueur(B) alors retour rien
  local p = B[i]
  local t = abs(p)
  local q = rien
  si PIECES = "bots" alors
    si p > 0 alors
      q = creer_bot(NOMS[t] + " blanc", LOOK_BLANC, cases[i])
      etiquette q, SYMB_B[t], "#ffffff"
    sinon
      q = creer_bot(NOMS[t] + " noir", LOOK_NOIR, cases[i])
      etiquette q, SYMB_N[t], "#1b1b1b"
    fin
  sinon
    si p > 0 alors
      q = poser(FURNI_BLANC[t], cases[i], ROT_BLANC)
    sinon
      q = poser(FURNI_NOIR[t], cases[i], ROT_NOIR)
    fin
  fin
  piece_a[i] = q
  si q != rien alors ajouter(toutes_pieces, q)
fin

fonction retirer_piece(i)
  si i < 1 ou i > longueur(piece_a) alors retour rien
  local q = piece_a[i]
  piece_a[i] = rien
  si q = rien alors retour rien
  retirer(toutes_pieces, q)
  supprimer q
fin

// Une pièce va sur sa case. Un furni y est posé tout de suite ; un bot y marche (le cavalier et la tour du roque
// sautent), et s'il reste bloqué par une autre pièce il est téléporté au bout de 2 secondes.
fonction deplacer_piece(q, i, sauter)
  si q = rien alors retour rien
  si PIECES != "bots" alors
    deplacer q, cases[i].x, cases[i].y
    retour rien
  fin
  si sauter alors
    tp q, cases[i]
  sinon
    marcher q, cases[i]
    ajouter(trajets, [q, i, maintenant()])
  fin
fin

toutes les 1 seconde
  si longueur(trajets) = 0 alors stop
  local reste = []
  pour chaque t dans trajets
    local b = t[1]
    si b.vivant et b.case != cases[t[2]].case alors
      si maintenant() - t[3] > 2 et non b.bouge alors
        tp b, cases[t[2]]
      sinon si maintenant() - t[3] > 6 alors
        tp b, cases[t[2]]
      sinon
        ajouter(reste, t)
      fin
    fin
  fin
  trajets = reste
fin

// ------------------------------ les règles ------------------------------
fonction idx(x, y)
  retour (y - 1) * 8 + x
fin

fonction col(i)
  retour (i - 1) % 8 + 1
fin

fonction ran(i)
  retour plancher((i - 1) / 8) + 1
fin

fonction piece_en(x, y)
  si x < 1 ou x > 8 ou y < 1 ou y > 8 alors retour 99
  retour B[idx(x, y)]
fin

// la case i est-elle attaquée par le camp s ?
fonction attaquee(i, s)
  local x = col(i)
  local y = ran(i)
  pour chaque dx dans [-1, 1]
    si piece_en(x + dx, y + s) = s alors retour vrai
  fin
  pour chaque d dans CAVALIER
    si piece_en(x + d[1], y + d[2]) = 2 * s alors retour vrai
  fin
  pour chaque d dans DIAG + DROIT
    si piece_en(x + d[1], y + d[2]) = 6 * s alors retour vrai
  fin
  pour chaque d dans DROIT
    si rayon(x, y, d, s, 4) alors retour vrai
  fin
  pour chaque d dans DIAG
    si rayon(x, y, d, s, 3) alors retour vrai
  fin
  retour faux
fin

// la première pièce dans la direction d est-elle une pièce t (ou une dame) du camp s ?
fonction rayon(x, y, d, s, t)
  local nx = x + d[1]
  local ny = y + d[2]
  tant que nx >= 1 et nx <= 8 et ny >= 1 et ny <= 8
    local p = B[idx(nx, ny)]
    si p != 0 alors retour p = t * s ou p = 5 * s
    nx += d[1]
    ny += d[2]
  fin
  retour faux
fin

fonction roi(s)
  retour position(B, 6 * s)
fin

fonction coups_pseudo(s)
  local res = []
  pour i de 1 a 64
    local p = B[i]
    si p * s > 0 alors
      local t = abs(p)
      local x = col(i)
      local y = ran(i)
      si t = 1 alors
        pion(res, i, x, y, s)
      sinon si t = 2 alors
        sauts(res, i, x, y, s, CAVALIER)
      sinon si t = 3 alors
        glisses(res, i, x, y, s, DIAG)
      sinon si t = 4 alors
        glisses(res, i, x, y, s, DROIT)
      sinon si t = 5 alors
        glisses(res, i, x, y, s, DIAG + DROIT)
      sinon
        sauts(res, i, x, y, s, DIAG + DROIT)
        roques(res, i, s)
      fin
    fin
  fin
  retour res
fin

fonction pion(res, i, x, y, s)
  local ny = y - s
  si ny < 1 ou ny > 8 alors retour rien
  si B[idx(x, ny)] = 0 alors
    ajouter(res, [i, idx(x, ny)])
    local depart = 7
    si s = -1 alors depart = 2
    si y = depart et B[idx(x, ny - s)] = 0 alors ajouter(res, [i, idx(x, ny - s)])
  fin
  pour chaque dx dans [-1, 1]
    local nx = x + dx
    si nx >= 1 et nx <= 8 alors
      local j = idx(nx, ny)
      si B[j] * s < 0 ou (j = ep et B[j] = 0) alors ajouter(res, [i, j])
    fin
  fin
fin

fonction sauts(res, i, x, y, s, deltas)
  pour chaque d dans deltas
    local p = piece_en(x + d[1], y + d[2])
    si p != 99 et p * s <= 0 alors ajouter(res, [i, idx(x + d[1], y + d[2])])
  fin
fin

fonction glisses(res, i, x, y, s, deltas)
  pour chaque d dans deltas
    local nx = x + d[1]
    local ny = y + d[2]
    tant que nx >= 1 et nx <= 8 et ny >= 1 et ny <= 8
      local p = B[idx(nx, ny)]
      si p * s > 0 alors sortir
      ajouter(res, [i, idx(nx, ny)])
      si p != 0 alors sortir
      nx += d[1]
      ny += d[2]
    fin
  fin
fin

// roques : le roi et la tour n'ont pas bougé, les cases sont vides et le roi ne passe pas par une case attaquée
fonction roques(res, i, s)
  si s = 1 et i = 61 alors
    si r_bk et B[62] = 0 et B[63] = 0 et B[64] = 4 et non attaquee(61, -1) et non attaquee(62, -1) et non attaquee(63, -1) alors ajouter(res, [61, 63])
    si r_bq et B[60] = 0 et B[59] = 0 et B[58] = 0 et B[57] = 4 et non attaquee(61, -1) et non attaquee(60, -1) et non attaquee(59, -1) alors ajouter(res, [61, 59])
  fin
  si s = -1 et i = 5 alors
    si r_nk et B[6] = 0 et B[7] = 0 et B[8] = -4 et non attaquee(5, 1) et non attaquee(6, 1) et non attaquee(7, 1) alors ajouter(res, [5, 7])
    si r_nq et B[4] = 0 et B[3] = 0 et B[2] = 0 et B[1] = -4 et non attaquee(5, 1) et non attaquee(4, 1) et non attaquee(3, 1) alors ajouter(res, [5, 3])
  fin
fin

// joue le coup sur le plateau B seulement (prise en passant, tour du roque, promotion compris)
fonction appliquer(m)
  local de = m[1]
  local a = m[2]
  local p = B[de]
  si abs(p) = 1 et a = ep et B[a] = 0 alors B[a + 8 * p] = 0
  si abs(p) = 6 et abs(a - de) = 2 alors
    si a > de alors
      B[de + 1] = B[de + 3]
      B[de + 3] = 0
    sinon
      B[de - 1] = B[de - 4]
      B[de - 4] = 0
    fin
  fin
  B[a] = p
  B[de] = 0
  si abs(p) = 1 et (ran(a) = 1 ou ran(a) = 8) alors B[a] = 5 * p
fin

fonction coups_legaux(s)
  local res = []
  pour chaque m dans coups_pseudo(s)
    local sauve = B + []
    appliquer(m)
    si non attaquee(roi(s), -s) alors ajouter(res, m)
    B = sauve
  fin
  retour res
fin

// ------------------------------ jouer un coup ------------------------------
fonction jouer(m)
  local de = m[1]
  local a = m[2]
  local p = B[de]
  local s = 1
  si p < 0 alors s = -1
  local case_prise = a
  si abs(p) = 1 et a = ep et B[a] = 0 alors case_prise = a + 8 * p
  local prise = B[case_prise]
  // les pièces : la pièce prise disparaît, celle qui joue va sur sa case
  si prise != 0 alors retirer_piece(case_prise)
  local q = piece_a[de]
  piece_a[de] = rien
  piece_a[a] = q
  deplacer_piece(q, a, abs(p) = 2)
  si abs(p) = 6 et abs(a - de) = 2 alors
    local td = de - 4
    local ta = de - 1
    si a > de alors
      td = de + 3
      ta = de + 1
    fin
    local tq = piece_a[td]
    piece_a[td] = rien
    piece_a[ta] = tq
    deplacer_piece(tq, ta, vrai)
    annoncer "Roque !"
  fin
  appliquer(m)
  si abs(p) = 1 et abs(B[a]) = 5 alors
    // promotion : le pion devient une dame
    retirer_piece(a)
    creer_piece(a)
    annoncer "Promotion : le pion devient une dame !"
  fin
  // droits de roque : perdus dès que le roi ou la tour quitte sa case
  si B[61] != 6 alors
    r_bk = faux
    r_bq = faux
  fin
  si B[64] != 4 alors r_bk = faux
  si B[57] != 4 alors r_bq = faux
  si B[5] != -6 alors
    r_nk = faux
    r_nq = faux
  fin
  si B[8] != -4 alors r_nk = faux
  si B[1] != -4 alors r_nq = faux
  ep = 0
  si abs(p) = 1 et abs(a - de) = 16 alors ep = (a + de) / 2
  si prise != 0 ou abs(p) = 1 alors
    coups_calmes = 0
  sinon
    coups_calmes += 1
  fin
  dernier = [de, a]
  selection = 0
  cibles = []
  coups_joues += 1
  trait = -trait
  // la suite : mat, pat, nulle, échec ?
  local legaux = coups_legaux(trait)
  echec = attaquee(roi(trait), -trait)
  si longueur(legaux) = 0 alors
    si echec alors
      annoncer "♛ ÉCHEC ET MAT ! Les {camp_nom(-trait)} gagnent ({nom_joueur(-trait)}) !"
      fin_de_partie(-trait)
    sinon
      annoncer "PAT : la partie est nulle."
      fin_de_partie(0)
    fin
  sinon si seuls_les_rois() alors
    annoncer "Il ne reste que les deux rois : partie nulle."
    fin_de_partie(0)
  sinon si coups_calmes >= 100 alors
    annoncer "50 coups sans prise ni coup de pion : partie nulle."
    fin_de_partie(0)
  sinon si echec alors
    annoncer "Échec au roi {camp_nom(trait)} !"
  fin
  repeindre()
  afficher_hud()
fin

fonction seuls_les_rois()
  pour i de 1 a 64
    si B[i] != 0 et abs(B[i]) != 6 alors retour faux
  fin
  retour vrai
fin

fonction camp_nom(s)
  si s = 1 alors retour "Blancs"
  retour "Noirs"
fin

fonction nom_joueur(s)
  si s = -1 et ordi alors retour "l'ordinateur"
  local j = joueur_blanc
  si s = -1 alors j = joueur_noir
  si j = rien alors retour "personne"
  retour j.nom
fin

// ------------------------------ fin de partie et classement ------------------------------
// gagnant : 1 les Blancs, -1 les Noirs, 0 nulle
fonction fin_de_partie(gagnant)
  si non en_jeu alors retour rien
  en_jeu = faux
  local nb = rien
  local nn = rien
  si joueur_blanc != rien alors nb = joueur_blanc.nom
  si joueur_noir != rien alors nn = joueur_noir.nom
  si ordi alors
    // contre l'ordinateur : seul le joueur compte
    si gagnant = 1 alors
      noter(nb, niveau, "v")
      annoncer "🏆 {nb} bat l'ordinateur : +{niveau} point(s) !"
    sinon si gagnant = 0 alors
      noter(nb, 1, "n")
    sinon
      noter(nb, 0, "d")
    fin
  sinon si nb != rien et nn != rien et nb != nn alors
    si gagnant = 1 alors
      noter(nb, 3, "v")
      noter(nn, 0, "d")
      annoncer "🏆 {nb} gagne : +3 points !"
    sinon si gagnant = -1 alors
      noter(nn, 3, "v")
      noter(nb, 0, "d")
      annoncer "🏆 {nn} gagne : +3 points !"
    sinon
      noter(nb, 1, "n")
      noter(nn, 1, "n")
    fin
  fin
  afficher_hud()
fin

// le joueur j abandonne : l'autre camp gagne
fonction abandonner(j)
  si non en_jeu alors retour rien
  si j = joueur_blanc et j = joueur_noir alors
    en_jeu = faux
    afficher_hud()
    retour rien
  fin
  si j = joueur_blanc alors
    fin_de_partie(-1)
  sinon si j = joueur_noir alors
    fin_de_partie(1)
  fin
fin

// ajoute un résultat au classement : r = "v" victoire, "n" nulle, "d" défaite
fonction noter(nom, points, r)
  si nom = rien alors retour rien
  local k = position(cl_noms, nom)
  si k = 0 alors
    ajouter(cl_noms, nom)
    ajouter(cl_points, 0)
    ajouter(cl_victoires, 0)
    ajouter(cl_nulles, 0)
    ajouter(cl_defaites, 0)
    k = longueur(cl_noms)
  fin
  cl_points[k] += points
  si r = "v" alors cl_victoires[k] += 1
  si r = "n" alors cl_nulles[k] += 1
  si r = "d" alors cl_defaites[k] += 1
fin

// les numéros des joueurs du classement, du meilleur au moins bon (points, puis victoires, puis moins de défaites)
fonction ordre_classement()
  local restants = []
  si longueur(cl_noms) = 0 alors retour []
  pour k de 1 a longueur(cl_noms)
    ajouter(restants, k)
  fin
  local res = []
  tant que longueur(restants) > 0
    local best = restants[1]
    pour chaque k dans restants
      si meilleur_que(k, best) alors best = k
    fin
    ajouter(res, best)
    retirer(restants, best)
  fin
  retour res
fin

fonction meilleur_que(a, b)
  si cl_points[a] != cl_points[b] alors retour cl_points[a] > cl_points[b]
  si cl_victoires[a] != cl_victoires[b] alors retour cl_victoires[a] > cl_victoires[b]
  retour cl_defaites[a] < cl_defaites[b]
fin

fonction montrer_classement(j)
  si longueur(cl_noms) = 0 alors
    dire j, "🏆 Le classement est vide : gagne la première partie !"
    retour rien
  fin
  dire j, "🏆 CLASSEMENT (victoire 3 pts, contre l'ordi moyen 2, facile 1, nulle 1)"
  local o = ordre_classement()
  local n = min(10, longueur(o))
  pour r de 1 a n
    local k = o[r]
    dire j, "{r}. {cl_noms[k]} — {cl_points[k]} pts ({cl_victoires[k]} V · {cl_nulles[k]} N · {cl_defaites[k]} D)"
  fin
fin

fonction podium()
  local o = ordre_classement()
  si longueur(o) = 0 alors retour ""
  local medailles = ["🥇", "🥈", "🥉"]
  local s = "   ·   "
  pour r de 1 a min(3, longueur(o))
    s = s + medailles[r] + " " + cl_noms[o[r]] + " " + texte(cl_points[o[r]]) + "  "
  fin
  retour s
fin

// ------------------------------ l'ordinateur ------------------------------
// Facile : il prend ce qui traîne, sauve ses pièces menacées et ne laisse pas sa pièce en prise.
// Moyen : en plus, il regarde la meilleure réponse de l'adversaire (une prise, ou un mat) avant de jouer.
fonction coup_ordi()
  local meilleur = rien
  local score_max = -99999
  pour chaque m dans coups_legaux(trait)
    attendre 0
    local v = valeur_coup(m)
    si v > score_max alors
      score_max = v
      meilleur = m
    fin
  fin
  si meilleur != rien alors jouer(meilleur)
fin

fonction valeur_coup(m)
  local mobile = VALEURS[abs(B[m[1]])]
  local v = 0
  si B[m[2]] != 0 alors v = VALEURS[abs(B[m[2]])]
  si attaquee(m[1], -trait) alors v += mobile * 0.8
  local sauve = B + []
  local ep_avant = ep
  appliquer(m)
  si abs(B[m[2]]) = 5 et mobile = 1 alors v += 8
  // mat en un coup ?
  si attaquee(roi(-trait), trait) alors
    v += 0.3
    trait = -trait
    si longueur(coups_legaux(trait)) = 0 alors v += 1000
    trait = -trait
  fin
  si niveau >= 2 alors
    v -= meilleure_reponse(-trait) * 0.9
    // un peu de position : le centre et le développement
    local x = col(m[2])
    local y = ran(m[2])
    si x >= 3 et x <= 6 et y >= 3 et y <= 6 alors v += 0.15
  sinon
    si attaquee(m[2], -trait) alors v -= mobile
  fin
  B = sauve
  ep = ep_avant
  retour v + hasard(0, 30) / 100
fin

// ce que le camp s peut gagner au mieux en un coup (une prise, en comptant la reprise ; un mat vaut 500)
fonction meilleure_reponse(s)
  local best = 0
  local coups = coups_legaux(s)
  si longueur(coups) = 0 alors
    si attaquee(roi(s), -s) alors retour -500
    retour 0
  fin
  pour chaque r dans coups
    si B[r[2]] != 0 alors
      local gain = VALEURS[abs(B[r[2]])]
      local sauve = B + []
      appliquer(r)
      si attaquee(r[2], -s) alors gain -= VALEURS[abs(B[r[2]])]
      B = sauve
      si gain > best alors best = gain
    fin
  fin
  retour best
fin

// ------------------------------ affichage ------------------------------
// Une seule préparation à la fois : poser 32 pièces prend un moment, et un deuxième « Nouvelle partie » pendant ce
// temps viderait les listes sous les pieds du premier.
fonction nouvelle_partie()
  si en_preparation et maintenant() - prep_depuis < 30 alors
    log "une partie est déjà en préparation"
    retour rien
  fin
  en_preparation = vrai
  prep_depuis = maintenant()
  preparer_partie()
  en_preparation = faux
fin

fonction preparer_partie()
  // (« pour i de 1 a 0 » tourne quand même dans les vieilles versions de RoomScript : on vérifie d'abord)
  si longueur(piece_a) > 0 alors
    pour i de 1 a longueur(piece_a)
      retirer_piece(i)
    fin
  fin
  pour chaque z dans bots()
    supprimer z
  fin
  B = []
  piece_a = []
  toutes_pieces = []
  ecran = []
  pour i de 1 a 64
    ajouter(B, 0)
    ajouter(piece_a, rien)
    ajouter(ecran, -1)
  fin
  pour x de 1 a 8
    B[idx(x, 1)] = DEPART[x]
    B[idx(x, 2)] = -1
    B[idx(x, 7)] = 1
    B[idx(x, 8)] = -DEPART[x]
  fin
  trajets = []
  trait = 1
  r_bk = vrai
  r_bq = vrai
  r_nk = vrai
  r_nq = vrai
  ep = 0
  dernier = []
  selection = 0
  cibles = []
  echec = faux
  en_jeu = faux
  coups_joues = 0
  coups_calmes = 0
  pour i de 1 a 64
    si B[i] != 0 alors creer_piece(i)
  fin
  repeindre()
  afficher_hud()
fin

fonction couleur_case(i)
  si i = selection alors retour C_SELECTION
  si i dans cibles alors
    si B[i] != 0 ou (abs(B[selection]) = 1 et i = ep) alors retour C_PRISE
    retour C_COUP
  fin
  si echec et i = roi(trait) alors retour C_ECHEC
  si i dans dernier alors retour C_DERNIER
  si (col(i) + ran(i)) % 2 = 0 alors retour CLAIRE
  retour FONCEE
fin

fonction repeindre()
  pour i de 1 a 64
    local c = couleur_case(i)
    si ecran[i] != c alors
      ecran[i] = c
      etat cases[i], c
    fin
  fin
fin

fonction afficher_hud()
  local blanc = "?"
  local noir = "?"
  si joueur_blanc != rien alors blanc = joueur_blanc.nom
  si joueur_noir != rien alors noir = joueur_noir.nom
  si ordi alors
    noir = "ordinateur facile"
    si niveau = 2 alors noir = "ordinateur moyen"
  fin
  si en_jeu alors
    local qui = "Aux Blancs ({blanc})"
    si trait = -1 alors qui = "Aux Noirs ({noir})"
    local e = ""
    si echec alors e = "   ·   ÉCHEC !"
    hud "♟ ÉCHECS   ♔ {blanc}  contre  ♚ {noir}   ·   {qui} de jouer   ·   coup {plancher(coups_joues / 2) + 1}{e}"
  sinon
    hud "♟ ÉCHECS   ·   « Blancs » / « Noirs » à deux, « Contre l'ordi » seul{podium()}"
  fin
fin

// ------------------------------ tests ------------------------------
fonction sq(n)
  retour idx(position(["a", "b", "c", "d", "e", "f", "g", "h"], n[1]), 9 - nombre(n[2]))
fin

fonction coup_test(de, a)
  pour chaque m dans coups_legaux(trait)
    si m[1] = sq(de) et m[2] = sq(a) alors
      jouer(m)
      retour vrai
    fin
  fin
  retour faux
fin

fonction perft(s, n)
  si n = 0 alors retour 1
  local total = 0
  pour chaque m dans coups_legaux(s)
    attendre 0
    local sauve = B + []
    appliquer(m)
    total += perft(-s, n - 1)
    B = sauve
  fin
  retour total
fin

fonction vider_classement()
  cl_noms = []
  cl_points = []
  cl_victoires = []
  cl_nulles = []
  cl_defaites = []
fin

test "l'échiquier et les pièces"
  construire()
  nouvelle_partie()
  verifier longueur(cases) = 64, "64 cases"
  verifier cases[1].x = 12 et cases[1].y = 3 et cases[64].x = 19 et cases[64].y = 10, "a8 en haut à gauche, h1 en bas à droite"
  verifier B[sq("e1")] = 6 et B[sq("e8")] = -6 et B[sq("d1")] = 5, "rois et dame à leur place"
  verifier longueur(toutes_pieces) = 32, "32 pièces posées"
  verifier piece_a[sq("e1")] != rien et piece_a[sq("e4")] = rien, "une pièce par case occupée"
fin

test "les coups possibles au départ"
  construire()
  nouvelle_partie()
  verifier longueur(coups_legaux(1)) = 20, "20 coups pour les Blancs"
  verifier perft(1, 2) = 400, "400 positions après 2 demi-coups (valeur officielle)"
fin

test "le coup du berger : mat et 3 points"
  construire()
  vider_classement()
  nouvelle_partie()
  en_jeu = vrai
  ordi = faux
  joueur_blanc = moi
  joueur_noir = joueur("Adversaire")
  pour chaque c dans [["e2","e4"], ["e7","e5"], ["f1","c4"], ["b8","c6"], ["d1","h5"], ["g8","f6"], ["h5","f7"]]
    verifier coup_test(c[1], c[2]), "coup {c[1]}-{c[2]} accepté"
  fin
  verifier non en_jeu, "la partie est finie (mat)"
  verifier longueur(toutes_pieces) = 31, "la pièce prise a disparu"
fin

test "roque, prise en passant, promotion"
  construire()
  nouvelle_partie()
  en_jeu = vrai
  pour chaque c dans [["e2","e4"], ["e7","e5"], ["g1","f3"], ["b8","c6"], ["f1","c4"], ["g8","f6"], ["e1","g1"]]
    coup_test(c[1], c[2])
  fin
  verifier B[sq("g1")] = 6 et B[sq("f1")] = 4, "petit roque : roi en g1, tour en f1"
  verifier piece_a[sq("f1")] != rien et piece_a[sq("h1")] = rien, "la tour a suivi"
  nouvelle_partie()
  en_jeu = vrai
  pour chaque c dans [["e2","e4"], ["a7","a6"], ["e4","e5"], ["d7","d5"], ["e5","d6"]]
    coup_test(c[1], c[2])
  fin
  verifier B[sq("d6")] = 1 et B[sq("d5")] = 0 et piece_a[sq("d5")] = rien, "prise en passant"
  nouvelle_partie()
  en_jeu = vrai
  B = []
  repeter 64 fois
    ajouter(B, 0)
  fin
  B[sq("e1")] = 6
  B[sq("e8")] = -6
  B[sq("a7")] = 1
  B[sq("h7")] = -1
  coup_test("a7", "a8")
  verifier B[sq("a8")] = 5, "le pion devient une dame"
fin

test "le classement"
  vider_classement()
  noter("Alice", 3, "v")
  noter("Bob", 0, "d")
  noter("Bob", 3, "v")
  noter("Bob", 3, "v")
  noter("Chloe", 1, "n")
  local o = ordre_classement()
  verifier cl_noms[o[1]] = "Bob" et cl_points[o[1]] = 6, "Bob premier avec 6 points"
  verifier cl_noms[o[2]] = "Alice" et cl_noms[o[3]] = "Chloe", "puis Alice, puis Chloe"
  verifier cl_victoires[o[1]] = 2 et cl_defaites[o[1]] = 1, "2 victoires, 1 défaite"
fin

test "sans le bon plan : un message clair, pas d'erreur"
  cases = []
  verifier non plan_ok(), "l'échiquier manque"
fin

test "abandon et départ"
  construire()
  vider_classement()
  nouvelle_partie()
  en_jeu = vrai
  ordi = faux
  joueur_blanc = moi
  joueur_noir = joueur("Adversaire")
  abandonner(moi)
  verifier non en_jeu, "la partie s'arrête"
fin

test "nulle : il ne reste que les rois"
  construire()
  nouvelle_partie()
  en_jeu = vrai
  B = []
  repeter 64 fois
    ajouter(B, 0)
  fin
  B[sq("e1")] = 6
  B[sq("e8")] = -6
  B[sq("d2")] = -5
  trait = 1
  coup_test("e1", "d2")
  verifier non en_jeu, "roi contre roi : nulle"
fin

test "l'ordinateur moyen joue un coup légal et prend une dame offerte"
  construire()
  nouvelle_partie()
  en_jeu = vrai
  ordi = vrai
  niveau = 2
  coup_test("e2", "e4")
  coup_test("d7", "d5")
  coup_test("d1", "g4")
  // la dame blanche en g4 est prenable par le fou c8
  coup_ordi()
  verifier B[sq("g4")] = -3, "le fou noir prend la dame"
fin
