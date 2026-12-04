// ================================ LOUP-GAROU ================================
// Un jeu de rôles secret pour 4 à 18 joueurs, sur une place de village ronde autour d'un feu de camp.
// Le script construit la place lui-même. Sans la carte (VILLAGE = faux), il marche dans n'importe quelle room.
// Tout ce qui est secret passe par des panneaux privés : ta carte de rôle (qui se retourne), les choix de la nuit et
// les votes en cliquant sur les portraits des joueurs. La nuit, la room s'assombrit ; les morts révèlent leur carte.
// Il faut RoomScript 0.2 (panneaux, voile, bannières, sons).
//
// Dans le chat :
//   !lg ou !jouer   → s'inscrire          !quitter → se désinscrire        !joueurs → la liste
//   !role           → revoir son rôle (en privé)
//   !start          → lancer la partie    (organisateurs, voir ADMINS ; 4 inscrits au moins)
//   !vote           → finir le débat plus tôt et passer au vote (organisateurs)
//   !reset          → arrêter la partie   (organisateurs)
//
// Rôles : 🐺 Loup-garou (1 à 3), 🔮 Voyante (sonde un joueur chaque nuit), 🧪 Sorcière (une potion de vie, une de
// mort), 🏹 Chasseur (emporte quelqu'un avec lui en mourant), 🧑‍🌾 Villageois.
// Les villageois gagnent quand tous les loups sont morts ; les loups, quand ils sont aussi nombreux que les autres.
//
// Images et sons (facultatifs : sans eux, les cartes ont des emoji et le jeu est muet). Un staff les ajoute une fois :
//   :script image lg_loup https://…/loup.png       (et lg_voyante, lg_sorciere, lg_chasseur, lg_villageois)
//   :script son lg_hurlement https://…/loup.mp3    (et lg_mort, lg_cloche ; lg_nuit et lg_jour : musiques en boucle)

// ---------- Réglages ----------
ADMINS = ["DarkZone"]          // qui peut faire !start, !vote et !reset ; [] = tout le monde
MIN_JOUEURS = 4
MAX_JOUEURS = 18
NUIT = 40                      // secondes pour les loups et la voyante
SORCIERE_T = 20                // secondes pour la sorcière
DEBAT = 60                     // secondes de débat le jour
VOTE = 30                      // secondes pour voter
CHASSEUR_T = 20                // secondes pour le tir du chasseur

// ---------- La carte (VILLAGE = faux : pas de place, pas de téléportation) ----------
VILLAGE = vrai
CENTRE_X = 19                  // le feu de camp
CENTRE_Y = 9
RAYON = 6                      // la place du village
RAYON_SIEGES = 5               // le cercle des sièges
CIMETIERE = zone(11, 16, 15, 18)
HALL = zone(4, 2, 8, 13)
C_NUIT = 11                    // couleurs des dalles Banzai : bleu la nuit
C_JOUR = 13                    // jaune le jour
C_SIEGE = 10                   // cyan : un siège occupé
C_MORT = 0                     // noir : le siège d'un mort
C_FEU = 14                     // orange

LOUP = "loup"
VOYANTE = "voyante"
SORCIERE = "sorciere"
CHASSEUR = "chasseur"
VILLAGEOIS = "villageois"

// ---------- État ----------
phase = "lobby"                // lobby → nuit → jour → vote → … → fini
inscrits = []
vivants = []
numero = 0
votes_loups = []               // [loup, cible]
votes_jour = []                // [votant, cible]
voyante_faite = faux
sorciere_faite = faux
potion_vie = vrai
potion_mort = vrai
sauve = faux
empoisonne = rien
tir_chasseur = rien
debat_fin = 0
sol = []                       // les dalles de la place
sol_cases = []                 // leurs cases (même ordre)
sieges = []                    // les cases des sièges, autour du feu
feu = rien

// ============================== les règles (sans room : testées plus bas) ==============================
// les rôles pour n joueurs, à distribuer au hasard
fonction distribuer(n)
  local nb_loups = 1
  si n >= 6 alors nb_loups = 2
  si n >= 10 alors nb_loups = 3
  local roles = []
  repeter nb_loups fois
    ajouter(roles, LOUP)
  fin
  ajouter(roles, VOYANTE)
  si n >= 6 alors ajouter(roles, SORCIERE)
  si n >= 7 alors ajouter(roles, CHASSEUR)
  tant que longueur(roles) < n
    ajouter(roles, VILLAGEOIS)
  fin
  retour roles
