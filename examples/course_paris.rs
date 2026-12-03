// ============================ COURSE DE BOTS AVEC PARIS ============================
// 5 coureurs-bots sur 5 couloirs. Les joueurs parient avec des jetons, puis la course part.
// Le script construit la piste et les coureurs lui-même au lancement.
//
// Dans le chat :
//   !pari 3 20   → parier 20 jetons sur le coureur n°3 (sans montant : 10 jetons)
//   !jetons      → ton solde (100 jetons au départ)
//   !paris       → les mises de la course en cours
//   !start       → fermer les paris et lancer la course       (organisateurs, voir ADMINS)
//   !reset       → annuler la course et rembourser les paris  (organisateurs)
//
// Le gagnant rapporte toute la cagnotte, partagée entre ceux qui ont misé dessus (au prorata de leur mise).
// Si personne n'a misé sur le gagnant, la cagnotte est reportée à la course suivante.

// ---------- Réglages ----------
ADMINS = ["DarkZone"]          // qui peut faire !start et !reset ; [] = tout le monde
X_DEPART = 12                  // la piste : x 12 → 31, couloirs en y 4 → 8
LONGUEUR = 20
Y_COULOIRS = [4, 5, 6, 7, 8]
JETONS_DEPART = 100
MISE_DEFAUT = 10
PAUSE_ENTRE_COURSES = 10       // secondes entre la fin d'une course et la réouverture des paris

NOMS_C = ["Éclair", "Tornade", "Biscotte", "Fusée", "Mamie Jo"]
LOOKS_C = ["hd-180-1.ch-215-110.lg-275-110.sh-290-110.hr-115-110",
           "hd-180-1.ch-215-1408.lg-275-110.sh-290-110.hr-115-1045",
           "hd-180-1.ch-215-1218.lg-275-1408.sh-290-110.hr-115-1407",
           "hd-180-1.ch-215-1198.lg-275-1218.sh-290-110.hr-115-1060",
           "hd-180-1.ch-215-1205.lg-275-1198.sh-290-110.hr-115-1045"]
COULEURS_C = [4, 11, 8, 13, 14]        // couleur de la dalle de départ de chaque couloir (dalles Banzai)
C_PISTE = 1                             // gris
C_DAMIER = [0, 13]                      // ligne d'arrivée : noir / jaune
C_SPRINT = 10                           // la dalle flashe en cyan sous un coureur qui sprinte

// ---------- État ----------
piste = []          // les dalles, rangée par rangée (un couloir par rangée)
coureurs = []       // les 5 bots
pos = []            // la position de chaque coureur sur la piste (0 = départ, LONGUEUR - 1 = arrivée)
etourdi = []        // tours restants à rester au sol après une chute
arrives = []        // les numéros des coureurs dans l'ordre d'arrivée
paris = []          // [joueur, numéro du coureur, mise]
report = 0          // cagnotte reportée d'une course sans gagnant
phase = "paris"     // paris → course → fini → paris…
flashs = []
courses_jouees = 0

// ============================== la piste ==============================
fonction dalle(couloir, p)
  retour piste[(couloir - 1) * LONGUEUR + p + 1]
fin

fonction construire()
  piste = remplir(zone(X_DEPART, Y_COULOIRS[1], X_DEPART + LONGUEUR - 1, Y_COULOIRS[5]), "bb_patch1", C_PISTE)
  pour c de 1 a 5
    etat dalle(c, 0), COULEURS_C[c]
    etat dalle(c, LONGUEUR - 1), C_DAMIER[c % 2 + 1]
  fin
fin

fonction case_de(c, p)
  retour case(X_DEPART + p, Y_COULOIRS[c])
fin

fonction placer_coureurs()
  pour chaque z dans bots()
    supprimer z
  fin
  coureurs = []
  pos = []
  etourdi = []
  arrives = []
  pour c de 1 a 5
    local z = creer_bot(NOMS_C[c], LOOKS_C[c], case_de(c, 0))
    ajouter(coureurs, z)
    ajouter(pos, 0)
    ajouter(etourdi, 0)
    etiquette z, "{c} {NOMS_C[c]}", "#ffffff"
  fin
