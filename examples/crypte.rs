// ============================== LA CRYPTE (3D, coopératif) ==============================
// Un donjon en 3D à explorer à plusieurs : trouve la clé 🗝, ouvre la porte du caveau et atteins le portail 🌀,
// en chassant les Ombres au bâton magique. RoomScript 0.4. Marche dans n'importe quelle room (le donjon est en 3D).
//
//   !crypte → entrer dans la crypte (ou rejoindre la partie en cours)        !sortir → revenir dans la room
//   Dans la 3D : ZQSD / WASD / flèches pour bouger, clic (après avoir cliqué une fois pour viser à la souris)
//   ou Espace pour tirer, M pour la carte.
//   Les Ombres te poursuivent dès qu'elles te voient ; les ❤ soignent. Ton meilleur temps est sauvé.

// ---------- Le niveau ----------
CARTE = ["####################",
         "#.........#........#",
         "#.##.####.#.######.#",
         "#.#.......#......#.#",
         "#.#.WWWW..BBBB...#.#",
         "#...W.......B....#.#",
         "###.W..MMM..B.####.#",
         "#...W..M.M.......#.#",
         "#.WWW..M.M..B.BB.#.#",
         "#......M.M..B..B...#",
         "#.######.####..BPBB#",
         "#.........#....B..B#",
         "#.........#....B..B#",
         "####################"]
MURS = {"#": "pierre:#7a7a86", "W": "bois:#7a5230", "B": "brique:#8b3a2b", "M": "metal:#5a6f8a", "P": "porte:#7a4a22"}
DEPART = [1.5, 1.5]
PORTE = [16, 10]
CLE = [13.5, 12.5]
SORTIE = [16.5, 11.6]
OMBRES = [[8.5, 1.5], [11.5, 3.5], [5.5, 5.5], [14.5, 7.5], [2.5, 11.5], [18.5, 5.5], [8.5, 9.5], [6.5, 11.5]]
COEURS = [[3.5, 9.5], [11.5, 11.5], [18.5, 1.5]]
PV_MAX = 100
DEGATS_OMBRE = 12
PV_OMBRE = 3
VITESSE_OMBRE = 0.33            // cases par tour de jeu (0,3 s)

// ---------- État ----------
en_jeu = faux
ombres = []
coeurs = []
cle = rien
sortie = rien
porte_ouverte = faux
debut = 0

// ============================== la partie ==============================
fonction preparer_monde()
  monde3d {carte: CARTE, murs: MURS, sol: "#3b3428", plafond: "#14141f"}
fin

fonction lancer_partie()
  pour chaque o dans objets3d()
    supprimer o
  fin
  preparer_monde()
  ombres = []
  pour chaque p dans OMBRES
    local o = objet3d("👻", p[1], p[2], 1)
    o.pv = PV_OMBRE
    o.frappe = 0
    ajouter(ombres, o)
  fin
  coeurs = []
  pour chaque p dans COEURS
    ajouter(coeurs, objet3d("❤️", p[1], p[2], 0.6))
  fin
  cle = objet3d("🗝", CLE[1], CLE[2], 0.6)
  sortie = objet3d("🌀", SORTIE[1], SORTIE[2], 1.2)
  porte_ouverte = faux
  debut = maintenant()
  en_jeu = vrai
fin

fonction entrer(j)
  si non en_jeu alors
    lancer_partie()
    annoncer "🗡 {j.nom} ouvre la Crypte ! Tapez !crypte pour le rejoindre."
  fin
  j.pv3d = PV_MAX
  j.frappe = 0
  vue3d j, vrai, DEPART[1], DEPART[2], 0
  banniere j, "🗡 LA CRYPTE", 2.5, "#c7d2ff"
  dire j, "Trouve la clé 🗝 pour ouvrir le caveau, puis atteins le portail 🌀. Clique dans la vue pour viser à la souris."
fin

fonction joueurs_3d()
  local out = []
  pour chaque j dans joueurs
    si j.en3d alors ajouter(out, j)
  fin
  retour out
fin

