// Tags à poser : #depart (ligne de départ) et #arrivee (ligne d'arrivée)
record = 0
record_nom = ""

quand marche sur #depart
  moi.debut = maintenant()
  dire "GO ! Chrono lancé."
fin

quand marche sur #arrivee
  si moi.debut = rien alors stop
  local temps = maintenant() - moi.debut
  moi.debut = rien
  annoncer "{moi.nom} a fini en {chrono(temps)} !"
  si record = 0 ou temps < record alors
    record = temps
    record_nom = moi.nom
    annoncer "NOUVEAU RECORD : {chrono(record)} par {record_nom} !"
  fin
fin
