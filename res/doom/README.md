# DOOM sur la télé (RoomScript 0.4.3)

La commande `doom` fait tourner le vrai moteur de DOOM sur l'écran d'une télé de la room (`ecran3d`) :
[Chocolate Doom](https://github.com/chocolate-doom/chocolate-doom) en WebAssembly
([cloudflare/doom-wasm](https://github.com/cloudflare/doom-wasm), commit `65e0d3a`, GPL-2.0) avec les niveaux libres de
[Freedoom](https://freedoom.github.io/) (phase 1, v0.13.0, licence BSD). Aucun fichier commercial de DOOM n'est utilisé.

## Comment ça marche
- Chaque client fait tourner le jeu dans une **iframe isolée** (`sandbox="allow-scripts"`) : elle n'a accès ni à la page
  de l'hôtel, ni à la session, ni aux cookies, et ne parle à RoomScript que par `postMessage`.
- Le joueur aux commandes envoie ses commandes de jeu (une par tic, 35 par seconde, 10 caractères chacune) ; le serveur
  vérifie que c'est bien lui, qu'elles arrivent dans l'ordre et pas plus vite que le jeu, les garde (30 min au plus) et
  les relaie. DOOM est déterministe : chaque spectateur **rejoue exactement la même partie**. Un joueur qui entre en
  cours de partie reçoit l'historique et rattrape en accéléré.
- Les touches du joueur passent par RoomScript (flèches, Espace, Maj, 1 à 7, Échap) : le menu, les sauvegardes et les
  codes de triche ne sont pas accessibles (ils casseraient la synchronisation).

## Fichiers à héberger
Dans un dossier servi à l'adresse **`/client/roomscript-doom/`** de l'hôtel (même domaine que le client) :

| fichier | d'où |
|---|---|
| `index.html`, `doom.js` | ce dossier |
| `websockets-doom.js`, `websockets-doom.wasm` | la compilation (ci-dessous) |
| `freedoom1.wad` | `freedoom-0.13.0.zip` (SHA-256 `3f9b264f…88f59`) |

L'iframe étant isolée (origine « null »), ces fichiers doivent être servis avec `Access-Control-Allow-Origin: *`.
Exemple nginx :

```nginx
location ^~ /client/roomscript-doom/ {
    alias /var/www/roomscript-doom/;
    add_header Access-Control-Allow-Origin "*" always;
    add_header Cache-Control "public, max-age=604800" always;
    add_header X-Content-Type-Options "nosniff" always;
    types { text/html html; application/javascript js; application/wasm wasm; application/octet-stream wad; }
    gzip on;
    gzip_types application/javascript application/wasm application/octet-stream;
}
```

## Compiler le moteur
Avec Docker (image `emscripten/emsdk`) :

```sh
git clone https://github.com/cloudflare/doom-wasm.git && cd doom-wasm
git checkout 65e0d3ae2ffa604155eebd96ed40da6567bd08f4
git apply /chemin/vers/roomscript/res/doom/roomscript-doom.patch
docker run --rm -v "$PWD":/src -w /src emscripten/emsdk:latest bash -c \
  'apt-get update && apt-get install -y autoconf automake pkg-config && autoreconf -fi &&
   ac_cv_exeext=".html" emconfigure ./configure --host=none-none-none && emmake make -j8'
# → src/websockets-doom.js et src/websockets-doom.wasm
```

Le patch (`roomscript-doom.patch`) ajoute les modes « joueur » (`-rspilote`) et « spectateur » (`-rsspect`), la fonction
`rs_key` (les touches venues de la page) et des options de compilation pour un Emscripten récent.