fin

// la cible qui a le plus de voix (rien si égalité ou aucun vote) ; votes = [[votant, cible], …]
fonction majorite(votes)
  local cibles = []
  local voix = []
  pour chaque v dans votes
    local p = position(cibles, v[2])
    si p = 0 alors
      ajouter(cibles, v[2])
      ajouter(voix, 1)
    sinon
      voix[p] += 1
    fin
  fin
  si longueur(cibles) = 0 alors retour rien
  local meilleur = 1
  local egalite = faux
  local i = 1
  pour chaque n dans voix
    si i > 1 alors
      si n > voix[meilleur] alors
        meilleur = i
        egalite = faux
      sinon si n = voix[meilleur] alors
        egalite = vrai
      fin
    fin
    i += 1
  fin
  si egalite alors retour rien
  retour cibles[meilleur]
fin

// « X : 3 voix, Y : 1 voix »
fonction decompte(votes)
  local cibles = []
  local voix = []
  pour chaque v dans votes
    local p = position(cibles, v[2])
    si p = 0 alors
      ajouter(cibles, v[2])
      ajouter(voix, 1)
    sinon
      voix[p] += 1
    fin
  fin
  local t = ""
  local i = 1
  pour chaque c dans cibles
    si t != "" alors t = t + ", "
    t = t + "{texte(c)} : {voix[i]} voix"
    i += 1
  fin
  si t = "" alors retour "aucun vote"
  retour t
fin

// qui a gagné, d'après les rôles des vivants : "loups", "village" ou rien
fonction vainqueur(roles)
  local loups = 0
  pour chaque r dans roles
    si r = LOUP alors loups += 1
  fin
  si loups = 0 alors retour "village"
  si loups >= longueur(roles) - loups alors retour "loups"
  retour rien
fin

fonction nom_role(r)
  si r = LOUP alors retour "🐺 LOUP-GAROU"
  si r = VOYANTE alors retour "🔮 VOYANTE"
  si r = SORCIERE alors retour "🧪 SORCIÈRE"
  si r = CHASSEUR alors retour "🏹 CHASSEUR"
  retour "🧑‍🌾 VILLAGEOIS"
fin

fonction explication(r)
  si r = LOUP alors retour "Chaque nuit, choisis avec les autres loups qui dévorer. Le jour, fais-toi passer pour un villageois."
  si r = VOYANTE alors retour "Chaque nuit, tu découvres le rôle d'un joueur. Aide le village sans te faire repérer par les loups."
  si r = SORCIERE alors retour "Tu as une potion de vie (sauver la victime des loups) et une potion de mort (tuer quelqu'un), une fois chacune."
  si r = CHASSEUR alors retour "Si tu meurs, tu tires sur un joueur de ton choix et il meurt avec toi."
  retour "Trouve les loups pendant le débat et vote pour les éliminer."
fin

fonction nom_court(r)
  si r = LOUP alors retour "Loup-garou"
  si r = VOYANTE alors retour "Voyante"
  si r = SORCIERE alors retour "Sorcière"
  si r = CHASSEUR alors retour "Chasseur"
  retour "Villageois"
fin

fonction couleur_role(r)
  si r = LOUP alors retour "#e74c3c"
  si r = VOYANTE alors retour "#a66bdc"
  si r = SORCIERE alors retour "#2ecc71"
  si r = CHASSEUR alors retour "#e67e22"
  retour "#5dade2"
fin

fonction emoji_role(r)
  si r = LOUP alors retour "🐺"
  si r = VOYANTE alors retour "🔮"
  si r = SORCIERE alors retour "🧪"
  si r = CHASSEUR alors retour "🏹"
  retour "🧑‍🌾"
fin

// l'image du rôle si un staff l'a ajoutée (img:lg_loup…), sinon son emoji
fonction image_role(r)
  si existe_media("img:lg_" + r) alors retour "img:lg_" + r
  retour emoji_role(r)
fin

fonction carte_role(r)
  retour carte(nom_court(r), image_role(r), explication(r), couleur_role(r))
fin

fonction jouer_son(nom, volume)
  si existe_media("son:lg_" + nom) alors son "son:lg_" + nom, volume
fin

fonction jouer_musique(nom, volume)
  si nom != "" et existe_media("son:lg_" + nom) alors
    musique "son:lg_" + nom, volume
  sinon
    musique rien
  fin
fin