fin

// ============================== les jetons et les paris ==============================
fonction solde(j)
  si j.jetons = rien alors j.jetons = JETONS_DEPART
  retour j.jetons
fin

fonction cagnotte()
  local total = report
  pour chaque p dans paris
    total += p[3]
  fin
  retour total
fin

// découpe un texte en mots (séparés par des espaces)
fonction mots(t)
  local out = []
  local m = ""
  pour k de 1 a longueur(t)
    si t[k] = " " alors
      si m != "" alors ajouter(out, m)
      m = ""
    sinon
      m = m + t[k]
    fin
  fin
  si m != "" alors ajouter(out, m)
  retour out
fin

// « !pari 3 20 » : renvoie le message à dire au joueur
fonction parier(j, texte)
  si phase != "paris" alors retour "Les paris sont fermés : attends la prochaine course."
  local m = mots(texte)
  si longueur(m) < 2 alors retour "Écris !pari suivi du numéro du coureur (1 à 5) et de ta mise, par ex. !pari 3 20"
  local n = nombre(m[2])
  si n = rien ou n < 1 ou n > 5 ou n != plancher(n) alors retour "Le coureur doit être un numéro de 1 à 5."
  local mise = MISE_DEFAUT
  si longueur(m) >= 3 alors mise = nombre(m[3])
  si mise = rien ou mise < 1 ou mise != plancher(mise) alors retour "La mise doit être un nombre entier de jetons."
  local s = solde(j)
  si mise > s alors retour "Tu n'as que {s} jetons."
  j.jetons = s - mise
  ajouter(paris, [j, n, mise])
  retour "Pari enregistré : {mise} jetons sur {n} {NOMS_C[n]}. Il te reste {j.jetons} jetons."
fin

// ce que gagne chaque pari (même ordre que la liste) : la cagnotte partagée entre les paris sur le gagnant
fonction gains(liste, gagnant, pot)
  local sur_gagnant = 0
  pour chaque p dans liste
    si p[2] = gagnant alors sur_gagnant += p[3]
  fin
  local out = []
  pour chaque p dans liste
    si p[2] = gagnant et sur_gagnant > 0 alors
      ajouter(out, plancher(pot * p[3] / sur_gagnant))
    sinon
      ajouter(out, 0)
    fin
  fin
  retour out
fin

fonction rembourser()
  pour chaque p dans paris
    local j = p[1]
    j.jetons = solde(j) + p[3]
  fin
  paris = []
fin

fonction est_admin(j)
  si longueur(ADMINS) = 0 alors retour vrai
  retour j.nom dans ADMINS
fin

// ============================== la course ==============================
// un tour (chaque seconde) : chaque coureur avance de 0 à 2 cases, avec parfois un rebondissement
fonction avancer_tour()
  pour chaque f dans flashs
    etat f, C_PISTE
  fin
  flashs = []
  pour chaque c dans melanger(liste(5))
    si c pas dans arrives alors
      local pas = 0
      local z = coureurs[c]
      si etourdi[c] > 0 alors
        etourdi[c] -= 1
        si etourdi[c] = 0 alors etiquette z, "{c} {NOMS_C[c]}", "#ffffff"
      sinon
        etiquette z, "{c} {NOMS_C[c]}", "#ffffff"
        local r = hasard(1, 100)
        si r <= 6 alors
          etourdi[c] = 2
          etiquette z, "💫 {c} {NOMS_C[c]}", "#ff8a8a"
          annoncer "💫 {NOMS_C[c]} trébuche et tombe !"
        sinon si r <= 9 alors
          pas = 5
          etiquette z, "🚀 {c} {NOMS_C[c]}", "#ffe27a"
          annoncer "🚀 TURBO pour {NOMS_C[c]} !"
        sinon si r <= 18 alors
          pas = 3
          etiquette z, "💨 {c} {NOMS_C[c]}", "#9dff9d"
        sinon si r <= 35 alors
          pas = 0
        sinon si r <= 75 alors
          pas = 1
        sinon
          pas = 2
        fin
      fin
      si pas > 0 alors
        pos[c] = min(LONGUEUR - 1, pos[c] + pas)
        si pas >= 3 et pos[c] < LONGUEUR - 1 alors
          etat dalle(c, pos[c]), C_SPRINT
          ajouter(flashs, dalle(c, pos[c]))
        fin
        marcher z, case_de(c, pos[c])
      fin
      si pos[c] >= LONGUEUR - 1 alors ajouter(arrives, c)
    fin
  fin