fonction fin_partie(gagnant)
  local temps = arrondi(maintenant() - debut, 1)
  local equipe = joueurs_3d()
  en_jeu = faux
  pour chaque j dans equipe
    local record = charger(j, "crypte")
    si record = rien ou temps < record alors sauver(j, "crypte", temps)
    vue3d j, faux
  fin
  banniere "🏆 {gagnant.nom} atteint le portail en {temps} s !", 4, "#ffe27a"
  particules gagnant, "confettis"
  local top = classement("crypte", 3, "croissant")
  local t = ""
  pour chaque r dans top
    t = t + "  {r[1]} {r[2]} s"
  fin
  annoncer "🏆 La Crypte est vaincue en {temps} s ! Meilleurs temps :{t}"
  pour chaque o dans objets3d()
    supprimer o
  fin
fin

// ============================== tours de jeu ==============================
// une case de la carte est-elle libre ?
fonction libre(x, y)
  retour mur3d_en(x, y) = "."
fin

// l'Ombre o fait un pas vers (tx, ty) en contournant les murs
fonction avancer_vers(o, tx, ty)
  local dx = tx - o.x
  local dy = ty - o.y
  local d = racine(dx * dx + dy * dy)
  si d < 0.6 alors retour rien
  local pas = min(VITESSE_OMBRE, d - 0.5)
  local nx = o.x + dx / d * pas
  local ny = o.y + dy / d * pas
  si libre(nx, ny) alors
    deplacer3d o, nx, ny, 0.3
  sinon si libre(nx, o.y) alors
    deplacer3d o, nx, o.y, 0.3
  sinon si libre(o.x, ny) alors
    deplacer3d o, o.x, ny, 0.3
  fin
fin

fonction tour_ombres()
  local equipe = joueurs_3d()
  pour chaque o dans ombres
    // la proie : le joueur visible le plus proche
    local proie = rien
    local dmin = 99
    pour chaque j dans equipe
      local d = distance3d(o, j)
      si d != rien et d < 9 et d < dmin et ligne_de_vue(o, j) alors
        proie = j
        dmin = d
      fin
    fin
    si proie != rien alors
      avancer_vers(o, proie.x3d, proie.y3d)
      si dmin < 0.9 et maintenant() >= o.frappe alors
        o.frappe = maintenant() + 1
        blesser(proie, DEGATS_OMBRE)
      fin
    sinon si hasard(1, 5) = 1 alors
      avancer_vers(o, o.x + hasard(-2, 2), o.y + hasard(-2, 2))
    fin
  fin
fin

fonction blesser(j, degats)
  j.pv3d -= degats
  flash j, "#ff0000", 0.35
  si j.pv3d <= 0 alors
    j.pv3d = PV_MAX
    banniere j, "💀 Les Ombres t'ont eu… retour à l'entrée", 2.5, "#ff9b9b"
    deplacer3d j, DEPART[1], DEPART[2]
  sinon
    banniere j, "❤ {j.pv3d}", 0.7, "#ff9b9b"
  fin
fin

fonction ramasser()
  pour chaque j dans joueurs_3d()
    pour chaque c dans coeurs
      si c.existe et distance3d(j, c) < 0.7 alors
        j.pv3d = min(PV_MAX, j.pv3d + 40)
        retirer(coeurs, c)
        supprimer c
        banniere j, "❤ +40 ({j.pv3d})", 1.2, "#ffb3c6"
      fin
    fin
    si cle != rien et distance3d(j, cle) < 0.7 alors
      supprimer cle
      cle = rien
      porte_ouverte = vrai
      mur3d PORTE[1], PORTE[2], "."
      banniere "🗝 {j.nom} a trouvé la clé : le caveau s'ouvre !", 3, "#ffe27a"
      si existe_media("son:lg_cloche") alors son "son:lg_cloche", 70
    fin
    si porte_ouverte et sortie != rien et distance3d(j, sortie) < 0.8 alors
      fin_partie(j)
      retour rien
    fin
  fin
fin

fonction afficher_hud()
  local etat_cle = "🗝 cherchez la clé"
  si porte_ouverte alors etat_cle = "🚪 le caveau est ouvert : vite au portail 🌀"
  hud "🗡 LA CRYPTE   ·   👻 {longueur(ombres)} Ombres   ·   {etat_cle}   ·   ⏱ {plancher(maintenant() - debut)} s"
fin