fonction est_admin(j)
  si longueur(ADMINS) = 0 alors retour vrai
  retour j.nom dans ADMINS
fin

// ============================== la place du village ==============================
fonction cases_place()
  local out = []
  pour y de CENTRE_Y - RAYON a CENTRE_Y + RAYON
    pour x de CENTRE_X - RAYON a CENTRE_X + RAYON
      si (x - CENTRE_X) * (x - CENTRE_X) + (y - CENTRE_Y) * (y - CENTRE_Y) <= RAYON * RAYON + 1 alors ajouter(out, case(x, y))
    fin
  fin
  retour out
fin

fonction calculer_sieges()
  sieges = []
  pour k de 1 a MAX_JOUEURS
    local a = 2 * pi() * (k - 1) / MAX_JOUEURS
    local c = case(arrondi(CENTRE_X + RAYON_SIEGES * cos(a)), arrondi(CENTRE_Y + RAYON_SIEGES * sin(a)))
    si c pas dans sieges alors ajouter(sieges, c)
  fin
fin

fonction construire_village()
  calculer_sieges()
  sol_cases = cases_place()
  sol = []
  pour chaque c dans sol_cases
    ajouter(sol, poser("bb_patch1", c))
  fin
  feu = sol[position(sol_cases, case(CENTRE_X, CENTRE_Y))]
  ambiance(faux)
fin

fonction dalle_de(c)
  local i = position(sol_cases, c)
  si i = 0 alors retour rien
  retour sol[i]
fin

// la nuit tombe / le jour se lève : voile sur la room, bannière, musique
fonction tomber_la_nuit()
  voile "#060a28", 0.7, 3
  banniere "🌙 LA NUIT TOMBE…", 3, "#b8c7ff"
  jouer_son("hurlement", 90)
  jouer_musique("nuit", 35)
fin

fonction lever_le_jour()
  voile rien, 3
  banniere "☀️ LE JOUR SE LÈVE", 3, "#ffe27a"
  jouer_son("cloche", 80)
  jouer_musique("jour", 30)
fin

// le sol bleu la nuit, jaune le jour ; les sièges des vivants en cyan, ceux des morts en noir
fonction ambiance(de_nuit)
  si non VILLAGE alors retour rien
  si de_nuit alors
    etat sol, C_NUIT
  sinon
    etat sol, C_JOUR
  fin
  si feu != rien alors
    etat feu, C_FEU
    etiquette feu, "🔥", "#ffb347"
  fin
  pour chaque p dans inscrits
    si p.siege != rien et p.siege > 0 alors
      local d = dalle_de(sieges[p.siege])
      si d != rien et p dans vivants alors etat d, C_SIEGE
      si d != rien et p pas dans vivants alors etat d, C_MORT
    fin
  fin
fin

// ============================== le lobby ==============================
fonction inscrire(j)
  si phase != "lobby" alors
    dire j, "Une partie est en cours, attends la suivante."
    retour rien
  fin
  si j dans inscrits alors
    dire j, "Tu es déjà inscrit ({longueur(inscrits)} joueurs)."
    retour rien
  fin
  si longueur(inscrits) >= MAX_JOUEURS alors
    dire j, "La partie est pleine ({MAX_JOUEURS} joueurs)."
    retour rien
  fin
  ajouter(inscrits, j)
  annoncer "🐺 {j.nom} rejoint la partie ({longueur(inscrits)} joueurs)."
  hud_lobby()
fin

fonction hud_lobby()
  hud "🐺 LOUP-GAROU   ·   !lg pour jouer   ·   {longueur(inscrits)} inscrit(s), {MIN_JOUEURS} minimum   ·   !start pour lancer"
fin

fonction liste_noms(l)
  local t = ""
  pour chaque j dans l
    si t != "" alors t = t + ", "
    t = t + j.nom
  fin
  retour t
fin