fin

// les numéros des coureurs, du premier au dernier en ce moment
fonction ordre_actuel()
  local out = arrives + []
  local reste = []
  pour c de 1 a 5
    si c pas dans arrives alors ajouter(reste, c)
  fin
  tant que longueur(reste) > 0
    local meilleur = reste[1]
    pour chaque c dans reste
      si pos[c] > pos[meilleur] alors meilleur = c
    fin
    ajouter(out, meilleur)
    retirer(reste, meilleur)
  fin
  retour out
fin

fonction hud_course()
  local t = "🏇 "
  local rang = 1
  pour chaque c dans ordre_actuel()
    t = t + "{rang}. {NOMS_C[c]}   "
    rang += 1
  fin
  hud t + "·   cagnotte {cagnotte()} jetons"
fin

fonction hud_paris()
  local t = "🏇 PARIS OUVERTS   ·   !pari <1-5> <mise>   ·   cagnotte {cagnotte()} jetons ({longueur(paris)} paris)"
  si report > 0 alors t = t + "   ·   dont {report} reportés !"
  hud t
fin

fonction lancer_course(j)
  si phase != "paris" alors
    dire j, "Une course est déjà en cours."
    retour rien
  fin
  phase = "course"
  courses_jouees += 1
  annoncer "Les paris sont fermés ! Cagnotte : {cagnotte()} jetons. Les coureurs se mettent en place…"
  pour k de 1 a 3
    hud "🏇 Départ dans {4 - k}…"
    attendre 1
    si phase != "course" alors retour rien
  fin
  annoncer "🏁 PARTEZ !"
  tant que phase = "course" et longueur(arrives) < 5
    avancer_tour()
    hud_course()
    attendre 1
  fin
  si phase = "course" alors finir_course()
fin

fonction finir_course()
  phase = "fini"
  local g = arrives[1]
  annoncer "🏆 {NOMS_C[g]} gagne ! 2e {NOMS_C[arrives[2]]}, 3e {NOMS_C[arrives[3]]}."
  local pot = cagnotte()
  local gg = gains(paris, g, pot)
  local gagnants = 0
  pour i de 1 a longueur(paris)
    si gg[i] > 0 alors
      local j = paris[i][1]
      j.jetons = solde(j) + gg[i]
      gagnants += 1
      si j.present alors dire j, "Bravo ! Tu gagnes {gg[i]} jetons (tu en as {j.jetons})."
    fin
  fin
  si gagnants = 0 alors
    report = pot
    si pot > 0 alors annoncer "Personne n'avait parié sur {NOMS_C[g]} : la cagnotte de {pot} jetons est reportée !"
  sinon
    report = 0
    annoncer "{gagnants} parieur(s) se partagent {pot} jetons !"
  fin
  paris = []
  hud "🏆 {NOMS_C[g]} gagne !   ·   nouvelle course dans {PAUSE_ENTRE_COURSES} secondes"
  attendre PAUSE_ENTRE_COURSES
  si phase = "fini" alors nouvelle_manche()
fin

fonction nouvelle_manche()
  placer_coureurs()
  phase = "paris"
  hud_paris()
  annoncer "🏇 Les paris sont ouverts ! !pari <numéro> <mise>"
fin

fonction annuler(j)
  phase = "annule"
  rembourser()
  annoncer "Course annulée par {j.nom} : tous les paris sont remboursés."
  attendre 1.5
  nouvelle_manche()
fin

// ============================== démarrage et chat ==============================
au demarrage
  construire()
  nouvelle_manche()
fin

