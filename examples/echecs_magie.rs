// ============================== ÉCHECS · Magie ==============================
// Plan : à gauche (x 4-8) la zone des joueurs avec la porte ; à droite l'échiquier 8 x 8 (x 12-19, y 3-10), entouré
// de vide : personne ne peut marcher dessus, on clique depuis la zone des joueurs.
// Le script construit tout lui-même au lancement : l'échiquier et les 4 dalles de choix.
//
//   « ♔ Blancs » / « ♚ Noirs » : prendre une couleur (la partie démarre quand les deux sont prises)
//   « Contre l'ordi »          : jouer les Blancs contre l'ordinateur
//   « Nouvelle partie »        : tout remettre en place
// Jouer : clique sur une de tes pièces (sa case devient jaune, ses coups possibles sont à pois verts, les prises
// en orange), puis clique sur la case d'arrivée. Les pièces sont des bots qui marchent jusqu'à leur case.
// On peut aussi taper son coup dans le chat : « e2e4 » (ou « e2 e4 », « e2-e4 »).
// Règles : échec, mat, pat, roque, prise en passant, promotion (en dame).
//
// Le plateau : B[i] pour la case i = (y - 1) * 8 + x ; x de 1 (colonne a) à 8 (h), y de 1 (rangée 8) à 8 (rangée 1).
// Pièces : 1 pion, 2 cavalier, 3 fou, 4 tour, 5 dame, 6 roi ; positif = blanc, négatif = noir.

// ---------- La carte ----------
ECHIQUIER = zone(12, 3, 19, 10)
PLACE_BLANC = case(5, 9)
PLACE_NOIR = case(7, 9)
PLACE_ORDI = case(5, 11)
PLACE_RESET = case(7, 11)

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
B = []
bot_a = []            // le bot posé sur chaque case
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
joueur_blanc = rien
joueur_noir = rien
ecran = []
coups_joues = 0
trajets = []          // les pièces en route : [bot, case d'arrivée, heure du départ]

// ------------------------------ construction ------------------------------
fonction construire()
  cases = remplir(ECHIQUIER, "bb_patch1", CLAIRE)
  t_blanc = poser("bb_patch1", PLACE_BLANC)
  t_noir = poser("bb_patch1", PLACE_NOIR)
  t_ordi = poser("bb_patch1", PLACE_ORDI)
  t_reset = poser("bb_patch1", PLACE_RESET)
  etat t_blanc, 10
  etat t_noir, 0
  etat t_ordi, 13
  etat t_reset, 4
  etiquette t_blanc, "♔ Blancs", "#ffffff"
  etiquette t_noir, "♚ Noirs", "#1b1b1b"
  etiquette t_ordi, "Contre l'ordi", "#ffe27a"
  etiquette t_reset, "Nouvelle partie", "#ff8a8a"
fin

au demarrage
  construire()
  nouvelle_partie()
fin

quand entre
  dire "Bienvenue aux échecs ! Dalle « Blancs » ou « Noirs » pour jouer à deux, « Contre l'ordi » pour jouer seul."
  dire "Pour jouer : clique ta pièce puis sa case d'arrivée, ou tape ton coup dans le chat (ex. e2e4)."
fin

// ------------------------------ les places ------------------------------
quand marche sur t_blanc
  si en_jeu alors
    dire "Une partie est en cours."
    stop
  fin
  joueur_blanc = moi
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
  si en_jeu alors annoncer "{moi.nom} arrête la partie."
  joueur_blanc = rien
  joueur_noir = rien
  ordi = faux
  nouvelle_partie()
fin

quand sort
  si en_jeu et (moi = joueur_blanc ou moi = joueur_noir) alors
    annoncer "{moi.nom} a quitté la room : partie abandonnée."
    en_jeu = faux
    joueur_blanc = rien
    joueur_noir = rien
    afficher_hud()
  fin
fin

fonction commencer()
  nouvelle_partie()
  en_jeu = vrai
  si ordi alors
    annoncer "{joueur_blanc.nom} (Blancs) contre l'ordinateur (Noirs). Aux Blancs de jouer !"
  sinon
    annoncer "{joueur_blanc.nom} (Blancs) contre {joueur_noir.nom} (Noirs). Aux Blancs de jouer !"
  fin
  afficher_hud()
fin