// ============================== événements ==============================
au demarrage
  preparer_monde()
  hud "🗡 LA CRYPTE   ·   tape !crypte pour entrer dans le donjon en 3D"
  tant que vrai
    si en_jeu alors
      si longueur(joueurs_3d()) = 0 alors
        en_jeu = faux
        pour chaque o dans objets3d()
          supprimer o
        fin
        hud "🗡 LA CRYPTE   ·   tape !crypte pour entrer dans le donjon en 3D"
      sinon
        tour_ombres()
        ramasser()
        si en_jeu alors afficher_hud()
      fin
    fin
    attendre 0.3
  fin
fin

quand tire
  si cible = rien ou cible pas dans ombres alors stop
  cible.pv -= 1
  si cible.pv <= 0 alors
    retirer(ombres, cible)
    cible.image = "💨"
    attendre 0.3
    supprimer cible
    banniere moi, "👻 Ombre dissipée !", 1, "#c7d2ff"
  sinon
    cible.image = "💢"
    attendre 0.15
    si cible.existe alors cible.image = "👻"
  fin
fin

quand entre
  attendre 1
  dire "🗡 La Crypte : un donjon en 3D à explorer à plusieurs. Tape !crypte pour entrer."
fin

quand dit
  local m = minuscules(message)
  si m = "!crypte" alors entrer(moi)
  si m = "!sortir" alors vue3d moi, faux
fin

// ============================== tests ==============================
// les cases qu'on peut atteindre depuis le départ (sans passer par la porte si elle est fermée)
fonction accessibles(porte_ouverte_t)
  local vus = []
  local file = [[1, 1]]
  local cles_vues = []
  tant que longueur(file) > 0
    local c = defiler(file)
    local k = "{c[1]},{c[2]}"
    si k pas dans cles_vues alors
      ajouter(cles_vues, k)
      ajouter(vus, c)
      pour chaque d dans [[1, 0], [-1, 0], [0, 1], [0, -1]]
        local nx = c[1] + d[1]
        local ny = c[2] + d[2]
        local ch = CARTE[ny + 1][nx + 1]
        si ch = "." ou (ch = "P" et porte_ouverte_t) alors ajouter(file, [nx, ny])
      fin
    fin
  fin
  retour cles_vues
fin

test "le niveau"
  local ok = vrai
  pour chaque r dans CARTE
    si longueur(r) != 20 alors ok = faux
  fin
  verifier ok et longueur(CARTE) = 14, "20 × 14, toutes les lignes ont la même longueur"
  preparer_monde()
  verifier mur3d_en(1, 1) = "." et mur3d_en(0, 0) = "#" et mur3d_en(PORTE[1], PORTE[2]) = "P", "la carte est chargée"
  local fermee = accessibles(faux)
  verifier "13,12" dans fermee, "la clé est atteignable"
  verifier "16,11" pas dans fermee, "le caveau est fermé tant que la porte l'est"
  verifier "16,11" dans accessibles(vrai), "porte ouverte : on atteint le portail"
  pour chaque p dans OMBRES + COEURS
    verifier libre(p[1], p[2]), "({p[1]}, {p[2]}) est une case libre"
  fin
fin

test "une partie : entrer, perdre des PV, ramasser, tirer"
  entrer(moi)
  verifier en_jeu et moi.en3d et moi.pv3d = PV_MAX, "dans la crypte"
  verifier longueur(ombres) = longueur(OMBRES) et cle != rien, "Ombres et clé posées"
  blesser(moi, 30)
  verifier moi.pv3d = 70, "une Ombre fait mal"
  deplacer3d moi, COEURS[1][1], COEURS[1][2]
  ramasser()
  verifier moi.pv3d = 100 et longueur(coeurs) = 2, "un cœur soigne"
  deplacer3d moi, CLE[1], CLE[2]
  ramasser()
  verifier porte_ouverte et mur3d_en(PORTE[1], PORTE[2]) = ".", "la clé ouvre la porte"
  local o = ombres[1]
  avancer_vers(o, o.x + 3, o.y)
  verifier o.x > OMBRES[1][1], "une Ombre avance"
  blesser(moi, 200)
  verifier moi.pv3d = PV_MAX et moi.x3d = DEPART[1], "à 0 PV : retour à l'entrée"
  deplacer3d moi, 16.5, 11.5
  ramasser()
  verifier non en_jeu et non moi.en3d, "le portail termine la partie"
  verifier charger(moi, "crypte") != rien, "le temps est sauvé"
fin
