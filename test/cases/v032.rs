test "particules et météo"
  particules case(3, 3), "explosion"
  particules moi, "confettis", "#ff0000", 50, 2
  meteo "neige", 3
  meteo rien
  verifier vrai, "construit"
fin

test "erreur : effet inconnu"
  particules case(3, 3), "arc-en-ciel"
fin