quand entre
  attendre 0.5
  dire "🏇 Course de bots ! Parie avec !pari <1-5> <mise>. Tu as {solde(moi)} jetons. (!jetons, !paris)"
fin

quand dit
  local m = minuscules(message)
  si commence(m, "!pari ") ou m = "!pari" alors
    dire parier(moi, m)
    si phase = "paris" alors hud_paris()
  sinon si m = "!jetons" alors
    dire "Tu as {solde(moi)} jetons."
  sinon si m = "!paris" alors
    si longueur(paris) = 0 alors
      dire "Aucun pari pour l'instant."
    sinon
      pour c de 1 a 5
        local total = 0
        pour chaque p dans paris
          si p[2] = c alors total += p[3]
        fin
        si total > 0 alors dire "{c} {NOMS_C[c]} : {total} jetons misés"
      fin
    fin
  sinon si m = "!start" alors
    si non est_admin(moi) alors
      dire "Seuls les organisateurs peuvent lancer la course."
      stop
    fin
    lancer_course(moi)
  sinon si m = "!reset" alors
    si non est_admin(moi) alors
      dire "Seuls les organisateurs peuvent annuler la course."
      stop
    fin
    annuler(moi)
  fin
fin

// ============================== tests ==============================
test "la piste se construit"
  construire()
  verifier longueur(piste) = 5 * LONGUEUR, "5 couloirs de {LONGUEUR} dalles"
  verifier dalle(1, 0).x = X_DEPART et dalle(1, 0).y = 4, "départ du couloir 1"
  verifier dalle(5, LONGUEUR - 1).x = X_DEPART + LONGUEUR - 1 et dalle(5, LONGUEUR - 1).y = 8, "arrivée du couloir 5"
fin

test "découper le chat"
  verifier texte(mots("!pari 3 20")) = texte(["!pari", "3", "20"]), "trois mots"
  verifier longueur(mots("  !pari   3  ")) = 2, "les espaces en trop sont ignorés"
fin

test "parier"
  phase = "paris"
  paris = []
  moi.jetons = 100
  parier(moi, "!pari 3 20")
  verifier moi.jetons = 80 et longueur(paris) = 1 et paris[1][2] = 3, "20 jetons sur le 3"
  parier(moi, "!pari 2")
  verifier moi.jetons = 70 et paris[2][3] = MISE_DEFAUT, "mise par défaut : 10"
  parier(moi, "!pari 9 5")
  parier(moi, "!pari 1 500")
  parier(moi, "!pari 1 -4")
  verifier longueur(paris) = 2 et moi.jetons = 70, "coureur 9, mise trop grosse ou négative : refusés"
  phase = "course"
  parier(moi, "!pari 1 5")
  verifier longueur(paris) = 2, "pas de pari pendant la course"
  phase = "paris"
  rembourser()
  verifier moi.jetons = 100 et longueur(paris) = 0, "remboursé"
fin

test "partager la cagnotte"
  local l = [["A", 3, 20], ["B", 3, 10], ["C", 1, 30]]
  local g = gains(l, 3, 60)
  verifier g[1] = 40 et g[2] = 20 et g[3] = 0, "60 jetons : 40 et 20 pour les parieurs du 3, rien pour le 1"
  local h = gains(l, 5, 60)
  verifier h[1] = 0 et h[2] = 0 et h[3] = 0, "personne sur le 5 : personne ne gagne"
  report = 15
  paris = [["A", 3, 20]]
  verifier cagnotte() = 35, "la cagnotte reportée s'ajoute"
  report = 0
  paris = []
fin

test "une course arrive au bout"
  construire()
  placer_coureurs()
  phase = "course"
  local tours = 0
  tant que longueur(arrives) < 5 et tours < 200
    avancer_tour()
    tours += 1
  fin
  verifier longueur(arrives) = 5, "les 5 coureurs arrivent"
  local tous = vrai
  pour c de 1 a 5
    si c pas dans arrives alors tous = faux
  fin
  verifier tous, "chacun une seule fois"
  verifier texte(ordre_actuel()) = texte(arrives), "le classement suit l'ordre d'arrivée"
  phase = "paris"
fin
