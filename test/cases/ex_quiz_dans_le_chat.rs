// Tape !quiz dans le chat. Le premier qui répond juste marque un point.
questions = [["Capitale de la France ?", "paris"], ["Combien font 7 x 8 ?", "56"], ["Combien de pattes a une araignée ?", "8"]]
q = 0
reponse = ""

fonction question_suivante()
  q += 1
  si q > longueur(questions) alors
    annoncer "Quiz terminé ! Tape !quiz pour recommencer."
    reponse = ""
    stop
  fin
  annoncer "Question {q} : {questions[q][1]}"
  reponse = questions[q][2]
fin

quand dit "!quiz"
  q = 0
  annoncer "Le quiz commence !"
  attendre 2
  question_suivante()
fin

quand dit
  si reponse != "" et minuscules(message) = reponse alors
    reponse = ""
    moi.points += 1
    annoncer "Bravo {moi.nom} ! ({moi.points} point(s))"
    attendre 3
    question_suivante()
  fin
fin
