#!/bin/bash
# Lance un script sans room :  test/run.sh examples/tetris.rs test/tetris_test.rs grille=200,apercu=16,jouer=1
# (les tags simulés : nom=nombre de furnis ; les états et messages s'affichent)
set -e
cd "$(dirname "$0")/.."
./build.sh --remote --no-install >/dev/null
. scripts/remote.sh
rs_ssh "mkdir -p roomscript/test/run_in"
rsync -a -e "ssh ${SSH_OPTS[*]}" "$1" "$2" "$RS_HOST:roomscript/test/run_in/"
rs_ssh "cd roomscript && J=\$(ls $RS_POLARIS/target/Polaris-*-jar-with-dependencies.jar | head -1); mkdir -p tout && javac -nowarn -encoding UTF-8 -cp out:\$J -d tout test/RunTest.java && java -cp out:tout:\$J roomscript.RunTest test/run_in/$(basename "$1") test/run_in/$(basename "$2") $3"
