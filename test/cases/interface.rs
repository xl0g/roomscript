// Panneaux, cartes, images, effets : vérifiés en mode test (sans room)
ROLES = [["Loup-garou", "🐺", "Chaque nuit, les loups choisissent une victime."], ["Voyante", "img:voyante", "Découvre un rôle."]]

fonction panneau_role(j, r)
  panneau j, "role", "Ton rôle", [carte(r[1], r[2], r[3], "#c0392b"), bouton("J'ai compris")], "fixe retourner modal"
fin

fonction panneau_vote(j, candidats)
  local boutons = []
  pour chaque c dans candidats
    ajouter(boutons, bouton(carte(c.nom, "🧑", "")))
  fin
  panneau j, "vote", "Qui éliminer ?", [ligne("Le village vote", "titre"), rangee(boutons), minuteur(30, "Fin du vote"), jauge(3, 5, "Votes")]
fin

test "un panneau de rôle"
  panneau_role(moi, ROLES[1])
  panneau_role(moi, ROLES[2])
  verifier vrai, "construit sans erreur"
fin

test "un panneau de vote"
  panneau_vote(moi, joueurs)
  panneau moi, "vote", rien
  verifier vrai, "construit et fermé"
fin

test "les effets"
  voile "#0a0a30", 0.7, 2
  voile rien
  flash "#ff0000"
  secouer
  banniere "LA NUIT TOMBE", 3
  son "son:hurlement", 80
  musique "son:nuit", 40
  musique rien
  voile moi, "#000000", 50
  verifier existe_media("img:voyante") = faux, "pas de bibliothèque en test hors room"
fin

test "erreur : bouton dans un bouton"
  panneau moi, "x", "X", [bouton(bouton("a"))]
fin

test "erreur : option inconnue"
  panneau moi, "x", "X", ["texte"], "geant"
fin

test "erreur : un son qui est une image"
  son "img:voyante"
fin

test "erreur : taille de ligne"
  panneau moi, "x", "X", [ligne("a", "enorme")]
fin

test "erreur : avatar invalide"
  panneau moi, "x", "X", [avatar("<script>")]
fin
