// ================================ LOUP-GAROU ================================
// Un jeu de rôles secret pour 4 à 18 joueurs, sur une place de village ronde autour d'un feu de camp.
// Le script construit la place lui-même. Sans la carte (VILLAGE = faux), il marche dans n'importe quelle room.
// Tout ce qui est secret passe par des panneaux privés : ta carte de rôle (qui se retourne), les choix de la nuit et
// les votes en cliquant sur les portraits des joueurs. La nuit, la room s'assombrit ; les morts révèlent leur carte.
// Les résultats sont sauvés : !stats et !top montrent les parties gagnées. Il faut RoomScript 0.3 ou plus.
//
// Dans le chat :
//   !lg ou !jouer   → s'inscrire          !quitter → se désinscrire        !joueurs → la liste
//   !role           → revoir son rôle (en privé)      !roles → la liste des rôles
//   !stats          → ses parties et victoires        !top → les meilleurs joueurs
//   !start          → lancer la partie    (organisateurs, voir ADMINS ; 4 inscrits au moins)
//   !vote           → finir le débat plus tôt et passer au vote (organisateurs)
//   !reset          → arrêter la partie   (organisateurs)
//
// Les rôles (ceux de ROLES_EN_PLUS s'ajoutent selon le nombre de joueurs, voir distribuer) :
//   🐺 Loup-garou (1 à 3)  · chaque nuit, la meute dévore un joueur
//   🔮 Voyante             · chaque nuit, découvre le rôle d'un joueur
//   🧪 Sorcière            · une potion de vie et une potion de mort pour toute la partie
//   🏹 Chasseur            · en mourant, emporte un joueur avec lui
//   🛡 Protecteur          · chaque nuit, protège un joueur des loups (pas deux fois de suite le même)
//   💘 Cupidon             · la première nuit, lie deux amoureux : si l'un meurt, l'autre meurt de chagrin ;
//                            s'ils sont les deux derniers en vie, ils gagnent ensemble
//   🧓 Ancien              · survit à la première attaque des loups
//   🤪 Idiot du village    · si le village l'élimine, il est gracié… mais ne vote plus
//   🦊 Flaireur            · chaque nuit, flaire un joueur et ses deux voisins : y a-t-il un loup parmi eux ?
//                            (s'il n'en trouve aucun, il perd son flair)
//   🐦 Accusateur          · chaque nuit, désigne un suspect qui commence le vote du lendemain avec 2 voix
//   🧑‍🌾 Villageois          · trouve les loups pendant le débat et vote
// Les villageois gagnent quand tous les loups sont morts ; les loups, quand ils sont aussi nombreux que les autres.
//
// Images et sons (facultatifs : sans eux, les cartes ont des emoji et le jeu est muet). Un staff les ajoute une fois :
//   :script image lg_loup https://…/loup.png   (lg_ + le rôle : loup, voyante, sorciere, chasseur, protecteur,
//                                               cupidon, ancien, idiot, flaireur, accusateur, villageois)
//   :script son lg_hurlement https://…/loup.mp3    (et lg_mort, lg_cloche ; lg_nuit et lg_jour : musiques en boucle ;
//                                                   avec une seule des deux, elle joue toute la partie)

// ---------- Réglages ----------
ADMINS = ["DarkZone"]          // qui peut faire !start, !vote et !reset ; [] = tout le monde
MIN_JOUEURS = 1                // 1 : on peut lancer seul pour essayer (la partie ne finit pas, !reset pour arrêter) ;
                               // mets 4 pour les vraies parties
MAX_JOUEURS = 18
NUIT = 40                      // secondes pour les rôles de la nuit
SORCIERE_T = 20                // secondes pour la sorcière
DEBAT = 60                     // secondes de débat le jour
VOTE = 30                      // secondes pour voter
CHASSEUR_T = 20                // secondes pour le tir du chasseur
CUPIDON_T = 25                 // secondes pour Cupidon (première nuit)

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
OBSCURITE = vrai               // la nuit : la room dans le noir, éclairée par le feu et un halo autour des vivants
                               // (faux : un simple voile bleu sur l'écran)
NOIR = 0.9                     // l'obscurité de la nuit (0 à 1)

// ---------- Les rôles ----------
LOUP = "loup"
VOYANTE = "voyante"
SORCIERE = "sorciere"
CHASSEUR = "chasseur"
PROTECTEUR = "protecteur"
CUPIDON = "cupidon"
ANCIEN = "ancien"
IDIOT = "idiot"
FLAIREUR = "flaireur"
ACCUSATEUR = "accusateur"
VILLAGEOIS = "villageois"

