// cas limites
vies_max = 3
noms = ["a", "b"]
x = -2 + 3 * (4 - 1) % 5
quand entre
  moi.vies = vies_max
  si moi.vies >= 3 et non (moi.nom = "bob") alors dire "ok {moi.vies} {x + 1} \{littéral\}"
  pour chaque j dans joueurs
    si j pas dans noms alors ajouter(noms, j.nom)
  fin
  pour i de 3 à 1 pas -1
    log i
  fin
  repeter 2 fois
    attendre 500 ms
  fin
  tant que vrai
    sortir
  fin
sinon_pas_un_mot = 1
fin
fonction carre(n)
  retour n * n
fin
chaque 2 secondes
  log carre(3), noms[-1]
fin
quand clique sur [#a, "lt_lava", case(1, 2)]
  etat furni, furni.etat + 1
fin
quand quitte zone(1,1,3,3)
  tp moi, case(0, 0)
fin
