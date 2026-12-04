// RoomScript 0.3 : dictionnaires, sauvegarde, sprites, clic sur le sol
UNITES = {soldat: {pv: 10, atk: 3, image: "⚔"}, archer: {pv: 6, atk: 4, image: "🏹"}}
clics = []

quand clique case
  ajouter(clics, cible)
fin

fonction cout(type)
  si type = "soldat" alors retour {bois: 20, nourriture: 30}
  retour {bois: 40}
fin

test "les dictionnaires"
  local d = {pv: 10, "Nom": "Rex", 3: "trois"}
  verifier d.pv = 10 et d["nom"] = "Rex" et d.NOM = "Rex", "clés sans majuscules ni accents"
  verifier d["3"] = "trois", "clé nombre"
  d.pv -= 4
  d["atk"] = 2
  verifier d.pv = 6 et d.atk = 2 et longueur(d) = 4, "modifier et ajouter"
  verifier "atk" dans d et non ("vitesse" dans d), "dans"
  verifier d.vitesse = rien, "clé absente : rien"
  d.atk = rien
  verifier longueur(d) = 3 et cles(d) = ["pv", "Nom", "3"], "rien enlève la clé ; l'ordre et l'écriture sont gardés"
  local n = 0
  pour chaque k dans d
    n += 1
  fin
  verifier n = 3, "pour chaque parcourt les clés"
  local e = d + {pv: 1, mana: 5}
  verifier e.pv = 1 et e.mana = 5 et d.pv = 6, "+ fait un nouveau dictionnaire"
  local c = copie(UNITES.soldat)
  c.pv = 99
  verifier UNITES.soldat.pv = 10, "copie"
  verifier UNITES["archer"]["atk"] = 4, "dictionnaires imbriqués"
  verifier texte({a: 1, b: "x"}) = "\{a: 1, b: \"x\"\}", "texte d'un dictionnaire"
  retirer(d, "Nom")
  verifier non contient(d, "nom"), "retirer"
  verifier cout("soldat").bois = 20, "un dictionnaire renvoyé par une fonction"
fin

test "sauver et charger (en mémoire pendant les tests)"
  verifier charger(moi, "niveau", 1) = 1, "rien de gardé : la valeur par défaut"
  sauver(moi, "niveau", 4)
  sauver(moi, "inventaire", {epee: 1, potions: [1, 2]})
  sauver("record", 42.5)
  verifier charger(moi, "niveau") = 4 et charger("record") = 42.5, "relu"
  verifier charger(moi, "inventaire").potions[2] = 2, "listes et dictionnaires"
  effacer(moi, "niveau")
  verifier charger(moi, "niveau", 0) = 0, "effacé"
  sauver(moi, "score", 30)
  local c = classement("score", 5)
  verifier longueur(c) = 1 et c[1][2] = 30, "classement"
fin

test "les sprites"
  local s = sprite("🌲", case(4, 5))
  verifier s.x = 4 et s.y = 5 et s.image = "🌲" et s.taille = 1, "posé"
  deplacer s, case(7, 2), 0.5
  verifier s.case = case(7, 2), "déplacé (la position change tout de suite)"
  s.pv = 3
  s.taille = 9
  s.pour = [moi]
  s.cliquable = vrai
  verifier s.pv = 3 et s.taille = 4 et s.cliquable, "variables libres, taille bornée"
  local t = sprite("img:soldat", case(1, 1), 2)
  verifier longueur(sprites()) = 2, "sprites()"
  local deux = [s, t]
  supprimer deux
  verifier longueur(sprites()) = 0 et non s.existe, "supprimés"
fin

test "erreur : sauver un joueur"
  sauver("qui", moi)
fin

test "erreur : nom de donnée"
  sauver("pas bien !", 1)
fin

test "erreur : bouger un sprite par sa case"
  local s = sprite("🌲", case(1, 1))
  s.x = 3
fin