// ============================== la partie ==============================
fonction lancer(j)
  si phase != "lobby" alors
    dire j, "Une partie est déjà en cours."
    retour rien
  fin
  // ceux qui sont partis entre-temps ne jouent pas
  local presents = []
  pour chaque p dans inscrits
    si p.present alors ajouter(presents, p)
  fin
  inscrits = presents
  si longueur(inscrits) < MIN_JOUEURS alors
    annoncer "Il faut au moins {MIN_JOUEURS} joueurs (!lg pour s'inscrire). Inscrits : {longueur(inscrits)}."
    retour rien
  fin
  phase = "nuit"
  numero = 0
  potion_vie = vrai
  potion_mort = vrai
  vivants = melanger(inscrits)
  local roles = distribuer(longueur(vivants))
  pour i de 1 a longueur(vivants)
    local p = vivants[i]
    p.role = roles[i]
    p.en_vie = vrai
    p.siege = i
    etiquette p, rien
    si VILLAGE alors tp p, sieges[i]
  fin
  local loups = []
  pour chaque p dans vivants
    si p.role = LOUP alors ajouter(loups, p)
  fin
  pour chaque p dans vivants
    montrer_role(p, vrai)
    dire p, "Ton rôle : {nom_role(p.role)}. {explication(p.role)}"
    si p.role = LOUP et longueur(loups) > 1 alors dire p, "🐺 Les loups sont : {liste_noms(loups)}."
  fin
  banniere "🐺 LOUP-GAROU", 3, "#ffb3a7"
  annoncer "🐺 La partie commence avec {longueur(vivants)} joueurs, dont {longueur(loups)} loup(s) ! Regardez votre carte (!role pour la revoir)."
  attendre 6
  fermer("role")
  tant que phase != "fini" et phase != "lobby"
    nuit()
    si phase = "fini" ou phase = "lobby" alors sortir
    jour()
  fin
fin

// attend jusqu'à l'heure « fin » (ou que la condition soit remplie), en mettant le bandeau à jour
fonction patienter(fin_t, titre, condition)
  tant que maintenant() < fin_t et phase != "lobby"
    si condition = "loups" et nuit_finie() alors sortir
    si condition = "sorciere" et sorciere_faite alors sortir
    si condition = "vote" et longueur(votes_jour) >= longueur(vivants) alors sortir
    si condition = "debat" et maintenant() >= debat_fin alors sortir
    si condition = "chasseur" et tir_chasseur != rien alors sortir
    local extra = ""
    si condition = "vote" alors extra = "   ·   {longueur(votes_jour)}/{longueur(vivants)} votes"
    hud "{titre}   ·   {plancher(fin_t - maintenant())} s   ·   {longueur(vivants)} vivants{extra}"
    attendre 1
  fin
fin

fonction nuit_finie()
  si non voyante_faite et role_vivant(VOYANTE) != rien alors retour faux
  pour chaque p dans vivants
    si p.role = LOUP alors
      local a_vote = faux
      pour chaque v dans votes_loups
        si v[1] = p alors a_vote = vrai
      fin
      si non a_vote alors retour faux
    fin
  fin
  retour vrai
fin

fonction role_vivant(r)
  pour chaque p dans vivants
    si p.role = r alors retour p
  fin
  retour rien
fin

// un panneau privé avec les portraits des cibles ; la réponse arrive dans « quand choisit id » (choix = n° de la cible,
// longueur(cibles) + 1 = le dernier bouton). Le panneau reste ouvert : on peut changer d'avis jusqu'à ce qu'il se ferme.
fonction choisir_cible(j, id, titre, cibles, dernier, secondes, consigne)
  j.cibles = cibles
  local portraits = []
  pour chaque c dans cibles
    ajouter(portraits, bouton(avatar(c, c.nom)))
  fin
  local items = []
  si consigne != "" alors ajouter(items, ligne(consigne, "normal", "#d6d8e6"))
  ajouter(items, rangee(portraits))
  si secondes > 0 alors ajouter(items, minuteur(secondes))
  ajouter(items, bouton(dernier, "#555b70"))
  panneau j, id, titre, items, "fixe garder large"
fin

// ferme un panneau chez tous les joueurs de la partie
fonction fermer(id)
  pour chaque p dans inscrits
    si p.present alors panneau p, id, rien
  fin
fin

// la carte de rôle (retournée la première fois) ; un loup voit aussi sa meute
fonction montrer_role(p, animer)
  local items = [carte_role(p.role)]
  si p.role = LOUP alors
    local meute = []
    pour chaque q dans vivants
      si q.role = LOUP et q != p alors ajouter(meute, avatar(q, q.nom))
    fin
    si longueur(meute) > 0 alors
      ajouter(items, ligne("Ta meute :", "petit", "#ff9b9b"))
      ajouter(items, rangee(meute))
    fin
  fin
  ajouter(items, bouton("J'ai compris"))
  local opts = ""
  si animer alors opts = "retourner"
  panneau p, "role", "Ton rôle (secret !)", items, opts
fin