// les rôles en plus de loups et de la voyante, et à partir de combien de joueurs ils entrent en jeu
// (retire une ligne pour ne pas jouer un rôle)
ROLES_EN_PLUS = [[PROTECTEUR, 5], [SORCIERE, 6], [CHASSEUR, 7], [CUPIDON, 8], [ANCIEN, 9], [IDIOT, 10],
                 [FLAIREUR, 11], [ACCUSATEUR, 12]]

ROLES = [LOUP, VOYANTE, SORCIERE, CHASSEUR, PROTECTEUR, CUPIDON, ANCIEN, IDIOT, FLAIREUR, ACCUSATEUR, VILLAGEOIS]
R_NOMS = ["Loup-garou", "Voyante", "Sorcière", "Chasseur", "Protecteur", "Cupidon", "Ancien", "Idiot du village",
          "Flaireur", "Accusateur", "Villageois"]
R_EMOJIS = ["🐺", "🔮", "🧪", "🏹", "🛡", "💘", "🧓", "🤪", "🦊", "🐦", "🧑‍🌾"]
R_COULEURS = ["#e74c3c", "#a66bdc", "#2ecc71", "#e67e22", "#3498db", "#ff6fa8", "#c9a66b", "#f1c40f", "#e8743b",
              "#5d6d7e", "#5dade2"]
R_TEXTES = ["Chaque nuit, choisis avec les autres loups qui dévorer. Le jour, fais-toi passer pour un villageois.",
            "Chaque nuit, tu découvres le rôle d'un joueur. Aide le village sans te faire repérer par les loups.",
            "Tu as une potion de vie (sauver la victime des loups) et une potion de mort (tuer quelqu'un), une fois chacune.",
            "Si tu meurs, tu tires sur un joueur de ton choix et il meurt avec toi.",
            "Chaque nuit, protège un joueur (toi compris) : les loups ne peuvent pas le tuer. Jamais deux fois de suite le même.",
            "La première nuit, choisis deux amoureux. Si l'un meurt, l'autre meurt de chagrin. S'ils restent les deux derniers, ils gagnent.",
            "Tu es coriace : tu survis à la première attaque des loups.",
            "Si le village vote contre toi, il te reconnaît et te gracie… mais tu ne pourras plus voter.",
            "Chaque nuit, flaire un joueur : tu sais s'il y a un loup parmi lui et ses deux voisins de siège. Sinon, tu perds ton flair.",
            "Chaque nuit, désigne un suspect : il commencera le vote du lendemain avec 2 voix contre lui.",
            "Trouve les loups pendant le débat et vote pour les éliminer."]

// ---------- État ----------
phase = "lobby"                // lobby → nuit → jour → vote → … → fini
inscrits = []
vivants = []
numero = 0
votes_loups = []               // [loup, cible]
votes_jour = []                // [votant, cible]
fait = []                      // les rôles qui ont fini leur action cette nuit
potion_vie = vrai
potion_mort = vrai
sauve = faux
empoisonne = rien
tir_chasseur = rien
protege = rien                 // protégé cette nuit
dernier_protege = rien
amoureux = []
ancien_coriace = vrai
flair_actif = vrai
accuse = rien                  // le suspect de l'accusateur pour le vote du jour
debat_fin = 0
sol = []                       // les dalles de la place
sol_cases = []                 // leurs cases (même ordre)
sieges = []                    // les cases des sièges, autour du feu
feu = rien

// ============================== les règles (sans room : testées plus bas) ==============================
// les rôles pour n joueurs, à distribuer au hasard
fonction distribuer(n)
  si n < 2 alors retour [VOYANTE]                  // seul pour essayer
  local nb_loups = 1
  si n >= 6 alors nb_loups = 2
  si n >= 10 alors nb_loups = 3
  local roles = []
  repeter nb_loups fois
    ajouter(roles, LOUP)
  fin
  ajouter(roles, VOYANTE)
  pour chaque r dans ROLES_EN_PLUS
    si n >= r[2] et longueur(roles) < n alors ajouter(roles, r[1])
  fin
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

// les amoureux gagnent s'ils sont les deux derniers en vie (et pas du même camp : sinon leur camp gagne normalement)
fonction amoureux_gagnent(survivants, couple)
  si longueur(couple) != 2 ou longueur(survivants) != 2 alors retour faux
  si couple[1] pas dans survivants ou couple[2] pas dans survivants alors retour faux
  retour (couple[1].role = LOUP) != (couple[2].role = LOUP)
fin

