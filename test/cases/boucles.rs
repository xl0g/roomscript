test "les boucles pour"
  local n = 0
  pour i de 1 a 0
    n += 1
  fin
  verifier n = 0, "de 1 à 0 : aucun tour"
  local l = []
  pour i de 1 a longueur(l)
    n += 1
  fin
  verifier n = 0, "liste vide : aucun tour"
  local t = []
  pour i de 3 a 1 pas -1
    ajouter(t, i)
  fin
  verifier texte(t) = texte([3, 2, 1]), "pas -1 : on descend"
  t = []
  pour i de 0 a 10 pas 5
    ajouter(t, i)
  fin
  verifier texte(t) = texte([0, 5, 10]), "pas 5"
fin