// tout le monde voit la carte du mort se retourner
fonction reveler(j, raison)
  pour chaque p dans inscrits
    si p.present alors panneau p, "mort_{j.id}", "💀 {j.nom} est mort(e)", [ligne(raison, "normal", "#d6d8e6"), rangee([avatar(j, j.nom), carte_role(j.role)])], "retourner"
  fin
fin

fonction nuit()
  numero += 1
  phase = "nuit"
  ambiance(vrai)
  votes_loups = []
  voyante_faite = faux
  sorciere_faite = faux
  sauve = faux
  empoisonne = rien
  tomber_la_nuit()
  annoncer "🌙 Nuit {numero} : le village s'endort… Les loups, la voyante et la sorcière reçoivent un panneau."
  pour chaque p dans vivants
    si p.role = LOUP alors
      local proies = []
      pour chaque q dans vivants
        si q.role != LOUP alors ajouter(proies, q)
      fin
      choisir_cible(p, "loup", "🐺 Qui dévorer cette nuit ?", proies, "Personne", NUIT, "Mettez-vous d'accord avec la meute (chat privé : les loups voient vos choix).")
    sinon si p.role = VOYANTE alors
      local autres = vivants + []
      retirer(autres, p)
      choisir_cible(p, "voyante", "🔮 Quel joueur veux-tu sonder ?", autres, "Personne", NUIT, "Tu découvriras sa carte.")
    fin
  fin
  patienter(maintenant() + NUIT, "🌙 Nuit {numero} : les loups chassent", "loups")
  fermer("loup")
  fermer("voyante")
  si phase = "lobby" alors retour rien
  local victime = majorite(votes_loups)
  // la sorcière
  local s = role_vivant(SORCIERE)
  si s != rien et (potion_vie ou potion_mort) alors
    local items = []
    s.actions = []
    si victime != rien alors
      ajouter(items, ligne("Les loups ont attaqué :", "normal"))
      ajouter(items, avatar(victime, victime.nom))
    sinon
      ajouter(items, ligne("Personne n'a été attaqué cette nuit.", "normal"))
    fin
    si victime != rien et potion_vie alors
      ajouter(items, bouton("🧪 Sauver {victime.nom} (potion de vie)", "#27ae60"))
      ajouter(s.actions, "sauver")
    fin
    si potion_mort alors
      ajouter(items, bouton("☠ Empoisonner quelqu'un (potion de mort)", "#8e44ad"))
      ajouter(s.actions, "poison")
    fin
    ajouter(items, bouton("Ne rien faire", "#555b70"))
    ajouter(s.actions, "rien")
    ajouter(items, minuteur(SORCIERE_T))
    panneau s, "sorciere", "🧪 La sorcière se réveille", items, "fixe"
    patienter(maintenant() + SORCIERE_T, "🌙 Nuit {numero} : la sorcière prépare ses potions", "sorciere")
    panneau s, "sorciere", rien
    panneau s, "poison", rien
  fin
  si phase = "lobby" alors retour rien
  // le matin
  phase = "jour"
  ambiance(faux)
  lever_le_jour()
  attendre 2
  local morts = []
  si victime != rien et non sauve alors ajouter(morts, victime)
  si empoisonne != rien et empoisonne pas dans morts alors ajouter(morts, empoisonne)
  si longueur(morts) = 0 alors
    annoncer "☀️ Le jour se lève : personne n'est mort cette nuit !"
  sinon
    annoncer "☀️ Le jour se lève…"
    pour chaque m dans morts
      tuer(m, "dévoré(e) cette nuit")
    fin
  fin
  verifier_fin()
fin

fonction jour()
  si phase != "jour" alors retour rien
  debat_fin = maintenant() + DEBAT
  annoncer "☀️ Débat ! Vous avez {DEBAT} secondes pour trouver les loups. Survivants : {liste_noms(vivants)}."
  patienter(debat_fin, "☀️ Jour {numero} : débat", "debat")
  si phase = "lobby" alors retour rien
  phase = "vote"
  votes_jour = []
  pour chaque p dans vivants
    local autres = vivants + []
    retirer(autres, p)
    choisir_cible(p, "vote", "🗳 Qui éliminer ?", autres, "Ne pas voter", VOTE, "Clique sur un portrait (tu peux changer d'avis jusqu'à la fin).")
  fin
  banniere "🗳 LE VILLAGE VOTE", 2
  annoncer "🗳 Votez dans votre panneau ({VOTE} s) !"
  patienter(maintenant() + VOTE, "🗳 Jour {numero} : vote", "vote")
  fermer("vote")
  si phase = "lobby" alors retour rien
  local votes_reels = []
  pour chaque v dans votes_jour
    si v[2] != rien alors ajouter(votes_reels, [v[1], v[2].nom])
  fin
  annoncer "🗳 Résultat : {decompte(votes_reels)}."
  local nom = majorite(votes_reels)
  si nom = rien alors
    annoncer "Égalité ou aucun vote : personne n'est éliminé aujourd'hui."
  sinon
    tuer(joueur_vivant(nom), "éliminé(e) par le village")
  fin
  phase = "nuit"
  verifier_fin()