// les voisins de siège d'un joueur parmi les vivants (le cercle se referme)
fonction voisins(j, cercle)
  local i = position(cercle, j)
  local n = longueur(cercle)
  si i = 0 ou n < 2 alors retour []
  local g = cercle[(i - 2 + n) % n + 1]
  local d = cercle[i % n + 1]
  si g = d alors retour [g]
  retour [g, d]
fin

// le flaireur sent-il un loup chez j ou ses voisins ?
fonction flair(j, cercle)
  si j.role = LOUP alors retour vrai
  pour chaque v dans voisins(j, cercle)
    si v.role = LOUP alors retour vrai
  fin
  retour faux
fin

fonction info(r, liste)
  local i = position(ROLES, r)
  si i = 0 alors i = longueur(ROLES)
  retour liste[i]
fin

fonction nom_court(r)
  retour info(r, R_NOMS)
fin

fonction emoji_role(r)
  retour info(r, R_EMOJIS)
fin

fonction couleur_role(r)
  retour info(r, R_COULEURS)
fin

fonction explication(r)
  retour info(r, R_TEXTES)
fin

fonction nom_role(r)
  retour emoji_role(r) + " " + majuscules(nom_court(r))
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
  si OBSCURITE alors
    obscurite NOIR, "#050816"
    si feu != rien alors lumiere feu, 5, "#ff9a3c"
    pour chaque p dans vivants
      lumiere p, 1.6, "#cfe0ff"
    fin
  sinon
    voile "#060a28", 0.7, 3
  fin
  banniere "🌙 LA NUIT TOMBE…", 3, "#b8c7ff"
  jouer_son("hurlement", 90)
  // pas de musique de nuit : celle du jour continue
  si existe_media("son:lg_nuit") alors jouer_musique("nuit", 35)
fin

fonction lever_le_jour()
  voile rien, 3
  eteindre()
  banniere "☀️ LE JOUR SE LÈVE", 3, "#ffe27a"
  jouer_son("cloche", 80)
  // pas de musique de jour : celle de la nuit continue (au lieu de couper le son)
  si existe_media("son:lg_jour") alors jouer_musique("jour", 30)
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
  hud "🐺 LOUP-GAROU   ·   !lg pour jouer   ·   {longueur(inscrits)} inscrit(s), {MIN_JOUEURS} minimum   ·   !start pour lancer   ·   !roles · !top"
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
  dernier_protege = rien
  amoureux = []
  ancien_coriace = vrai
  flair_actif = vrai
  accuse = rien
  vivants = melanger(inscrits)
  local roles = melanger(distribuer(longueur(vivants)))
  pour i de 1 a longueur(vivants)
    local p = vivants[i]
    p.role = roles[i]
    p.en_vie = vrai
    p.siege = i
    p.vote_perdu = faux
    p.amoureux = rien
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
  annoncer "🐺 La partie commence avec {longueur(vivants)} joueurs, dont {longueur(loups)} loup(s) ! En jeu : {liste_roles(roles)}. (!role pour revoir ta carte)"
  si longueur(vivants) = 1 alors annoncer "🧪 Partie d'essai en solo : les nuits et les jours s'enchaînent sans fin. !reset pour arrêter."
  attendre 6
  fermer("role")
  tant que phase != "fini" et phase != "lobby"
    nuit()
    si phase = "fini" ou phase = "lobby" alors sortir
    jour()
  fin
fin

// « 🐺 ×2, 🔮, 🧪 … » : les rôles en jeu, sans dire qui les a
fonction liste_roles(roles)
  local t = ""
  pour chaque r dans ROLES
    local n = 0
    pour chaque x dans roles
      si x = r alors n += 1
    fin
    si n > 0 alors
      si t != "" alors t = t + ", "
      t = t + emoji_role(r) + " " + nom_court(r)
      si n > 1 alors t = t + " ×{n}"
    fin
  fin
  retour t
fin

// attend jusqu'à l'heure « fin » (ou que la condition soit remplie), en mettant le bandeau à jour
fonction patienter(fin_t, titre, condition)
  tant que maintenant() < fin_t et phase != "lobby"
    si condition = "nuit" et nuit_finie() alors sortir
    si condition = "sorciere" et SORCIERE dans fait alors sortir
    si condition = "cupidon" et CUPIDON dans fait alors sortir
    si condition = "vote" et longueur(votes_jour) >= nb_votants() alors sortir
    si condition = "debat" et maintenant() >= debat_fin alors sortir
    si condition = "chasseur" et tir_chasseur != rien alors sortir
    local extra = ""
    si condition = "vote" alors extra = "   ·   {longueur(votes_jour)}/{nb_votants()} votes"
    hud "{titre}   ·   {plancher(fin_t - maintenant())} s   ·   {longueur(vivants)} vivants{extra}"
    attendre 1
  fin
