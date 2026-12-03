#!/bin/bash
# Vérifie que les scripts de test/cases se lisent (sans lancer le jeu), sur le serveur (voir scripts/remote.sh).
set -e
cd "$(dirname "$0")/.."
./build.sh --remote --no-install >/dev/null
. scripts/remote.sh
rs_ssh "cd roomscript && J=\$(ls $RS_POLARIS/target/Polaris-*-jar-with-dependencies.jar | head -1); mkdir -p tout && javac -nowarn -encoding UTF-8 -cp out:\$J -d tout test/ParseTest.java test/CheckTest.java && java -cp out:tout roomscript.ParseTest test/cases | sort && echo && java -cp out:tout:\$J roomscript.CheckTest test/cases"