fin

fonction joueur_vivant(nom)
  pour chaque p dans vivants
    si p.nom = nom alors retour p
  fin
  retour rien
fin

fonction tuer(j, raison)
  si j = rien ou j pas dans vivants alors retour rien
  retirer(vivants, j)
  j.en_vie = faux
  etiquette j, "💀", "#dddddd"
  flash "#8b0000", 0.6
  secouer 1
  jouer_son("mort", 90)
  reveler(j, raison)
  si VILLAGE et j.present alors
    tp j, CIMETIERE
    ambiance(phase = "nuit")
  fin
  annoncer "💀 {j.nom} est mort(e), {raison}. C'était : {nom_role(j.role)}."
  si j.role = CHASSEUR et j.present et longueur(vivants) > 0 alors
    tir_chasseur = rien
    choisir_cible(j, "chasseur", "🏹 Tu meurs : sur qui tires-tu ?", vivants + [], "Personne", CHASSEUR_T, "Ta dernière balle.")
    annoncer "🏹 {j.nom} était chasseur : il a {CHASSEUR_T} secondes pour tirer…"
    patienter(maintenant() + CHASSEUR_T, "🏹 Le chasseur vise…", "chasseur")
    panneau j, "chasseur", rien
    si tir_chasseur != rien alors tuer(tir_chasseur, "abattu(e) par le chasseur")
  fin
fin

fonction verifier_fin()
  si phase = "lobby" ou phase = "fini" alors retour rien
  local roles = []
  pour chaque p dans vivants
    ajouter(roles, p.role)
  fin
  local v = vainqueur(roles)
  si v = rien alors retour rien
  phase = "fini"
  voile rien, 2
  jouer_musique("", 0)
  local titre = "🐺 LES LOUPS GAGNENT"
  si v = "village" alors titre = "🎉 LE VILLAGE GAGNE"
  banniere titre, 4
  si v = "village" alors
    annoncer "🎉 Tous les loups sont morts : LE VILLAGE GAGNE !"
  sinon
    annoncer "🐺 Les loups sont aussi nombreux que les villageois : LES LOUPS GAGNENT !"
  fin
  local cartes = []
  pour chaque p dans inscrits
    local etat_j = "💀 "
    si p dans vivants alors etat_j = "❤ "
    ajouter(cartes, carte(p.nom, image_role(p.role), etat_j + nom_court(p.role), couleur_role(p.role)))
  fin
  pour chaque p dans inscrits
    si p.present alors panneau p, "fin", titre, [ligne("Les cartes de la partie", "grand"), rangee(cartes), bouton("Fermer")], "large retourner"
  fin
  local t = ""
  pour chaque p dans inscrits
    si t != "" alors t = t + " · "
    t = t + "{p.nom} : {nom_role(p.role)}"
  fin
  annoncer "Les rôles : {t}"
  hud "🐺 LOUP-GAROU   ·   victoire : {v}   ·   !lg pour la prochaine partie"
  attendre 10
  revenir_au_lobby()
fin

fonction revenir_au_lobby()
  voile rien, 1
  jouer_musique("", 0)
  pour chaque id dans ["role", "loup", "voyante", "vision", "sorciere", "poison", "vote", "chasseur"]
    fermer(id)
  fin
  pour chaque p dans inscrits
    etiquette p, rien
    p.siege = 0
    si VILLAGE et p.present alors tp p, HALL
  fin
  phase = "lobby"
  inscrits = []
  vivants = []
  hud_lobby()
fin