fin

fonction nb_votants()
  local n = 0
  pour chaque p dans vivants
    si non p.vote_perdu alors n += 1
  fin
  retour n
fin

// tous les rôles de la nuit ont-ils joué ?
fonction nuit_finie()
  pour chaque r dans [VOYANTE, PROTECTEUR, ACCUSATEUR]
    si role_vivant(r) != rien et r pas dans fait alors retour faux
  fin
  si role_vivant(FLAIREUR) != rien et flair_actif et FLAIREUR pas dans fait alors retour faux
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

// la carte de rôle (retournée la première fois) ; un loup voit aussi sa meute, un amoureux son amour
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
  si p.amoureux != rien alors
    ajouter(items, ligne("💘 Tu es amoureux de :", "petit", "#ff9bc8"))
    ajouter(items, avatar(p.amoureux, p.amoureux.nom))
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

// la première nuit, Cupidon choisit deux amoureux (un portrait, puis un autre)
fonction nuit_cupidon()
  local c = role_vivant(CUPIDON)
  si c = rien ou numero != 1 alors retour rien
  c.couple = []
  choisir_cible(c, "cupidon", "💘 Choisis deux amoureux", vivants + [], "Personne", CUPIDON_T, "Clique sur deux portraits (toi compris si tu veux).")
  annoncer "💘 Cupidon décoche ses flèches…"
  patienter(maintenant() + CUPIDON_T, "🌙 Nuit 1 : Cupidon vise", "cupidon")
  panneau c, "cupidon", rien
  si longueur(c.couple) = 2 alors lier(c.couple[1], c.couple[2])
fin

fonction lier(a, b)
  amoureux = [a, b]
  a.amoureux = b
  b.amoureux = a
  pour chaque p dans [a, b]
    si p.present alors
      panneau p, "amour", "💘 Tu es amoureux !", [ligne("Cupidon t'a lié à :", "normal"), avatar(p.amoureux, p.amoureux.nom), ligne("Si l'un de vous meurt, l'autre meurt de chagrin. Si vous êtes les deux derniers, vous gagnez ensemble.", "petit", "#ffc6dd"), bouton("Compris")], "retourner"
      dire p, "💘 Tu es amoureux de {p.amoureux.nom} ({nom_role(p.amoureux.role)})."
    fin
  fin
fin

fonction nuit()
  numero += 1
  phase = "nuit"
  ambiance(vrai)
  votes_loups = []
  fait = []
  sauve = faux
  empoisonne = rien
  protege = rien
  accuse = rien
  tomber_la_nuit()
  annoncer "🌙 Nuit {numero} : le village s'endort… Ceux qui ont un pouvoir reçoivent un panneau."
  nuit_cupidon()
  si phase = "lobby" alors retour rien
  pour chaque p dans vivants
    si p.role = LOUP alors
      local proies = []
      pour chaque q dans vivants
        si q.role != LOUP alors ajouter(proies, q)
      fin
      choisir_cible(p, "loup", "🐺 Qui dévorer cette nuit ?", proies, "Personne", NUIT, "Mettez-vous d'accord avec la meute (les loups voient vos choix).")
    sinon si p.role = VOYANTE alors
      choisir_cible(p, "voyante", "🔮 Quel joueur veux-tu sonder ?", sauf(vivants, p), "Personne", NUIT, "Tu découvriras sa carte.")
    sinon si p.role = PROTECTEUR alors
      local choix_p = vivants + []
      si dernier_protege != rien alors retirer(choix_p, dernier_protege)
      choisir_cible(p, "protecteur", "🛡 Qui protéger cette nuit ?", choix_p, "Personne", NUIT, "Les loups ne pourront pas le tuer (pas deux fois de suite le même).")
    sinon si p.role = FLAIREUR et flair_actif alors
      choisir_cible(p, "flaireur", "🦊 Qui flairer ?", sauf(vivants, p), "Personne", NUIT, "Tu sauras s'il y a un loup parmi lui et ses deux voisins de siège.")
    sinon si p.role = ACCUSATEUR alors
      choisir_cible(p, "accusateur", "🐦 Qui accuser ?", sauf(vivants, p), "Personne", NUIT, "Il commencera le vote de demain avec 2 voix contre lui.")
    fin
  fin
  patienter(maintenant() + NUIT, "🌙 Nuit {numero} : le village dort", "nuit")
  pour chaque id dans ["loup", "voyante", "protecteur", "flaireur", "accusateur"]
    fermer(id)
  fin
  si phase = "lobby" alors retour rien
  dernier_protege = protege
  local victime = majorite(votes_loups)
  si victime != rien et victime = protege alors victime = rien   // le protecteur l'a sauvé (sans que personne le sache)
  si victime != rien et victime.role = ANCIEN et ancien_coriace alors
    ancien_coriace = faux
    dire victime, "🧓 Les loups t'ont attaqué cette nuit… mais tu as tenu bon ! La prochaine fois, tu n'y survivras pas."
    victime = rien
  fin
  // la sorcière
  local s = role_vivant(SORCIERE)
  si s != rien et (potion_vie ou potion_mort) alors
    local items = []
    s.actions = []
    si victime != rien alors
      ajouter(items, ligne("Les loups ont attaqué :", "normal"))
      ajouter(items, avatar(victime, victime.nom))
    sinon
      ajouter(items, ligne("Personne ne va mourir sous les crocs des loups cette nuit.", "normal"))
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