// ------------------------------ les clics ------------------------------
quand clique cases
  local i = position(cases, cible)
  log "clic de {moi.nom} sur la dalle {nom_case(i)}"
  cliquer(moi, i)
fin

quand clique bots()
  local i = position(bot_a, cible)
  log "clic de {moi.nom} sur la pièce en {nom_case(i)}"
  si i > 0 alors cliquer(moi, i)
fin

// ------------------------------ jouer au chat : « e2e4 », « e2 e4 » ou « e2-e4 » ------------------------------
quand dit
  local m = minuscules(message)
  local t = ""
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

// ------------------------------ déplacer les pièces ------------------------------
// Une pièce marche jusqu'à sa case ; le cavalier (et la tour du roque) saute. Si une pièce reste bloquée par une
// autre (room sans « passer à travers les avatars »), elle est téléportée au bout de 2 secondes.
fonction deplacer_piece(b, i, sauter)
  si b = rien alors retour rien
  si sauter alors
    tp b, cases[i]
  sinon
    marcher b, cases[i]
    ajouter(trajets, [b, i, maintenant()])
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
  // les bots : la pièce prise disparaît, celle qui joue marche jusqu'à sa case
  si prise != 0 alors
    supprimer bot_a[case_prise]
    bot_a[case_prise] = rien
  fin
  local b = bot_a[de]
  bot_a[de] = rien
  bot_a[a] = b
  deplacer_piece(b, a, abs(p) = 2)
  si abs(p) = 6 et abs(a - de) = 2 alors
    local td = de - 4
    local ta = de - 1
    si a > de alors
      td = de + 3
      ta = de + 1
    fin
    local tb = bot_a[td]
    bot_a[td] = rien
    bot_a[ta] = tb
    deplacer_piece(tb, ta, vrai)
    annoncer "Roque !"
  fin
  appliquer(m)
  si abs(p) = 1 et abs(B[a]) = 5 alors
    si s = 1 alors etiquette b, SYMB_B[5], "#ffffff"
    si s = -1 alors etiquette b, SYMB_N[5], "#1b1b1b"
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
  dernier = [de, a]
  selection = 0
  cibles = []
  coups_joues += 1
  trait = -trait
  // la suite : mat, pat, échec ?
  local legaux = coups_legaux(trait)
  echec = attaquee(roi(trait), -trait)
  si longueur(legaux) = 0 alors
    en_jeu = faux
    si echec alors
      annoncer "ÉCHEC ET MAT ! Les {camp_nom(-trait)} gagnent ({nom_joueur(-trait)}) !"
    sinon
      annoncer "PAT : la partie est nulle."
    fin
  sinon si echec alors
    annoncer "Échec au roi {camp_nom(trait)} !"
  fin
  repeindre()
  afficher_hud()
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

// ------------------------------ l'ordinateur (débutant) ------------------------------
// Il préfère : mater, prendre une grosse pièce, sauver une pièce menacée, ne pas laisser sa pièce en prise.
fonction coup_ordi()
  local meilleur = rien
  local score_max = -9999
  pour chaque m dans coups_legaux(trait)
    attendre 0
    local mobile = VALEURS[abs(B[m[1]])]
    local v = 0
    si B[m[2]] != 0 alors v = VALEURS[abs(B[m[2]])]
    si attaquee(m[1], -trait) alors v += mobile * 0.8
    local sauve = B + []
    appliquer(m)
    si attaquee(m[2], -trait) alors v -= mobile
    si abs(B[m[2]]) = 5 et mobile = 1 alors v += 8
    si attaquee(roi(-trait), trait) alors
      v += 0.3
      trait = -trait
      si longueur(coups_legaux(trait)) = 0 alors v += 1000
      trait = -trait
    fin
    B = sauve
    v += hasard(0, 40) / 100
    si v > score_max alors
      score_max = v
      meilleur = m
    fin
  fin
  si meilleur != rien alors jouer(meilleur)
fin

// ------------------------------ affichage ------------------------------
fonction nouvelle_partie()
  pour chaque z dans bots()
    supprimer z
  fin
  B = []
  bot_a = []
  ecran = []
  pour i de 1 a 64
    ajouter(B, 0)
    ajouter(bot_a, rien)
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
  pour i de 1 a 64
    si B[i] != 0 alors creer_piece(i)
  fin
  repeindre()
  afficher_hud()
fin