// ============================== les choix dans les fenêtres ==============================
quand choisit "loup"
  si phase != "nuit" ou moi.role != LOUP ou moi pas dans vivants ou choix < 1 alors stop
  local cibles = moi.cibles
  si choix > longueur(cibles) alors
    dire "🐺 Tu ne choisis personne."
    stop
  fin
  local c = cibles[choix]
  local garde = []
  pour chaque v dans votes_loups
    si v[1] != moi alors ajouter(garde, v)
  fin
  ajouter(garde, [moi, c])
  votes_loups = garde
  pour chaque p dans vivants
    si p.role = LOUP alors dire p, "🐺 {moi.nom} veut dévorer {c.nom}."
  fin
fin

quand choisit "voyante"
  si phase != "nuit" ou moi.role != VOYANTE ou voyante_faite ou choix < 1 alors stop
  voyante_faite = vrai
  panneau moi, "voyante", rien
  local cibles = moi.cibles
  si choix > longueur(cibles) alors stop
  local c = cibles[choix]
  panneau moi, "vision", "🔮 Ta vision", [ligne("{c.nom} est…", "grand"), carte_role(c.role), bouton("Fermer")], "retourner"
  dire "🔮 {c.nom} est : {nom_role(c.role)}."
fin

quand choisit "sorciere"
  si moi.role != SORCIERE ou sorciere_faite ou choix < 1 ou choix > longueur(moi.actions) alors stop
  local action = moi.actions[choix]
  si action = "sauver" et potion_vie alors
    sauve = vrai
    potion_vie = faux
    dire "🧪 Tu as sauvé la victime."
    sorciere_faite = vrai
  sinon si action = "poison" et potion_mort alors
    local autres = vivants + []
    retirer(autres, moi)
    choisir_cible(moi, "poison", "☠ Qui empoisonner ?", autres, "Personne", 0, "")
  sinon
    sorciere_faite = vrai
  fin
fin

quand choisit "poison"
  si moi.role != SORCIERE ou sorciere_faite ou choix < 1 alors stop
  sorciere_faite = vrai
  panneau moi, "poison", rien
  local cibles = moi.cibles
  si choix > longueur(cibles) ou non potion_mort alors stop
  empoisonne = cibles[choix]
  potion_mort = faux
  dire "☠ Tu as empoisonné {empoisonne.nom}."
fin

quand choisit "vote"
  si phase != "vote" ou moi pas dans vivants ou choix < 1 alors stop
  local cibles = moi.cibles
  local c = rien
  si choix <= longueur(cibles) alors c = cibles[choix]
  local garde = []
  pour chaque v dans votes_jour
    si v[1] != moi alors ajouter(garde, v)
  fin
  ajouter(garde, [moi, c])
  votes_jour = garde
  si c = rien alors
    dire "Tu ne votes pas."
  sinon
    dire "Ton vote : {c.nom}."
  fin
fin

quand choisit "chasseur"
  si moi.role != CHASSEUR ou choix < 1 alors stop
  local cibles = moi.cibles
  si choix <= longueur(cibles) alors tir_chasseur = cibles[choix]
  panneau moi, "chasseur", rien
fin

// ============================== le chat ==============================
au demarrage
  si VILLAGE alors construire_village()
  hud_lobby()
fin

quand entre
  attendre 0.5
  dire "🐺 Loup-garou ! Tape !lg pour t'inscrire à la prochaine partie."
fin

quand sort
  si moi dans inscrits et phase = "lobby" alors
    retirer(inscrits, moi)
    hud_lobby()
  fin
  si moi dans vivants alors
    tuer(moi, "a quitté le village")
    verifier_fin()
  fin
fin

quand dit
  local m = minuscules(message)
  si m = "!lg" ou m = "!jouer" alors
    inscrire(moi)
  sinon si m = "!quitter" alors
    si phase = "lobby" et moi dans inscrits alors
      retirer(inscrits, moi)
      annoncer "{moi.nom} quitte la partie ({longueur(inscrits)} joueurs)."
      hud_lobby()
    fin
  sinon si m = "!joueurs" alors
    si phase = "lobby" alors
      dire "Inscrits ({longueur(inscrits)}) : {liste_noms(inscrits)}"
    sinon
      dire "Survivants ({longueur(vivants)}) : {liste_noms(vivants)}"
    fin
  sinon si m = "!role" alors
    si moi dans inscrits et phase != "lobby" alors montrer_role(moi, faux)
  sinon si m = "!start" alors
    si non est_admin(moi) alors
      dire "Seuls les organisateurs peuvent lancer la partie."
      stop
    fin
    lancer(moi)
  sinon si m = "!vote" alors
    si est_admin(moi) et phase = "jour" alors debat_fin = maintenant()
  sinon si m = "!reset" alors
    si non est_admin(moi) alors
      dire "Seuls les organisateurs peuvent arrêter la partie."
      stop
    fin
    annoncer "Partie arrêtée par {moi.nom}."
    revenir_au_lobby()
  fin
