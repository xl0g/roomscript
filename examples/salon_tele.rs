// ============================== LE SALON TÉLÉ (RoomScript 0.4.2) ==============================
// La télé de la room devient une console : assieds-toi sur un canapé (ou n'importe quel siège) et la partie
// s'affiche SUR L'ÉCRAN DE LA TÉLÉ. Tu restes assis, figé, et tu joues aux flèches. Toute la room regarde.
//
//   Pose un « grand écran MTV » (ads_mtv_bigtv) au mur, ou une autre télé de la liste TELES, et des sièges.
//   Assis :  ⬆ ⬇ avancer / reculer   ⬅ ➡ tourner   Espace tirer   Échap se lever  (ou !lever)
//   Le jeu : la Crypte. Trouve la clé 🗝, ouvre le caveau, atteins le portail 🌀, sans perdre tes 3 vies.
//
// Si l'image ne tombe pas pile sur l'écran de ta télé, règle les marges (en part de la taille du furni) dans REGLAGE.

TELES = ["ads_mtv_bigtv", "ads_mtv_bigtv2", "ads_mtv_tv", "ads_mtv_tv2"]
REGLAGE = {haut: 0.12, bas: 0.12, gauche: 0.08, droite: 0.08}
VIES = 3
PAUSE_ENTRE_PARTIES = 5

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
tele = rien
pilote = rien
en_jeu = faux
ombres = []
coeurs = []
cle = rien
sortie = rien
porte_ouverte = faux
debut = 0
repos = {}                     // id du joueur → l'heure où il peut rejouer

// ============================== la télé ==============================
fonction preparer_monde()
  monde3d {carte: CARTE, murs: MURS, sol: "#3b3428", plafond: "#14141f"}
fin

fonction chercher_tele()
  pour chaque nom dans TELES
    local l = furnis(nom)
    si longueur(l) > 0 alors retour l[1]
  fin
  retour rien
fin

fonction brancher_tele()
  local t = chercher_tele()
  si t = tele alors retour rien
  tele = t
  si tele = rien alors
    ecran3d rien
    hud "📺 SALON TÉLÉ   ·   pose un grand écran MTV au mur pour allumer la console"
  sinon
    ecran3d tele, REGLAGE
    hud "📺 SALON TÉLÉ   ·   assieds-toi sur un canapé pour jouer sur la télé"
  fin
fin

// ============================== la partie ==============================
fonction vider()
  pour chaque o dans objets3d()
    supprimer o
  fin
fin

fonction lancer_partie(j)
  vider()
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
  pilote = j
  j.pv3d = PV_MAX
  j.vies = VIES
  j.frappe = 0
  marcher_au_clic j, faux
  vue3d j, vrai, DEPART[1], DEPART[2], 0
  annoncer "📺 {j.nom} prend la manette ! Regardez la télé…"
  dire j, "🎮 ⬆⬇ avancer · ⬅➡ tourner · Espace tirer · Échap pour te lever. Trouve la clé 🗝 puis le portail 🌀 !"
fin

// la partie s'arrête (gagnée, perdue, ou le joueur s'est levé)
fonction arreter(j)
  en_jeu = faux
  pilote = rien
  vider()
  si j != rien alors
    si j.en3d alors vue3d j, faux
    marcher_au_clic j, vrai
    repos[j.id] = maintenant() + PAUSE_ENTRE_PARTIES
  fin
  si tele != rien alors hud "📺 SALON TÉLÉ   ·   assieds-toi sur un canapé pour jouer sur la télé"
fin

fonction fin_partie(j, gagne)
  local temps = arrondi(maintenant() - debut, 1)
  arreter(j)
  si gagne alors
    local record = charger(j, "salon_tele")
    si record = rien ou temps < record alors sauver(j, "salon_tele", temps)
    banniere "🏆 {j.nom} sort de la Crypte en {temps} s !", 4, "#ffe27a"
    particules j, "confettis"
    local top = classement("salon_tele", 3, "croissant")
    local t = ""
    pour chaque r dans top
      t = t + "  {r[1]} {r[2]} s"
    fin
    annoncer "🏆 Meilleurs temps :{t}"
  sinon
    banniere "💀 {j.nom} est tombé dans la Crypte…", 3, "#ff9b9b"
  fin
  dire j, "Reste assis pour rejouer dans {PAUSE_ENTRE_PARTIES} s, ou Échap / !lever pour partir."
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
    j.vies -= 1
    si j.vies <= 0 alors
      fin_partie(j, faux)
      retour rien
    fin
    banniere j, "💀 Les Ombres t'ont eu… ({j.vies} vie(s))", 2.5, "#ff9b9b"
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
      fin_partie(j, vrai)
      retour rien
    fin
  fin
