// un script plein d'erreurs typiques d'IA
score = 0
fonction afficher(x)
  log x
fin
fonction ajouter_points(n)
  score += n
fin
quand entre
  dire "Salut {moi.nom}, score {scor}"
  ajouter_points(1, 2)
  local l = melangr([1, 2, 3])
  etat #porte
fin
toutes les 2 secondes
  dire moi, "tick"
fin
quand clique #bouton
  log touche
fin
test "le score"
  ajouter_points(5)
  verifier score = 5, "score à 5"
  verifier score = 6, "ce test doit échouer"
fin
test "les listes"
  local l = [3, 1, 2]
  verifier trier(l) = [1, 2, 3], "tri"
  verifier l[1] = 3, "le premier élément"
  local g = remplir(zone(1, 1, 3, 2), "bb_patch1", 4)
  verifier longueur(g) = 6, "6 dalles posées"
  verifier g[4].y = 2 et g[4].x = 1, "rangée par rangée"
  verifier g[1].etat = 4, "état posé"
fin