fin

// ============================== tests ==============================
test "les rôles selon le nombre de joueurs"
  pour chaque n dans [4, 6, 7, 10, 18]
    local r = distribuer(n)
    local loups = 0
    pour chaque x dans r
      si x = LOUP alors loups += 1
    fin
    verifier longueur(r) = n, "{n} joueurs : {n} rôles"
    verifier VOYANTE dans r, "{n} joueurs : une voyante"
    si n = 4 alors verifier loups = 1 et SORCIERE pas dans r, "4 joueurs : 1 loup, pas de sorcière"
    si n = 7 alors verifier loups = 2 et SORCIERE dans r et CHASSEUR dans r, "7 joueurs : 2 loups, sorcière et chasseur"
    si n = 10 alors verifier loups = 3, "10 joueurs : 3 loups"
  fin
fin

test "la majorité des votes"
  verifier majorite([["a", "x"], ["b", "x"], ["c", "y"]]) = "x", "2 voix contre 1"
  verifier majorite([["a", "x"], ["b", "y"]]) = rien, "égalité : personne"
  verifier majorite([]) = rien, "aucun vote : personne"
  verifier majorite([["a", "x"], ["b", "x"], ["c", "x"]]) = "x", "tout le monde vote pareil : éliminé"
  verifier decompte([]) = "aucun vote", "décompte vide"
  verifier majorite([["a", "y"], ["b", "x"], ["c", "x"], ["d", "y"], ["e", "x"]]) = "x", "3 voix contre 2"
  verifier decompte([["a", "x"], ["b", "x"], ["c", "y"]]) = "x : 2 voix, y : 1 voix", "le décompte"
fin

test "qui gagne"
  verifier vainqueur([VILLAGEOIS, VOYANTE]) = "village", "plus de loups : le village gagne"
  verifier vainqueur([LOUP, VILLAGEOIS]) = "loups", "1 loup contre 1 : les loups gagnent"
  verifier vainqueur([LOUP, LOUP, VILLAGEOIS, CHASSEUR]) = "loups", "2 contre 2 : les loups gagnent"
  verifier vainqueur([LOUP, VILLAGEOIS, VOYANTE]) = rien, "1 contre 2 : la partie continue"
fin

test "le lobby"
  phase = "lobby"
  inscrits = []
  inscrire(moi)
  inscrire(moi)
  verifier longueur(inscrits) = 1, "on ne s'inscrit qu'une fois"
  phase = "nuit"
  inscrits = []
  inscrire(moi)
  verifier longueur(inscrits) = 0, "pas d'inscription pendant une partie"
  phase = "lobby"
fin

test "la place du village"
  calculer_sieges()
  verifier longueur(sieges) = MAX_JOUEURS, "{MAX_JOUEURS} sièges, tous différents"
  local place = cases_place()
  local dedans = vrai
  pour chaque c dans sieges
    si c pas dans place alors dedans = faux
  fin
  verifier dedans, "les sièges sont sur la place"
  verifier case(CENTRE_X, CENTRE_Y) pas dans sieges, "personne n'est assis dans le feu"
  local isole = vrai
  pour chaque c dans place
    si distance(c, case(11, 16)) < 2 ou distance(c, case(15, 16)) < 2 alors isole = faux
  fin
  verifier isole, "le cimetière ne touche pas la place (les morts ne reviennent pas)"
fin

test "les panneaux se construisent"
  vivants = [moi]
  inscrits = [moi]
  pour chaque r dans [LOUP, VOYANTE, SORCIERE, CHASSEUR, VILLAGEOIS]
    moi.role = r
    montrer_role(moi, vrai)
  fin
  choisir_cible(moi, "vote", "🗳 Qui éliminer ?", [moi], "Ne pas voter", 30, "Clique sur un portrait")
  verifier moi.cibles = [moi], "les cibles sont gardées pour le choix"
  reveler(moi, "dévoré(e) cette nuit")
  fermer("vote")
  tomber_la_nuit()
  lever_le_jour()
  verifier image_role(LOUP) = "🐺" ou image_role(LOUP) = "img:lg_loup", "image ou emoji du loup"
fin