fonction creer_piece(i)
  local p = B[i]
  local t = abs(p)
  si p > 0 alors
    local b = creer_bot(NOMS[t] + " blanc", LOOK_BLANC, cases[i])
    etiquette b, SYMB_B[t], "#ffffff"
  sinon
    local b = creer_bot(NOMS[t] + " noir", LOOK_NOIR, cases[i])
    etiquette b, SYMB_N[t], "#1b1b1b"
  fin
  bot_a[i] = b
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
  si ordi alors noir = "ordinateur"
  si en_jeu alors
    local qui = "Aux Blancs ({blanc})"
    si trait = -1 alors qui = "Aux Noirs ({noir})"
    local e = ""
    si echec alors e = "   ·   ÉCHEC !"
    hud "ÉCHECS   ♔ {blanc}  contre  ♚ {noir}   ·   {qui} de jouer   ·   coup {plancher(coups_joues / 2) + 1}{e}"
  sinon
    hud "ÉCHECS   ·   dalles « Blancs » / « Noirs » pour jouer à deux, « Contre l'ordi » pour jouer seul"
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

test "l'échiquier se construit"
  construire()
  verifier longueur(cases) = 64, "64 cases"
  verifier cases[1].x = 12 et cases[1].y = 3 et cases[64].x = 19 et cases[64].y = 10, "a8 en haut à gauche, h1 en bas à droite"
  nouvelle_partie()
  verifier B[sq("e1")] = 6 et B[sq("e8")] = -6 et B[sq("d1")] = 5, "rois et dame à leur place"
fin

test "les coups possibles au départ"
  construire()
  nouvelle_partie()
  verifier longueur(coups_legaux(1)) = 20, "20 coups pour les Blancs"
  verifier perft(1, 2) = 400, "400 positions après 2 demi-coups (valeur officielle)"
fin

test "le coup du berger est un mat"
  construire()
  nouvelle_partie()
  en_jeu = vrai
  pour chaque c dans [["e2","e4"], ["e7","e5"], ["f1","c4"], ["b8","c6"], ["d1","h5"], ["g8","f6"], ["h5","f7"]]
    verifier coup_test(c[1], c[2]), "coup {c[1]}-{c[2]} accepté"
  fin
  verifier non en_jeu, "la partie est finie (mat)"
fin

test "roque, prise en passant, promotion"
  construire()
  nouvelle_partie()
  en_jeu = vrai
  pour chaque c dans [["e2","e4"], ["e7","e5"], ["g1","f3"], ["b8","c6"], ["f1","c4"], ["g8","f6"], ["e1","g1"]]
    coup_test(c[1], c[2])
  fin
  verifier B[sq("g1")] = 6 et B[sq("f1")] = 4, "petit roque : roi en g1, tour en f1"
  nouvelle_partie()
  en_jeu = vrai
  pour chaque c dans [["e2","e4"], ["a7","a6"], ["e4","e5"], ["d7","d5"], ["e5","d6"]]
    coup_test(c[1], c[2])
  fin
  verifier B[sq("d6")] = 1 et B[sq("d5")] = 0, "prise en passant"
  nouvelle_partie()
  en_jeu = vrai
  B = []
  repeter 64 fois
    ajouter(B, 0)
  fin
  B[sq("e1")] = 6
  B[sq("e8")] = -6
  B[sq("a7")] = 1
  coup_test("a7", "a8")
  verifier B[sq("a8")] = 5, "le pion devient une dame"
fin

test "les coups interdits sont refusés"
  construire()
  nouvelle_partie()
  en_jeu = vrai
  coup_test("e2", "e4")
  coup_test("e7", "e5")
  verifier non coup_test("e1", "e3"), "le roi ne saute pas"
  verifier non coup_test("d1", "d3"), "la dame ne traverse pas son pion"
fin

test "jouer au chat"
  construire()
  nouvelle_partie()
  en_jeu = vrai
  joueur_blanc = moi
  joueur_noir = moi
  verifier case_de_nom("e2") = sq("e2") et case_de_nom("z9") = 0, "lecture des noms de cases"
  verifier nom_case(sq("e2")) = "e2" et nom_case(sq("h8")) = "h8", "écriture des noms de cases"
  cliquer(moi, case_de_nom("e2"))
  verifier selection = sq("e2"), "le pion e2 est sélectionné"
  cliquer(moi, case_de_nom("e4"))
  verifier B[sq("e4")] = 1 et trait = -1, "e2-e4 est joué, aux Noirs"
fin