// le jour (ou à la fin) : plus d'obscurité ni de halos
fonction eteindre()
  obscurite rien
  si feu != rien alors lumiere feu, rien
  pour chaque p dans inscrits
    lumiere p, rien
  fin
fin

fonction sauf(l, j)
  local r = l + []
  retirer(r, j)
  retour r
fin

fonction jour()
  si phase != "jour" alors retour rien
  debat_fin = maintenant() + DEBAT
  annoncer "☀️ Débat ! Vous avez {DEBAT} secondes pour trouver les loups. Survivants : {liste_noms(vivants)}."
  si accuse != rien et accuse dans vivants alors
    annoncer "🐦 Un message anonyme accuse {accuse.nom} : il commence le vote avec 2 voix contre lui."
    etiquette accuse, "🐦 accusé", "#c0c8d0"
  fin
  patienter(debat_fin, "☀️ Jour {numero} : débat", "debat")
  si phase = "lobby" alors retour rien
  phase = "vote"
  votes_jour = []
  pour chaque p dans vivants
    si non p.vote_perdu alors
      choisir_cible(p, "vote", "🗳 Qui éliminer ?", sauf(vivants, p), "Ne pas voter", VOTE, "Clique sur un portrait (tu peux changer d'avis jusqu'à la fin).")
    fin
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
  si accuse != rien et accuse dans vivants alors
    ajouter(votes_reels, ["accusation 1", accuse.nom])
    ajouter(votes_reels, ["accusation 2", accuse.nom])
    etiquette accuse, rien
  fin
  annoncer "🗳 Résultat : {decompte(votes_reels)}."
  local nom = majorite(votes_reels)
  si nom = rien alors
    annoncer "Égalité ou aucun vote : personne n'est éliminé aujourd'hui."
  sinon
    local elu = joueur_vivant(nom)
    si elu != rien et elu.role = IDIOT et non elu.vote_perdu alors
      elu.vote_perdu = vrai
      annoncer "🤪 {elu.nom} était l'idiot du village ! Le village le gracie… mais il ne votera plus."
      etiquette elu, "🤪", "#f1c40f"
    sinon
      tuer(elu, "éliminé(e) par le village")
    fin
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
  lumiere j, rien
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
  // l'amoureux meurt de chagrin
  si j.amoureux != rien et j.amoureux dans vivants alors
    annoncer "💔 {j.amoureux.nom} ne survit pas à la mort de son amour…"
    tuer(j.amoureux, "mort(e) de chagrin")
  fin
fin

fonction verifier_fin()
  si phase = "lobby" ou phase = "fini" alors retour rien
  si longueur(inscrits) < 2 alors retour rien      // seul pour essayer : la partie continue (!reset pour arrêter)
  local roles = []
  pour chaque p dans vivants
    ajouter(roles, p.role)
  fin
  local v = vainqueur(roles)
  si amoureux_gagnent(vivants, amoureux) alors v = "amoureux"
  si v = rien alors retour rien
  phase = "fini"
  voile rien, 2
  eteindre()
  jouer_musique("", 0)
  local titre = "🐺 LES LOUPS GAGNENT"
  si v = "village" alors titre = "🎉 LE VILLAGE GAGNE"
  si v = "amoureux" alors titre = "💘 LES AMOUREUX GAGNENT"
  banniere titre, 4
  si v = "village" alors
    annoncer "🎉 Tous les loups sont morts : LE VILLAGE GAGNE !"
  sinon si v = "amoureux" alors
    annoncer "💘 {amoureux[1].nom} et {amoureux[2].nom} sont les derniers : L'AMOUR GAGNE !"
  sinon
    annoncer "🐺 Les loups sont aussi nombreux que les villageois : LES LOUPS GAGNENT !"
  fin
  noter_resultats(v)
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
  hud "🐺 LOUP-GAROU   ·   victoire : {v}   ·   !lg pour la prochaine partie   ·   !top"
  attendre 10
  revenir_au_lobby()