fin

fonction afficher_hud()
  local etat_cle = "🗝 la clé"
  si porte_ouverte alors etat_cle = "🌀 vite au portail"
  hud "📺 {pilote.nom} joue   ·   ❤ {pilote.pv3d}   ·   💗 {pilote.vies}   ·   👻 {longueur(ombres)}   ·   {etat_cle}   ·   ⏱ {plancher(maintenant() - debut)} s"
fin

fonction joueurs_3d()
  si pilote != rien et pilote.en3d alors retour [pilote]
  retour []
fin

// quelqu'un d'assis, libre, qui n'est pas au repos
fonction candidat()
  pour chaque j dans joueurs
    local r = repos[j.id]
    si j.assis et (r = rien ou maintenant() >= r) alors retour j
  fin
  retour rien
fin

// ============================== événements ==============================
au demarrage
  preparer_monde()
  brancher_tele()
  local n = 0
  tant que vrai
    n += 1
    si n % 7 = 0 alors brancher_tele()          // la télé a été posée, enlevée ou changée
    si en_jeu alors
      si pilote = rien ou non pilote.present ou non pilote.en3d alors
        arreter(pilote)
      sinon
        tour_ombres()
        ramasser()
        si en_jeu alors afficher_hud()
      fin
    sinon si tele != rien alors
      local j = candidat()
      si j != rien alors lancer_partie(j)
    fin
    attendre 0.3
  fin
fin

quand quitte vue3d
  si moi = pilote alors
    arreter(moi)
    dire "Tu te lèves du canapé. Rassieds-toi pour rejouer !"
  fin
fin

quand sort
  si moi = pilote alors arreter(moi)
  repos[moi.id] = rien
fin

quand dit
  local m = minuscules(message)
  si m = "!lever" et moi = pilote alors
    arreter(moi)
    dire "Tu te lèves du canapé."
  fin
fin

quand entre
  attendre 1
  si tele != rien alors dire "📺 Le Salon Télé : assieds-toi sur un canapé pour jouer sur la télé !"
fin

// ============================== tests ==============================
test "le niveau"
  local ok = vrai
  pour chaque r dans CARTE
    si longueur(r) != 20 alors ok = faux
  fin
  verifier ok et longueur(CARTE) = 14, "20 × 14"
  preparer_monde()
  pour chaque p dans OMBRES + COEURS
    verifier libre(p[1], p[2]), "({p[1]}, {p[2]}) est une case libre"
  fin
fin

test "pas de télé dans la room : la console attend"
  brancher_tele()
  verifier tele = rien, "pas de télé"
  verifier non moi.assis, "pas assis"
  verifier candidat() = rien, "personne ne joue"
fin

test "une partie sur la télé"
  lancer_partie(moi)
  verifier en_jeu et pilote = moi et moi.en3d et moi.vies = VIES, "il a la manette"
  blesser(moi, 200)
  verifier moi.vies = VIES - 1 et moi.x3d = DEPART[1], "une vie de moins, retour au départ"
  deplacer3d moi, CLE[1], CLE[2]
  ramasser()
  verifier porte_ouverte, "la clé ouvre le caveau"
  deplacer3d moi, 16.5, 11.5
  ramasser()
  verifier non en_jeu et non moi.en3d et pilote = rien, "le portail termine la partie"
  verifier charger(moi, "salon_tele") != rien, "le temps est sauvé"
  verifier repos[moi.id] != rien, "une pause avant de rejouer"
fin

test "perdre toutes ses vies"
  lancer_partie(moi)
  repeter VIES fois
    blesser(moi, 500)
  fin
  verifier non en_jeu et non moi.en3d, "partie perdue"
fin

test "se lever"
  lancer_partie(moi)
  arreter(moi)
  verifier non en_jeu et non moi.en3d, "la télé revient en attente"
fin
