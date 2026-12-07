// ============================== CARTES AU SOL (mini exemple de sprites) ==============================
// !cartes : les cartes du loup-garou s'étalent en cercle autour de toi, sur le sol.
// Clique une carte : elle saute et te dit son rôle.  !melanger : elles changent de place.  !ranger : on les enlève.
// Les images viennent de la bibliothèque (img:lg_loup…) ; s'il en manque une, c'est un emoji.

ROLES = ["loup", "voyante", "sorciere", "chasseur", "protecteur", "cupidon", "villageois"]
NOMS = ["Loup-garou", "Voyante", "Sorcière", "Chasseur", "Protecteur", "Cupidon", "Villageois"]
EMOJIS = ["🐺", "🔮", "🧪", "🏹", "🛡", "💘", "🧑‍🌾"]
TAILLE = 1.3

cartes = []

fonction image_de(i)
  si existe_media("img:lg_" + ROLES[i]) alors retour "img:lg_" + ROLES[i]
  retour EMOJIS[i]
fin

// les cases d'un cercle de rayon 2 autour de c
fonction autour(c)
  retour [case(c.x + 2, c.y), case(c.x + 1, c.y + 2), case(c.x - 1, c.y + 2), case(c.x - 2, c.y), case(c.x - 1, c.y - 2), case(c.x + 1, c.y - 2), case(c.x + 2, c.y - 2)]
fin

fonction ranger()
  pour chaque s dans cartes
    supprimer s
  fin
  cartes = []
fin

fonction etaler(j)
  ranger()
  local centre = j.case
  si centre = rien alors centre = case(5, 5)
  local places = autour(centre)
  pour i de 1 a longueur(ROLES)
    local s = sprite(image_de(i), places[i], TAILLE)
    s.cliquable = vrai
    s.role = i
    ajouter(cartes, s)
  fin
fin

quand clique cartes
  local i = cible.role
  particules cible, "etoiles"
  son moi, "kit:ramasser"
  local ici = cible.case
  deplacer cible, case(ici.x, ici.y - 1), 0.2
  attendre 0.25
  deplacer cible, ici, 0.2
  dire "{EMOJIS[i]} {NOMS[i]}"
fin

quand dit
  local m = minuscules(message)
  si m = "!cartes" alors
    etaler(moi)
  sinon si m = "!melanger" alors
    local places = melanger(autour(moi.case))
    pour i de 1 a longueur(cartes)
      deplacer cartes[i], places[i], 0.6
    fin
  sinon si m = "!ranger" alors
    ranger()
  fin
fin

quand entre
  attendre 1
  dire "🃏 Tape !cartes pour étaler les cartes autour de toi (!melanger, !ranger)."
fin

test "les cartes s'étalent et se rangent"
  etaler(moi)
  verifier longueur(cartes) = 7, "7 cartes posées"
  verifier cartes[1].role = 1 et cartes[7].role = 7, "chaque carte connaît son rôle"
  ranger()
  verifier longueur(cartes) = 0, "rangées"
fin