fin

// ============================== les résultats (sauvés) ==============================
// le camp gagnant du joueur p : vrai s'il a gagné
fonction a_gagne(p, v)
  si v = "amoureux" alors retour p dans amoureux
  si v = "loups" alors retour p.role = LOUP
  retour p.role != LOUP
fin

fonction noter_resultats(v)
  pour chaque p dans inscrits
    sauver(p, "parties", charger(p, "parties", 0) + 1)
    si a_gagne(p, v) alors
      sauver(p, "victoires", charger(p, "victoires", 0) + 1)
      si p.role = LOUP alors sauver(p, "victoires_loup", charger(p, "victoires_loup", 0) + 1)
    fin
  fin
fin

fonction montrer_top(j)
  local t = classement("victoires", 10)
  si longueur(t) = 0 alors
    dire j, "🏆 Personne n'a encore gagné de partie."
    retour rien
  fin
  local s = "🏆 Les meilleurs :"
  local r = 1
  pour chaque l dans t
    s = s + "  {r}. {l[1]} ({l[2]})"
    r += 1
  fin
  dire j, s
fin

fonction revenir_au_lobby()
  voile rien, 1
  eteindre()
  jouer_musique("", 0)
  pour chaque id dans ["role", "loup", "voyante", "vision", "sorciere", "poison", "vote", "chasseur", "cupidon", "amour", "protecteur", "flaireur", "flair", "accusateur"]
    fermer(id)
  fin
  pour chaque p dans inscrits
    etiquette p, rien
    p.siege = 0
    p.amoureux = rien
    p.vote_perdu = faux
    si VILLAGE et p.present alors tp p, HALL
  fin
  phase = "lobby"
  inscrits = []
  vivants = []
  amoureux = []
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
  si phase != "nuit" ou moi.role != VOYANTE ou VOYANTE dans fait ou choix < 1 alors stop
  ajouter(fait, VOYANTE)
  panneau moi, "voyante", rien
  local cibles = moi.cibles
  si choix > longueur(cibles) alors stop
  local c = cibles[choix]
  panneau moi, "vision", "🔮 Ta vision", [ligne("{c.nom} est…", "grand"), carte_role(c.role), bouton("Fermer")], "retourner"
  dire "🔮 {c.nom} est : {nom_role(c.role)}."
fin

quand choisit "protecteur"
  si phase != "nuit" ou moi.role != PROTECTEUR ou PROTECTEUR dans fait ou choix < 1 alors stop
  ajouter(fait, PROTECTEUR)
  panneau moi, "protecteur", rien
  local cibles = moi.cibles
  si choix > longueur(cibles) alors stop
  protege = cibles[choix]
  dire "🛡 Tu protèges {protege.nom} cette nuit."
fin

quand choisit "flaireur"
  si phase != "nuit" ou moi.role != FLAIREUR ou FLAIREUR dans fait ou choix < 1 alors stop
  ajouter(fait, FLAIREUR)
  panneau moi, "flaireur", rien
  local cibles = moi.cibles
  si choix > longueur(cibles) alors stop
  local c = cibles[choix]
  local autour = liste_noms([c] + voisins(c, vivants))
  si flair(c, vivants) alors
    panneau moi, "flair", "🦊 Ton flair", [ligne("Ça sent le loup !", "grand", "#ff9b9b"), ligne("Il y a au moins un loup parmi : {autour}.", "normal"), bouton("Fermer")]
  sinon
    flair_actif = faux
    panneau moi, "flair", "🦊 Ton flair", [ligne("Rien…", "grand"), ligne("Aucun loup parmi : {autour}. Tu perds ton flair.", "normal"), bouton("Fermer")]
  fin
fin

quand choisit "accusateur"
  si phase != "nuit" ou moi.role != ACCUSATEUR ou ACCUSATEUR dans fait ou choix < 1 alors stop
  ajouter(fait, ACCUSATEUR)
  panneau moi, "accusateur", rien
  local cibles = moi.cibles
  si choix > longueur(cibles) alors stop
  accuse = cibles[choix]
  dire "🐦 Demain, {accuse.nom} commencera le vote avec 2 voix contre lui."
fin

