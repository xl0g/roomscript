// ============================== SALON DES COSTUMES (RoomScript 0.3.1) ==============================
// Joue avec les looks : un clone qui te suit, ta statue, porter la tenue d'un autre joueur, des costumes tout prêts.
// Marche dans n'importe quelle room. Les costumes ne touchent pas au compte : ils durent le temps de la visite
// (en sortant de la room, ou quand le script s'arrête, chacun retrouve son vrai look).
//
//   !clone            → un clone de toi qui te suit (re-taper pour l'enlever)
//   !statue           → ta statue, posée là où tu es (10 statues au plus dans la room)
//   !echange Pseudo   → tu portes la tenue de ce joueur
//   !zombie · !fantome · !chevalier → un costume tout prêt
//   !normal           → ton vrai look

MAX_STATUES = 10
COSTUMES = {zombie: "hd-180-1361.ch-215-1218.lg-275-110.sh-290-110.hr-115-1045",
            fantome: "hd-180-1370.ch-215-1408.lg-275-1408.sh-290-1408.hr-115-1408",
            chevalier: "hd-180-1.ch-215-1320.lg-275-1320.sh-290-110.hr-115-110"}

clones = {}                    // id du joueur → son clone
statues = []

// le texte à partir du n-ième caractère
fonction apres(t, n)
  local r = ""
  pour k de n a longueur(t)
    r = r + t[k]
  fin
  retour r
fin

// là où est le joueur (pendant les tests, il n'a pas de case : le coin de la room)
fonction ou_est(j)
  si j.case = rien alors retour case(1, 1)
  retour j.case
fin

// ---------- clone ----------
fonction basculer_clone(j)
  local c = clones[j.id]
  si c != rien alors
    supprimer c
    clones[j.id] = rien
    dire j, "Ton clone est parti."
    retour rien
  fin
  clones[j.id] = creer_bot(j.nom + " (clone)", j.look, ou_est(j))
  etiquette clones[j.id], "👥", "#9ecbff"
  dire j, "👥 Voici ton clone : il te suit partout. (!clone pour le renvoyer)"
fin

// ---------- statue ----------
fonction poser_statue(j)
  si longueur(statues) >= MAX_STATUES alors
    local vieille = defiler(statues)
    supprimer vieille
  fin
  local s = creer_bot("Statue de " + j.nom, j.look, ou_est(j))
  etiquette s, "🗿", "#dddddd"
  ajouter(statues, s)
  annoncer "🗿 {j.nom} laisse sa statue dans la room !"
fin

// ---------- costumes ----------
fonction porter(j, nom)
  local look = COSTUMES[nom]
  si look = rien alors retour rien
  costume j, look
  dire j, "🎭 Costume « {nom} » ! (!normal pour retrouver ton look)"
fin

fonction echanger(j, pseudo)
  local autre = joueur(pseudo)
  si autre = rien ou non autre.present alors
    dire j, "Personne ne s'appelle « {pseudo} » dans la room."
    retour rien
  fin
  costume j, autre.look
  dire j, "🎭 Tu portes la tenue de {autre.nom} !"
  si autre != j alors dire autre, "🎭 {j.nom} porte ta tenue !"
fin

// ---------- événements ----------
au demarrage
  hud "🎭 SALON DES COSTUMES   ·   !clone   !statue   !echange Pseudo   !zombie   !fantome   !chevalier   !normal"
  // les clones suivent leur joueur
  tant que vrai
    pour chaque j dans joueurs
      local c = clones[j.id]
      si c != rien et j.case != rien et distance(c, j) > 1 alors marcher c, j.case
    fin
    attendre 0.6
  fin
fin

quand sort
  si clones[moi.id] != rien alors supprimer clones[moi.id]
  clones[moi.id] = rien
fin

quand dit
  local m = minuscules(message)
  si m = "!clone" alors basculer_clone(moi)
  si m = "!statue" alors poser_statue(moi)
  si m = "!normal" alors
    costume moi, rien
    dire "Tu as retrouvé ton vrai look."
  fin
  pour chaque nom dans cles(COSTUMES)
    si m = "!" + nom alors porter(moi, nom)
  fin
  si commence(m, "!echange ") alors echanger(moi, apres(message, 10))
fin

// ---------- tests ----------
test "les looks et les costumes"
  verifier moi.look != rien, "on lit le look d'un joueur"
  porter(moi, "zombie")
  verifier moi.costume = COSTUMES.zombie, "le costume zombie est porté"
  costume moi, rien
  verifier moi.costume = rien, "retour au vrai look"
  costume moi, moi.look
  verifier moi.costume = moi.look, "porter le look d'un joueur"
fin

test "clones et statues"
  basculer_clone(moi)
  verifier clones[moi.id] != rien, "un clone"
  basculer_clone(moi)
  verifier clones[moi.id] = rien, "re-taper l'enlève"
  repeter MAX_STATUES + 3 fois
    poser_statue(moi)
  fin
  verifier longueur(statues) = MAX_STATUES, "pas plus de {MAX_STATUES} statues"
fin

test "un pseudo après la commande"
  verifier apres("!echange Emma", 10) = "Emma", "le pseudo"
fin

test "erreur : un look piégé"
  costume moi, "hd-180-1\"><img>"
fin