quand choisit "cupidon"
  si phase != "nuit" ou moi.role != CUPIDON ou CUPIDON dans fait ou choix < 1 alors stop
  local cibles = moi.cibles
  si choix > longueur(cibles) alors
    ajouter(fait, CUPIDON)
    panneau moi, "cupidon", rien
    stop
  fin
  local c = cibles[choix]
  si c dans moi.couple alors stop
  ajouter(moi.couple, c)
  si longueur(moi.couple) = 1 alors
    dire "💘 Premier amoureux : {c.nom}. Choisis le second."
  sinon
    dire "💘 {moi.couple[1].nom} et {moi.couple[2].nom} sont désormais amoureux."
    ajouter(fait, CUPIDON)
  fin
fin

quand choisit "sorciere"
  si moi.role != SORCIERE ou SORCIERE dans fait ou choix < 1 ou choix > longueur(moi.actions) alors stop
  local action = moi.actions[choix]
  si action = "sauver" et potion_vie alors
    sauve = vrai
    potion_vie = faux
    dire "🧪 Tu as sauvé la victime."
    ajouter(fait, SORCIERE)
  sinon si action = "poison" et potion_mort alors
    choisir_cible(moi, "poison", "☠ Qui empoisonner ?", sauf(vivants, moi), "Personne", 0, "")
  sinon
    ajouter(fait, SORCIERE)
  fin
fin

quand choisit "poison"
  si moi.role != SORCIERE ou SORCIERE dans fait ou choix < 1 alors stop
  ajouter(fait, SORCIERE)
  panneau moi, "poison", rien
  local cibles = moi.cibles
  si choix > longueur(cibles) ou non potion_mort alors stop
  empoisonne = cibles[choix]
  potion_mort = faux
  dire "☠ Tu as empoisonné {empoisonne.nom}."
fin

quand choisit "vote"
  si phase != "vote" ou moi pas dans vivants ou moi.vote_perdu ou choix < 1 alors stop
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
  dire "🐺 Loup-garou ! Tape !lg pour t'inscrire à la prochaine partie (!roles pour les rôles)."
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
  sinon si m = "!roles" alors
    local cartes = []
    pour chaque r dans ROLES
      ajouter(cartes, carte_role(r))
    fin
    panneau moi, "roles", "Les rôles du village", [rangee(cartes), bouton("Fermer")], "large"
  sinon si m = "!stats" alors
    local p = charger(moi, "parties", 0)
    local v = charger(moi, "victoires", 0)
    local vl = charger(moi, "victoires_loup", 0)
    dire "📊 {moi.nom} : {p} partie(s), {v} victoire(s), dont {vl} en loup."
  sinon si m = "!top" alors
    montrer_top(moi)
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
  pour chaque n dans [1, 4, 5, 6, 7, 8, 10, 12, 18]
    local r = distribuer(n)
    local loups = 0
    pour chaque x dans r
      si x = LOUP alors loups += 1
    fin
    verifier longueur(r) = n, "{n} joueurs : {n} rôles"
    verifier VOYANTE dans r, "{n} joueurs : une voyante"
    si n = 1 alors verifier r = [VOYANTE], "seul : la voyante, pour essayer"
    si n = 4 alors verifier loups = 1 et SORCIERE pas dans r et PROTECTEUR pas dans r, "4 joueurs : 1 loup, ni sorcière ni protecteur"
    si n = 5 alors verifier PROTECTEUR dans r, "5 joueurs : un protecteur"
    si n = 7 alors verifier loups = 2 et SORCIERE dans r et CHASSEUR dans r, "7 joueurs : 2 loups, sorcière et chasseur"
    si n = 8 alors verifier CUPIDON dans r, "8 joueurs : Cupidon"
    si n = 10 alors verifier loups = 3 et IDIOT dans r et ANCIEN dans r, "10 joueurs : 3 loups, l'ancien et l'idiot"
    si n = 12 alors verifier FLAIREUR dans r et ACCUSATEUR dans r, "12 joueurs : tous les rôles"
  fin
fin

test "chaque rôle a son nom, son emoji, sa couleur et son texte"
  verifier longueur(R_NOMS) = longueur(ROLES) et longueur(R_EMOJIS) = longueur(ROLES), "listes complètes (noms, emoji)"
  verifier longueur(R_COULEURS) = longueur(ROLES) et longueur(R_TEXTES) = longueur(ROLES), "listes complètes (couleurs, textes)"
  verifier nom_court(IDIOT) = "Idiot du village" et emoji_role(CUPIDON) = "💘", "les infos d'un rôle"
  verifier nom_role(LOUP) = "🐺 LOUP-GAROU", "le nom en majuscules"
fin

test "la majorité des votes"
  verifier majorite([["a", "x"], ["b", "x"], ["c", "y"]]) = "x", "2 voix contre 1"
  verifier majorite([["a", "x"], ["b", "y"]]) = rien, "égalité : personne"
  verifier majorite([]) = rien, "aucun vote : personne"
  verifier majorite([["a", "x"], ["b", "x"], ["c", "x"]]) = "x", "tout le monde vote pareil : éliminé"
  verifier decompte([]) = "aucun vote", "décompte vide"
  verifier majorite([["a", "y"], ["b", "x"], ["c", "x"], ["d", "y"], ["e", "x"]]) = "x", "3 voix contre 2"
  verifier decompte([["a", "x"], ["b", "x"], ["c", "y"]]) = "x : 2 voix, y : 1 voix", "le décompte"
  verifier majorite([["a", "y"], ["accusation 1", "x"], ["accusation 2", "x"]]) = "x", "les 2 voix de l'accusateur comptent"
fin

test "qui gagne"
  verifier vainqueur([VILLAGEOIS, VOYANTE]) = "village", "plus de loups : le village gagne"
  verifier vainqueur([LOUP, VILLAGEOIS]) = "loups", "1 loup contre 1 : les loups gagnent"
  verifier vainqueur([LOUP, LOUP, VILLAGEOIS, CHASSEUR]) = "loups", "2 contre 2 : les loups gagnent"
  verifier vainqueur([LOUP, VILLAGEOIS, VOYANTE]) = rien, "1 contre 2 : la partie continue"
fin

test "les amoureux"
  local a = creer_bot("A", "hd-180-1", case(1, 1))
  local b = creer_bot("B", "hd-180-1", case(1, 2))
  local c = creer_bot("C", "hd-180-1", case(1, 3))
  a.role = LOUP
  b.role = VILLAGEOIS
  c.role = VILLAGEOIS
  verifier amoureux_gagnent([a, b], [a, b]), "un loup et un villageois derniers : les amoureux gagnent"
  verifier non amoureux_gagnent([a, b, c], [a, b]), "il reste quelqu'un d'autre : pas encore"
  verifier non amoureux_gagnent([b, c], [b, c]), "deux villageois : c'est le village qui gagne"
fin

test "le flaireur et les voisins de siège"
  local a = creer_bot("A", "hd-180-1", case(1, 1))
  local b = creer_bot("B", "hd-180-1", case(1, 2))
  local c = creer_bot("C", "hd-180-1", case(1, 3))
  local d = creer_bot("D", "hd-180-1", case(1, 4))
  a.role = LOUP
  b.role = VILLAGEOIS
  c.role = VILLAGEOIS
  d.role = VILLAGEOIS
  local cercle = [a, b, c, d]
  verifier voisins(b, cercle) = [a, c], "les voisins de B : A et C"
  verifier voisins(a, cercle) = [d, b], "le cercle se referme : les voisins de A sont D et B"
  verifier flair(b, cercle), "B est à côté du loup"
  verifier non flair(c, cercle), "C, B et D : pas de loup"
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
  moi.amoureux = rien
  pour chaque r dans ROLES
    moi.role = r
    montrer_role(moi, vrai)
  fin
  choisir_cible(moi, "vote", "🗳 Qui éliminer ?", [moi], "Ne pas voter", 30, "Clique sur un portrait")
  verifier moi.cibles = [moi], "les cibles sont gardées pour le choix"
  reveler(moi, "dévoré(e) cette nuit")
  fermer("vote")
  tomber_la_nuit()
  lever_le_jour()
  OBSCURITE = faux
  tomber_la_nuit()
  lever_le_jour()
  OBSCURITE = vrai
  verifier image_role(LOUP) = "🐺" ou image_role(LOUP) = "img:lg_loup", "image ou emoji du loup"
  verifier liste_roles([LOUP, LOUP, VOYANTE]) = "🐺 Loup-garou ×2, 🔮 Voyante", "les rôles en jeu"
fin

test "les résultats sont sauvés"
  inscrits = [moi]
  moi.role = LOUP
  amoureux = []
  noter_resultats("loups")
  verifier charger(moi, "parties", 0) = 1 et charger(moi, "victoires", 0) = 1 et charger(moi, "victoires_loup", 0) = 1, "une victoire de loup"
  noter_resultats("village")
  verifier charger(moi, "parties", 0) = 2 et charger(moi, "victoires", 0) = 1, "une défaite : pas de victoire en plus"
fin
