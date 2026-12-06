/* RoomScript : l'éditeur de script de la room (bouton « Script »). */
(function () {
    'use strict';

    var CH = 'roomscript';
    var WIN = 'roomscript-editor';
    var CHUNK = 6000;
    var api = null;
    var ui = null;
    var parts = null;
    var state = { running: false, tags: {}, tagmode: '' };
    var currentRoom = null;

    var EXAMPLES = {
        'Accueil + compteur': [
            '// Un message d\'accueil et un compteur de visites',
            'visites = 0',
            '',
            'quand entre',
            '  visites += 1',
            '  dire "Bienvenue {moi.nom} ! Tu es le visiteur n°{visites}."',
            'fin',
            ''
        ],
        'Course chronométrée': [
            '// Tags à poser : #depart (ligne de départ) et #arrivee (ligne d\'arrivée)',
            'record = 0',
            'record_nom = ""',
            '',
            'quand marche sur #depart',
            '  moi.debut = maintenant()',
            '  dire "GO ! Chrono lancé."',
            'fin',
            '',
            'quand marche sur #arrivee',
            '  si moi.debut = rien alors stop',
            '  local temps = maintenant() - moi.debut',
            '  moi.debut = rien',
            '  annoncer "{moi.nom} a fini en {chrono(temps)} !"',
            '  si record = 0 ou temps < record alors',
            '    record = temps',
            '    record_nom = moi.nom',
            '    annoncer "NOUVEAU RECORD : {chrono(record)} par {record_nom} !"',
            '  fin',
            'fin',
            ''
        ],
        'Pont aux pièges mouvants': [
            '// Tags : #pont (toutes les dalles du pont), #checkpoint (où on revient)',
            '// 10 dalles au hasard sont piégées, et elles changent toutes les 30 secondes.',
            'pieges = []',
            '',
            'fonction nouveaux_pieges()',
            '  pieges = prendre(melanger(#pont), 10)',
            'fin',
            '',
            'au demarrage',
            '  nouveaux_pieges()',
            'fin',
            '',
            'toutes les 30 secondes',
            '  nouveaux_pieges()',
            '  annoncer "Attention, les pièges du pont ont bougé !"',
            'fin',
            '',
            'quand marche sur pieges',
            '  tp #checkpoint',
            '  dire "BOUM ! Retour au checkpoint."',
            'fin',
            ''
        ],
        'Quiz dans le chat': [
            '// Tape !quiz dans le chat. Le premier qui répond juste marque un point.',
            'questions = [["Capitale de la France ?", "paris"], ["Combien font 7 x 8 ?", "56"], ["Combien de pattes a une araignée ?", "8"]]',
            'q = 0',
            'reponse = ""',
            '',
            'fonction question_suivante()',
            '  q += 1',
            '  si q > longueur(questions) alors',
            '    annoncer "Quiz terminé ! Tape !quiz pour recommencer."',
            '    reponse = ""',
            '    stop',
            '  fin',
            '  annoncer "Question {q} : {questions[q][1]}"',
            '  reponse = questions[q][2]',
            'fin',
            '',
            'quand dit "!quiz"',
            '  q = 0',
            '  annoncer "Le quiz commence !"',
            '  attendre 2',
            '  question_suivante()',
            'fin',
            '',
            'quand dit',
            '  si reponse != "" et minuscules(message) = reponse alors',
            '    reponse = ""',
            '    moi.points += 1',
            '    annoncer "Bravo {moi.nom} ! ({moi.points} point(s))"',
            '    attendre 3',
            '    question_suivante()',
            '  fin',
            'fin',
            ''
        ],
        'Bouton qui ouvre des portes': [
            '// Tags : #bouton (un levier ou un interrupteur), #porte (des portails)',
            'quand clique #bouton',
            '  basculer #porte',
            '  attendre 5',
            '  basculer #porte',
            '  dire "La porte se referme..."',
            'fin',
            ''
        ]
    };

    var HELP = [
        ['Événements', 'quand entre / quand sort\nquand marche sur #tag   (furni dans « furni »)\nquand quitte #tag\nquand clique #tag       (clic ; « cible »)\nquand dit "texte"   ou   quand dit   (texte dans « message »)\nquand touche "gauche"  (gauche droite haut bas espace ; ou quand touche → « touche »)\ntoutes les 5 secondes\nau demarrage\n… et chaque bloc se termine par fin'],
        ['Cibles', '#piege            les furnis nommés piege (:tag piege puis double-clic)\ncase(3, 4)        une case       zone(1, 1, 5, 5)  un rectangle\n"lt_lava"         tous les furnis de ce type\n[#a, case(2,2)]   une liste de cibles'],
        ['Actions', 'dire "texte"            bulle pour le joueur (ou: dire j, "texte")\nannoncer "texte"        bulle pour toute la room\nparler "texte"          le joueur le dit à voix haute\ntp #depart              téléporter (ou: tp j, case(3,4))\neffet 4 / effet 0       effet d\'avatar / enlever\ngeler / liberer / expulser\nbasculer #lampe         état suivant\netat #lampe, 2          état précis\ndeplacer #bloc, 3, 4    déplacer un furni\nlog valeur              écrire dans la console'],
        ['Bots, barres, bandeau', 'z = creer_bot("Zombie", "hd-180-1361.ch-215-1218", case(3, 1))\nmarcher z, case(5, 9)     supprimer z     bots()  (tous les bots du script)\nz.pv = 2   z.bouge   z.case   distance(z, moi)\nquand clique zombies … fin   (clic sur un bot, un joueur ou un furni ; « cible » = ce qui est cliqué)\nbarre z, z.pv, 2            barre de vie au-dessus (furni, joueur ou bot)\nbarre #mur[1], 30, 40, "Mur"   ·   barre z, rien  (enlever)\netiquette z, "♔", "#ffffff"   texte au-dessus (etiquette z, rien pour l\'enlever)\nhud "Vague {vague}"          bandeau en haut de l\'écran pour toute la room\nf = poser("hween13_castleturret1", case(5, 5))   furni temporaire (supprimer f)\nprojectile tour, z, "#ffe066", 6, faux   tir animé (vrai = explosion)\nmenu moi, "achat", "Titre", ["Choix 1", "Choix 2"]  puis  quand choisit "achat" … fin  (« choix » = numéro)'],
        ['Panneaux, images, sons', 'panneau moi, "role", "Ton rôle", [carte("Voyante", "img:voyante", "Chaque nuit…"), bouton("OK")]\n  → quand choisit "role" … fin   (choix = n° du bouton, 0 = fermé)   ·   panneau j, "role", rien  (fermer)\n  options : "fixe" (pas de ×) "large" "etroit" "modal" "retourner" (cartes retournées) "garder" "haut" "bas"\néléments : carte(titre, image, texte, "#coul") · image("img:nom") · ligne("texte", "grand") · bouton("OK") ou bouton(carte(…))\n           rangee([…]) · jauge(v, max, "PV") · minuteur(30) · avatar(j, "légende")  ·  un texte seul = une ligne\nimages : "img:nom" (bibliothèque, « :script media ») · un emoji "🐺" · "https://…" (rangs autorisés)\nvoile "#0a0a30", 0.7, 2   (toute la room ; voile rien)   ·   flash "#ff0000"   ·   secouer\nbanniere "LA NUIT TOMBE", 3   ·   son "son:hurlement", 80\nparticules golem, "explosion"  (etincelles fumee feu confettis coeurs bulles etoiles magie eclaboussures)   ·   meteo "neige" / meteo rien   ·   musique "son:nuit", 40 / musique rien\n(voile, flash, secouer, banniere, son, musique : toute la room ; un joueur en premier pour lui seul)'],
        ['Sprites, clics, sauvegarde, dictionnaires', 's = sprite("img:soldat", case(5, 5))   (ou un emoji "🌲" ; sprite(image, case, taille))\ndeplacer s, case(8, 5), 0.6   (glisse en 0,6 s)  ·  supprimer s  ·  sprites()\ns.image = "🔥"  s.taille = 1.5  s.hauteur = 1  s.visible = faux  s.pour = [moi]  s.cliquable = vrai\nquand clique s … fin   ·   barre s, 3, 5   ·   etiquette s, "Roi"\nquand clique case … fin   (cible = la case cliquée)   ·   marcher_au_clic faux  (le clic ne fait plus marcher)\nsauver(moi, "niveau", 3) · charger(moi, "niveau", 1) · sauver("record", 42) · effacer(moi, "niveau")\nclassement("score", 10) → [[nom, score], …]   (classement("temps", 10, "croissant"))\nd = {pv: 10, nom: "Rex"}   d.pv -= 1   d["nom"]   cles(d)   valeurs(d)   "pv" dans d   pour chaque k dans d\nj.look (son look) · creer_bot("Clone", j.look, case) · costume j, autre.look · costume j, rien (vrai look)'],
        ['3D', 'monde3d {carte: ["#####", "#...#", "#####"], murs: {"#": "pierre:#777"}, sol: "#333", plafond: "#111"}\nvue3d moi, vrai, 1.5, 1.5   ·   vue3d moi, faux\no = objet3d("👻", 3.5, 1.5)   ·   deplacer3d o, 2.5, 1.5, 0.3   ·   supprimer o\nquand tire … fin   (cible = objet ou joueur touché)   ·   moi.x3d moi.y3d   ·   distance3d(o, moi)   ·   ligne_de_vue(o, moi)\nmur3d_en(x, y)   ·   mur3d x, y, "."  (ouvrir une porte)   ·   exemple complet : La Crypte\necran3d furnis("ads_mtv_bigtv")  → le jeu sur l’écran de la télé (toute la room regarde ; le joueur en vue3d joue aux flèches)\nmoi.assis   ·   quand quitte vue3d … fin  (Échap ou ✖)   ·   ecran3d rien'],
        ['Logique', 'si x > 3 alors … sinon si … sinon … fin\nsi cond alors <une instruction>   (sur une ligne)\ntant que cond … fin     repeter 3 fois … fin\npour i de 1 a 10 … fin  pour chaque j dans joueurs … fin\nattendre 2   (secondes ; aussi 500 ms, 1 minute)\nstop · sortir (d\'une boucle) · retour valeur\nfonction nom(a, b) … fin'],
        ['Variables', 'score = 0              globale à la room\nlocal t = 3            seulement dans ce bloc\nmoi.vies = 3           à chaque joueur la sienne\nmoi.nom moi.x moi.y    joueur ;  furni.etat furni.x furni.type\n"Salut {moi.nom} !"    texte avec valeurs dedans\net ou non · = != < > · dans · + - * / %\nListes : [1, 2, 3]   l[1] est le premier'],
        ['Fonctions', 'hasard(1, 6) · hasard(liste) · melanger(l) · prendre(l, n)\nlongueur(x) · ajouter(l, x) · retirer(l, x) · position(l, x)\ntrier(l) · inverser(l) · liste(5) → [1..5]\nmaintenant() · chrono(secondes) → 1:05.3\njoueurs · joueur("pseudo") · sur(j, cible)\nfurnis("type") · furnis_en(x, y) · tag("nom")\narrondi · plancher · abs · min · max · texte · nombre\nminuscules · majuscules · commence · contient'],
        ['Dans le chat', ':tag nom     nommer des furnis par double-clic (:tag seul pour finir)\n:untag       retirer les tags d\'un furni\n:tags        voir les tags      :coords   ta case\n:script      ouvrir l\'éditeur  ·  :script stop / :script start']
    ];

    // Le serveur refuse plus d'un message par 100 ms (anti-flood) : tout passe par une file espacée de 120 ms,
    // sinon les morceaux d'un long script se perdent et la sauvegarde attend pour rien.
    var outbox = [], outTimer = null;

    function pumpOut() {
        if (!outbox.length) {
            outTimer = null;
            return;
        }
        if (api) api.sendChannel(CH, outbox.shift());
        outTimer = setTimeout(pumpOut, 120);
    }

    function send(o) {
        outbox.push(o);
        if (!outTimer) pumpOut();
    }

    function el(tag, css, text) {
        var e = document.createElement(tag);
        if (css) e.style.cssText = css;
        if (text != null) e.textContent = text;
        return e;
    }

    function button(label, cls, onClick) {
        var b = el('button', 'padding:3px 10px;font-size:12px;cursor:pointer;white-space:nowrap', label);
        b.className = cls;
        b.type = 'button';
        b.addEventListener('click', onClick);
        return b;
    }

    // --- éditeur --------------------------------------------------------------------------------
    function build(root) {
        root.style.cssText += ';display:flex;flex-direction:column;gap:6px;padding:8px;font-size:12px;color:#222';
        ['keydown', 'keyup', 'keypress'].forEach(function (t) {
            root.addEventListener(t, function (e) { e.stopPropagation(); });
        });

        var bar = el('div', 'display:flex;gap:6px;align-items:center;flex-wrap:wrap');
        var roomLabel = el('span', 'font-weight:bold;color:#2d6cdf');
        var status = el('span', 'font-weight:bold;margin-right:auto');
        var save = button('▶ Enregistrer et lancer', 'habbo-btn-primary', doSave);
        var stop = button('■ Arrêter', 'habbo-btn-danger', function () { send({ a: 'stop' }); });
        var examples = el('select', 'font-size:12px;padding:2px;max-width:170px');
        var o0 = el('option', '', 'Exemples…');
        o0.value = '';
        examples.appendChild(o0);
        Object.keys(EXAMPLES).forEach(function (k) {
            var o = el('option', '', k);
            o.value = k;
            examples.appendChild(o);
        });
        examples.addEventListener('change', function () {
            var k = examples.value;
            examples.value = '';
            if (!k) return;
            if (text.value.trim() && !window.confirm('Remplacer le script actuel par l\'exemple « ' + k + ' » ?')) return;
            text.value = EXAMPLES[k].join('\n');
            refreshGutter();
        });
        var helpBtn = button('? Aide', 'habbo-btn-secondary', function () {
            help.style.display = help.style.display === 'none' ? 'block' : 'none';
        });
        var checkBtn = button('✓ Vérifier', 'habbo-btn-secondary', function () { upload('check'); addLog('info', 'vérification…'); });
        var testBtn = button('🧪 Tester', 'habbo-btn-secondary', function () { upload('test'); addLog('info', 'tests en cours…'); });
        var aiBtn = button('🤖 Copier pour l\'IA', 'habbo-btn-secondary', function () { send({ a: 'export' }); addLog('info', 'préparation du contexte pour ton IA…'); });
        aiBtn.title = 'Copie le plan, les furnis, les tags, le script, la console et la référence du langage : colle-le dans ton IA';
        bar.append(roomLabel, status, examples, helpBtn, aiBtn, checkBtn, testBtn, stop, save);

        var help = el('div', 'display:none;max-height:260px;overflow:auto;background:#fffbe6;border:1px solid #d9c98a;border-radius:4px;padding:6px');
        HELP.forEach(function (h) {
            help.appendChild(el('div', 'font-weight:bold;margin-top:4px', h[0]));
            help.appendChild(el('pre', 'margin:0;font:11px/1.35 Menlo,Consolas,monospace;white-space:pre-wrap', h[1]));
        });

        var wrap = el('div', 'display:flex;height:360px;border:1px solid #444;border-radius:4px;overflow:hidden;background:#1e1f29');
        var gutter = el('div', 'padding:6px 4px;min-width:30px;text-align:right;color:#6b6f85;background:#181922;font:12px/18px Menlo,Consolas,monospace;overflow:hidden;user-select:none');
        var text = el('textarea', 'flex:1;resize:none;border:0;outline:0;padding:6px 8px;background:#1e1f29;color:#e6e6f0;font:12px/18px Menlo,Consolas,monospace;white-space:pre;overflow:auto;tab-size:2');
        text.spellcheck = false;
        text.setAttribute('autocomplete', 'off');
        text.setAttribute('autocapitalize', 'off');
        text.placeholder = '// Écris ton script ici, ou choisis un exemple.\n\nquand entre\n  dire "Salut {moi.nom} !"\nfin';
        wrap.append(gutter, text);

        var errLine = el('div', 'display:none;color:#b00020;font-weight:bold');

        var tagsRow = el('div', 'display:flex;gap:6px;align-items:center;flex-wrap:wrap');
        var tagInput = el('input', 'width:110px;font-size:12px;padding:2px 4px');
        tagInput.placeholder = 'nom du tag';
        var tagBtn = button('Nommer des furnis', 'habbo-btn-secondary', function () {
            if (state.tagmode && state.tagmode !== '-') send({ a: 'tagmode', tag: '' });
            else if (tagInput.value.trim()) send({ a: 'tagmode', tag: tagInput.value.trim() });
            else tagInput.focus();
        });
        var untagBtn = button('Effacer des tags', 'habbo-btn-secondary', function () {
            send({ a: 'tagmode', tag: state.tagmode === '-' ? '' : '-' });
        });
        var chips = el('span', 'display:flex;gap:4px;flex-wrap:wrap');
        tagsRow.append(el('b', '', 'Tags :'), chips, tagInput, tagBtn, untagBtn);
        var tagHint = el('div', 'display:none;color:#0a5;font-weight:bold');

        var cons = el('div', 'height:110px;overflow:auto;background:#111;color:#ddd;border-radius:4px;padding:4px 6px;font:11px/1.4 Menlo,Consolas,monospace');

        root.append(bar, help, wrap, errLine, tagsRow, tagHint, cons);

        var errorAt = 0;

        function refreshGutter() {
            var n = text.value.split('\n').length;
            var html = '';
            for (var i = 1; i <= n; i++) {
                html += i === errorAt
                    ? '<div style="background:#b00020;color:#fff;border-radius:2px">' + i + '</div>'
                    : '<div>' + i + '</div>';
            }
            gutter.innerHTML = html;
            gutter.scrollTop = text.scrollTop;
        }

        text.addEventListener('input', refreshGutter);
        text.addEventListener('scroll', function () { gutter.scrollTop = text.scrollTop; });
        text.addEventListener('keydown', function (e) {
            if ((e.ctrlKey || e.metaKey) && (e.key === 's' || e.key === 'Enter')) {
                e.preventDefault();
                doSave();
                return;
            }
            if (e.key === 'Tab') {
                e.preventDefault();
                insert('  ');
                return;
            }
            if (e.key === 'Enter') {
                // garde l'indentation, et la creuse après un début de bloc
                var start = text.selectionStart;
                var before = text.value.slice(0, start);
                var line = before.slice(before.lastIndexOf('\n') + 1);
                var indent = (line.match(/^\s*/) || [''])[0];
                var opens = /^\s*(quand|toutes|au demarrage|au démarrage|fonction|tant|pour|repeter|répéter|sinon)\b/i.test(line)
                    || (/^\s*si\b/i.test(line) && /alors\s*$/i.test(line));
                e.preventDefault();
                insert('\n' + indent + (opens ? '  ' : ''));
            }
        });

        function insert(s) {
            var a = text.selectionStart, b = text.selectionEnd;
            text.value = text.value.slice(0, a) + s + text.value.slice(b);
            text.selectionStart = text.selectionEnd = a + s.length;
            refreshGutter();
        }

        function upload(action) {
            var src = text.value;
            var n = Math.max(1, Math.ceil(src.length / CHUNK));
            if (n > 1) addLog('info', 'envoi du script en ' + n + ' morceaux…');
            for (var i = 0; i < n; i++) send({ a: action, i: i, n: n, s: src.slice(i * CHUNK, (i + 1) * CHUNK) });
            setError(0, '');
        }

        function doSave() {
            upload('save');
            addLog('info', 'enregistrement…');
        }

        function setError(line, msg) {
            errorAt = line || 0;
            errLine.style.display = msg ? 'block' : 'none';
            errLine.textContent = msg ? '✖ ' + (line ? 'Ligne ' + line + ' : ' : '') + msg : '';
            refreshGutter();
            if (line) {
                var lines = text.value.split('\n');
                var pos = 0;
                for (var i = 0; i < line - 1 && i < lines.length; i++) pos += lines[i].length + 1;
                text.focus();
                text.setSelectionRange(pos, pos + (lines[line - 1] || '').length);
                text.scrollTop = Math.max(0, (line - 5) * 18);
            }
        }

        function addLog(lvl, msg) {
            var colors = { err: '#ff6b6b', warn: '#ffcc66', ok: '#7ee787', log: '#9ecbff', info: '#aaa' };
            var d = new Date();
            var row = el('div', 'color:' + (colors[lvl] || '#ddd') + ';white-space:pre-wrap');
            row.textContent = ('0' + d.getHours()).slice(-2) + ':' + ('0' + d.getMinutes()).slice(-2) + ':'
                + ('0' + d.getSeconds()).slice(-2) + '  ' + msg;
            cons.appendChild(row);
            while (cons.childNodes.length > 200) cons.removeChild(cons.firstChild);
            cons.scrollTop = cons.scrollHeight;
        }

        function render() {
            status.textContent = state.running ? '● Script en marche' : '○ Script arrêté';
            status.style.color = state.running ? '#0a7d2c' : '#888';
            chips.innerHTML = '';
            var names = Object.keys(state.tags || {});
            if (!names.length) chips.appendChild(el('i', 'color:#888', 'aucun'));
            names.forEach(function (k) {
                var c = el('span', 'background:#2d6cdf;color:#fff;border-radius:10px;padding:1px 8px;cursor:pointer',
                    '#' + k + ' (' + state.tags[k] + ')');
                c.title = 'Cliquer pour insérer #' + k + ' dans le script';
                c.addEventListener('click', function () { text.focus(); insert('#' + k); });
                chips.appendChild(c);
            });
            var m = state.tagmode;
            tagBtn.textContent = m && m !== '-' ? 'Terminer #' + m : 'Nommer des furnis';
            untagBtn.textContent = m === '-' ? 'Terminer l\'effacement' : 'Effacer des tags';
            tagHint.style.display = m ? 'block' : 'none';
            tagHint.textContent = m === '-'
                ? '➜ Double-clique sur un furni pour lui retirer ses tags.'
                : m ? '➜ Double-clique sur les furnis à nommer #' + m + ' (re-double-clic pour retirer).' : '';
        }

        function setRoom(r) {
            var changed = currentRoom !== null && currentRoom !== r.id;
            currentRoom = r.id;
            roomLabel.textContent = '« ' + r.name + ' »';
            if (changed) {
                cons.innerHTML = '';
                setError(0, '');
                text.value = '';
                refreshGutter();
            }
            save.disabled = stop.disabled = !r.canEdit;
            text.readOnly = !r.canEdit;
            if (!r.canEdit) {
                text.value = '';
                refreshGutter();
                state = { running: false, tags: {}, tagmode: '' };
                render();
                status.textContent = 'pas de droits ici';
                addLog('err', 'Seul le propriétaire de « ' + r.name + ' » (ou quelqu\'un avec des droits) peut voir et modifier son script.');
            }
        }

        refreshGutter();
        render();
        return { text: text, setError: setError, addLog: addLog, render: render, refreshGutter: refreshGutter, setRoom: setRoom };
    }

    var exportParts = null;

    // copie dans le presse-papiers ; sinon (hôtel en http) une fenêtre avec le texte déjà sélectionné
    function copyText(t) {
        var done = function () { if (ui) ui.addLog('ok', 'copié ! (' + Math.round(t.length / 1000) + ' k caractères) : colle-le dans ton IA, puis colle sa réponse ici.'); };
        var fallback = function () {
            var ta = el('textarea', 'position:fixed;left:-9999px;top:0');
            ta.value = t;
            document.body.appendChild(ta);
            ta.select();
            var ok = false;
            try { ok = document.execCommand('copy'); } catch (e) { ok = false; }
            ta.remove();
            if (ok) { done(); return; }
            var root = api.createWindow('roomscript-export', 'Contexte pour ton IA', 620);
            if (!root) return;
            root.style.cssText += ';display:flex;flex-direction:column;gap:6px;padding:8px';
            root.appendChild(el('div', '', 'Sélectionne tout (Cmd/Ctrl+A) et copie (Cmd/Ctrl+C), puis colle dans ton IA.'));
            var area = el('textarea', 'height:380px;font:11px/1.4 Menlo,Consolas,monospace');
            area.value = t;
            ['keydown', 'keyup', 'keypress'].forEach(function (ty) { root.addEventListener(ty, function (e) { e.stopPropagation(); }); });
            root.appendChild(area);
            setTimeout(function () { area.focus(); area.select(); }, 50);
        };
        if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(t).then(done, fallback);
        else fallback();
    }

    function watchClose() {
        var overlay = document.getElementById('octane-plugin-window-' + WIN);
        if (!overlay || !overlay.parentNode) return;
        var parent = overlay.parentNode;
        var obs = new MutationObserver(function () {
            if (!document.getElementById('octane-plugin-window-' + WIN)) {
                obs.disconnect();
                ui = null;
                send({ a: 'close' });
            }
        });
        obs.observe(parent, { childList: true });
    }

    function open() {
        if (ui && document.getElementById('octane-plugin-window-' + WIN)) {
            send({ a: 'open' }); // déjà ouverte : on recharge le script de la room actuelle
            return;
        }
        currentRoom = null;
        var root = api.createWindow(WIN, 'Script de la room', 780);
        if (!root) return;
        parts = null;
        ui = build(root);
        watchClose();
        send({ a: 'open' });
    }

    // --- barres de vie et bandeau (visibles par tous les joueurs de la room) --------------------
    var overlay = { room: 0, hud: '', bars: [], keys: false };
    var layer = null, hudEl = null, barEls = {}, looping = false;

    function barColor(r) {
        return r > 0.6 ? '#3ccf4e' : r > 0.3 ? '#f0b429' : '#e5484d';
    }

    function ensureLayer() {
        if (layer && document.body.contains(layer)) return;
        layer = el('div', 'position:fixed;left:0;top:0;width:0;height:0;z-index:40;pointer-events:none');
        hudEl = el('div', 'position:fixed;left:50%;top:64px;transform:translateX(-50%);display:none;padding:6px 16px;'
            + 'background:rgba(20,20,28,.82);color:#fff;font:bold 15px/1.3 Ubuntu,Arial,sans-serif;border-radius:8px;'
            + 'border:2px solid rgba(255,255,255,.25);text-shadow:0 1px 2px #000;white-space:pre;text-align:center');
        layer.appendChild(hudEl);
        document.body.appendChild(layer);
        barEls = {};
    }

    function currentRoomId() {
        try {
            var s = api.getRoomSession();
            return s ? s.roomId : 0;
        } catch (e) {
            return 0;
        }
    }

    function renderOverlay() {
        ensureLayer();
        var here = currentRoomId() === overlay.room;
        hudEl.style.display = here && overlay.hud ? 'block' : 'none';
        hudEl.textContent = overlay.hud || '';
        var keep = {};
        (here ? overlay.bars : []).forEach(function (b) {
            var key = b.c + ':' + b.id + ':' + (b.k || 'b');
            keep[key] = true;
            var e = barEls[key];
            if (b.k === 'l') {
                // étiquette : un texte au-dessus de l'objet
                if (!e) {
                    e = el('div', 'position:fixed;transform:translate(-50%,-100%);font:bold 22px/1 "Segoe UI Symbol","Apple Symbols",Ubuntu,Arial,sans-serif;white-space:nowrap');
                    layer.appendChild(e);
                    barEls[key] = e;
                }
                e.textContent = b.l;
                e.style.color = b.col || '#fff';
                var dark = /^#?(0|1|2|3)/.test((b.col || '#fff').replace('#', ''));
                e.style.textShadow = dark ? '0 0 3px #fff,0 0 3px #fff,0 0 2px #fff' : '0 0 3px #000,0 0 3px #000,0 0 2px #000';
                return;
            }
            if (!e) {
                e = el('div', 'position:fixed;transform:translate(-50%,-100%);display:flex;flex-direction:column;align-items:center;gap:1px');
                e.label = el('div', 'font:bold 10px/1 Ubuntu,Arial,sans-serif;color:#fff;text-shadow:0 0 2px #000,0 0 2px #000;white-space:nowrap');
                var track = el('div', 'width:44px;height:7px;background:#222;border:1px solid #000;border-radius:3px;overflow:hidden;box-shadow:0 1px 2px rgba(0,0,0,.5)');
                e.fill = el('div', 'height:100%;transition:width .2s,background .2s');
                track.appendChild(e.fill);
                if (b.c === 10) track.style.width = '90px'; // barre plus large pour un furni (barrière…)
                e.append(e.label, track);
                layer.appendChild(e);
                barEls[key] = e;
            }
            var r = b.m > 0 ? Math.max(0, Math.min(1, b.v / b.m)) : 0;
            e.fill.style.width = Math.round(r * 100) + '%';
            e.fill.style.background = barColor(r);
            var v = Math.round(b.v * 10) / 10, m = Math.round(b.m * 10) / 10;
            e.label.textContent = (b.l ? b.l + ' ' : '') + v + '/' + m;
        });
        Object.keys(barEls).forEach(function (k) {
            if (!keep[k]) {
                barEls[k].remove();
                delete barEls[k];
            }
        });
        if (!looping && Object.keys(barEls).length) {
            looping = true;
            requestAnimationFrame(follow);
        }
    }

    // place chaque barre au-dessus de son objet, à chaque image
    function follow() {
        var keys = Object.keys(barEls);
        if (!keys.length || currentRoomId() !== overlay.room) {
            looping = false;
            if (currentRoomId() !== overlay.room) renderOverlay();
            return;
        }
        var engine = api.getRoomEngine();
        var roomId = overlay.room;
        keys.forEach(function (k) {
            var parts = k.split(':');
            var e = barEls[k];
            var rect = null;
            try {
                rect = parts[0] === '-1' ? sprRect(parts[1]) : engine.getRoomObjectBoundingRectangle(roomId, +parts[1], +parts[0], 1);
            } catch (err) {
                rect = null;
            }
            if (!rect) {
                e.style.display = 'none';
                return;
            }
            e.style.display = parts[2] === 'l' ? 'block' : 'flex';
            e.style.left = Math.round(rect.x + rect.width / 2) + 'px';
            e.style.top = Math.round(rect.y - (parts[2] === 'l' && barEls[parts[0] + ':' + parts[1] + ':b'] ? 22 : 4)) + 'px';
        });
        requestAnimationFrame(follow);
    }

    // --- clavier : flèches et espace envoyés au script quand il a un « quand touche » -----------
    var KEYMAP = { ArrowLeft: 'gauche', ArrowRight: 'droite', ArrowUp: 'haut', ArrowDown: 'bas', ' ': 'espace', Spacebar: 'espace' };
    var keyQueue = [], keyTimer = null;

    function typingTarget(t) {
        if (!t || !t.tagName) return false;
        if (t.closest && t.closest('#octane-plugin-window-' + WIN)) return true;
        if (t.isContentEditable || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT') return true;
        // le champ du chat : on ne prend les touches que s'il est vide
        if (t.tagName === 'INPUT') return !!t.value;
        return false;
    }

    function pumpKeys() {
        if (!keyQueue.length) {
            keyTimer = null;
            return;
        }
        if (outbox.length < 3) send({ a: 'key', k: keyQueue.shift() });
        else keyQueue.shift();
        keyTimer = setTimeout(pumpKeys, 120);
    }

    window.addEventListener('keydown', function (e) {
        if (!overlay.keys || currentRoomId() !== overlay.room) return;
        var k = KEYMAP[e.key];
        if (!k || e.ctrlKey || e.metaKey || e.altKey || typingTarget(e.target)) return;
        e.preventDefault();
        e.stopPropagation();
        if (keyQueue.length < 4) keyQueue.push(k);
        if (!keyTimer) pumpKeys();
    }, true);

    // --- projectiles : un point qui file d'un objet à un autre (la cible peut bouger) ---------------
    function objectPoint(key, roomId, high) {
        var p = key.split(':');
        var r = null;
        try {
            r = p[0] === '-1' ? sprRect(p[1]) : api.getRoomEngine().getRoomObjectBoundingRectangle(roomId, +p[1], +p[0], 1);
        } catch (e) {
            r = null;
        }
        if (!r) return null;
        return { x: r.x + r.width / 2, y: r.y + r.height * (high ? 0.15 : 0.45) };
    }

    function playFx(d) {
        if (currentRoomId() !== d.room) return;
        ensureLayer();
        var start = objectPoint(d.a, d.room, true);
        if (!start) return;
        var size = d.size || 6;
        var dot = el('div', 'position:fixed;width:' + size + 'px;height:' + size + 'px;margin:-' + size / 2 + 'px 0 0 -' + size / 2 + 'px;'
            + 'border-radius:50%;background:' + d.col + ';box-shadow:0 0 ' + (size + 4) + 'px ' + d.col + ',0 0 2px #000;pointer-events:none');
        layer.appendChild(dot);
        var t0 = performance.now();
        var ms = 260;
        var last = start;
        function step(now) {
            var end = objectPoint(d.b, d.room, false) || last;
            last = end;
            var k = Math.min(1, (now - t0) / ms);
            var arc = Math.sin(k * Math.PI) * (d.boom ? 40 : 12);   // une petite parabole
            dot.style.left = (start.x + (end.x - start.x) * k) + 'px';
            dot.style.top = (start.y + (end.y - start.y) * k - arc) + 'px';
            if (k < 1) {
                requestAnimationFrame(step);
                return;
            }
            dot.remove();
            var burst = d.boom ? 46 : size * 2.6;
            var ring = el('div', 'position:fixed;left:' + end.x + 'px;top:' + end.y + 'px;width:' + burst + 'px;height:' + burst + 'px;'
                + 'margin:-' + burst / 2 + 'px 0 0 -' + burst / 2 + 'px;border-radius:50%;pointer-events:none;'
                + 'background:radial-gradient(circle,' + (d.boom ? '#fff3b0,#ff8c1a 45%,rgba(255,60,0,0) 70%' : '#ffffff,' + d.col + ' 40%,rgba(0,0,0,0) 70%') + ');'
                + 'transition:transform .25s ease-out,opacity .25s ease-out;transform:scale(.3);opacity:1');
            layer.appendChild(ring);
            requestAnimationFrame(function () {
                ring.style.transform = 'scale(1.2)';
                ring.style.opacity = '0';
            });
            setTimeout(function () { ring.remove(); }, 300);
        }
        requestAnimationFrame(step);
    }

    // --- fenêtre de choix (commande « menu ») ------------------------------------------------------
    function showMenu(d) {
        var id = 'roomscript-menu';
        var root = api.createWindow(id, d.title || 'Choix', 320);
        if (!root) return;
        root.style.cssText += ';display:flex;flex-direction:column;gap:6px;padding:10px';
        (d.options || []).forEach(function (label, i) {
            var b = button(label, i === (d.options.length - 1) && /annuler/i.test(label) ? 'habbo-btn-secondary' : 'habbo-btn-primary', function () {
                api.destroyWindow(id);
                send({ a: 'menu', id: d.id, i: i + 1, l: label });
            });
            b.style.cssText += ';white-space:normal;text-align:left;padding:6px 10px;font-size:13px';
            root.appendChild(b);
        });
    }

    // --- médias : images et sons envoyés par le serveur (jamais chargés depuis un autre site) -------------
    var MIME_OK = /^(image\/(png|jpeg|gif)|audio\/(mpeg|ogg|wav|mp4))$/;
    var media = {};            // clé → { h, url, waiters, asking, parts, got, err, errAt }
    var mediaAsk = [], mediaAskTimer = null;
    var idb = null, idbWait = null;

    function idbOpen(cb) {
        if (idb) return cb(idb);
        if (idbWait === false) return cb(null);
        if (idbWait) { idbWait.push(cb); return; }
        idbWait = [cb];
        var finished = false;
        var done = function (db) {
            if (finished) return;
            finished = true;
            var w = idbWait;
            idb = db;
            idbWait = db ? null : false;
            w.forEach(function (f) { try { f(db); } catch (e) { /* rien */ } });
        };
        // certains navigateurs (navigation privée, page locale) ne répondent jamais : on s'en passe
        setTimeout(function () { done(null); }, 1500);
        try {
            var r = window.indexedDB.open('roomscript-media', 1);
            r.onupgradeneeded = function () { r.result.createObjectStore('m'); };
            r.onsuccess = function () { done(r.result); };
            r.onerror = function () { done(null); };
            r.onblocked = function () { done(null); };
        } catch (e) {
            done(null);
        }
    }

    function idbGet(h, cb) {
        var answered = false;
        var once = function (v) {
            if (answered) return;
            answered = true;
            cb(v);
        };
        setTimeout(function () { once(null); }, 2500);
        idbOpen(function (db) {
            if (!db) return once(null);
            try {
                var q = db.transaction('m').objectStore('m').get(h);
                q.onsuccess = function () { once(q.result instanceof Blob ? q.result : null); };
                q.onerror = function () { once(null); };
            } catch (e) {
                once(null);
            }
        });
    }

    function idbPut(h, blob) {
        idbOpen(function (db) {
            if (!db) return;
            try { db.transaction('m', 'readwrite').objectStore('m').put(blob, h); } catch (e) { /* quota : tant pis */ }
        });
    }

    function flushAsk() {
        mediaAskTimer = null;
        while (mediaAsk.length) send({ a: 'media', k: mediaAsk.splice(0, 20) });
    }

    function mediaDone(e, url, err) {
        e.asking = false;
        var w = e.waiters;
        e.waiters = [];
        w.forEach(function (f) { try { f(url, err); } catch (x) { /* rien */ } });
    }

    function mediaReady(e, blob, h) {
        if (e.url) { try { URL.revokeObjectURL(e.url); } catch (x) { /* rien */ } }
        e.h = h;
        e.url = URL.createObjectURL(blob);
        e.err = null;
        mediaDone(e, e.url, null);
    }

    /** cb(url) quand le média est là, cb(null, erreur) sinon. ref = { m: clé, h: empreinte (si connue) } */
    function getMedia(ref, cb) {
        if (!ref || typeof ref.m !== 'string') return cb(null, 'aucun');
        var e = media[ref.m];
        if (e && e.url && (!ref.h || e.h === ref.h)) return cb(e.url);
        if (!e) e = media[ref.m] = { h: null, url: null, waiters: [], asking: false, parts: null, got: 0, err: null, errAt: 0 };
        if (e.err && !e.asking && Date.now() - e.errAt < 30000) return cb(null, e.err);
        e.waiters.push(cb);
        if (e.asking) return;
        e.asking = true;
        e.err = null;
        var ask = function () {
            mediaAsk.push(ref.m);
            if (!mediaAskTimer) mediaAskTimer = setTimeout(flushAsk, 40);
        };
        if (ref.h) {
            idbGet(ref.h, function (blob) {
                if (blob) mediaReady(e, blob, ref.h);
                else ask();
            });
        } else {
            ask();
        }
    }

    function onMediaMsg(d) {
        var e = media[d.k];
        if (!e || !e.asking) return;
        if (d.err) {
            e.err = String(d.err);
            e.errAt = Date.now();
            e.parts = null;
            mediaDone(e, null, e.err);
            return;
        }
        if (typeof d.n !== 'number' || d.n < 1 || d.n > 400 || typeof d.i !== 'number' || d.i < 0 || d.i >= d.n) return;
        if (!e.parts || e.parts.length !== d.n || e.ph !== d.h) {
            e.parts = new Array(d.n);
            e.ph = d.h;
            e.got = 0;
        }
        if (e.parts[d.i] == null) {
            e.parts[d.i] = String(d.s || '');
            e.got++;
        }
        if (e.got < d.n) return;
        var b64 = e.parts.join('');
        e.parts = null;
        try {
            var bin = atob(b64), arr = new Uint8Array(bin.length);
            for (var i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
            var blob = new Blob([arr], { type: MIME_OK.test(d.mime) ? d.mime : 'application/octet-stream' });
            if (typeof d.h === 'string') idbPut(d.h, blob);
            mediaReady(e, blob, d.h);
        } catch (x) {
            e.err = 'illisible';
            e.errAt = Date.now();
            mediaDone(e, null, e.err);
        }
    }

    // --- styles des panneaux et effets ------------------------------------------------------------
    var COLOR_OK = /^(#[0-9a-fA-F]{3,8}|[a-zA-Z]{3,20})$/;

    function col(c, dflt) {
        return typeof c === 'string' && COLOR_OK.test(c) ? c : dflt;
    }

    function injectStyles() {
        if (document.getElementById('roomscript-styles')) return;
        var st = document.createElement('style');
        st.id = 'roomscript-styles';
        st.textContent = [
            '@keyframes rs-pop{from{transform:scale(.85);opacity:0}to{transform:scale(1);opacity:1}}',
            '@keyframes rs-shake{0%,100%{transform:translate(0,0)}10%{transform:translate(-8px,3px)}20%{transform:translate(7px,-4px)}30%{transform:translate(-6px,-3px)}40%{transform:translate(6px,4px)}50%{transform:translate(-4px,2px)}60%{transform:translate(4px,-2px)}70%{transform:translate(-3px,1px)}80%{transform:translate(2px,-1px)}90%{transform:translate(-1px,1px)}}',
            '@keyframes rs-banner{0%{transform:translate(-50%,-50%) scale(.6);opacity:0}12%{transform:translate(-50%,-50%) scale(1.06);opacity:1}20%{transform:translate(-50%,-50%) scale(1)}85%{opacity:1}100%{transform:translate(-50%,-50%) scale(1);opacity:0}}',
            '.rs-panel button.rs-btn{cursor:pointer;border:0;border-radius:8px;padding:8px 12px;font:bold 13px/1.2 Ubuntu,Arial,sans-serif;color:#fff;box-shadow:0 2px 0 rgba(0,0,0,.35);transition:transform .08s,filter .15s}',
            '.rs-panel button.rs-btn:hover{filter:brightness(1.15)}',
            '.rs-panel button.rs-btn:active{transform:translateY(1px)}',
            '.rs-panel button.rs-wrap{cursor:pointer;background:none;border:0;padding:0;border-radius:12px;transition:transform .12s,box-shadow .12s;color:inherit;font:inherit}',
            '.rs-panel button.rs-wrap:hover{transform:translateY(-3px);box-shadow:0 0 0 3px rgba(255,230,120,.8)}',
            '.rs-panel button:disabled{opacity:.6;cursor:default}',
            '.rs-flip{perspective:700px}',
            '.rs-flip-in{position:relative;transition:transform .7s cubic-bezier(.2,.8,.2,1);transform-style:preserve-3d}',
            '.rs-face{backface-visibility:hidden;-webkit-backface-visibility:hidden}',
            '.rs-back{position:absolute;inset:0;transform:rotateY(180deg);backface-visibility:hidden;-webkit-backface-visibility:hidden;border-radius:10px;border:2px solid #c9a227;'
                + 'background:repeating-linear-gradient(45deg,#3b2a6b 0 10px,#2c1f52 10px 20px);display:flex;align-items:center;'
                + 'justify-content:center;font:bold 42px/1 Georgia,serif;color:#e8cf6a;text-shadow:0 2px 4px #000}'
        ].join('\n');
        document.head.appendChild(st);
    }

    // --- panneaux ---------------------------------------------------------------------------------
    var panels = {};   // id → { root, room }
    var panelZ = 480;

    function closePanel(id) {
        var p = panels[id];
        if (!p) return;
        delete panels[id];
        if (p.timer) clearInterval(p.timer);
        p.root.remove();
    }

    function closePanels(room) {
        Object.keys(panels).forEach(function (id) {
            if (room == null || panels[id].room === room) closePanel(id);
        });
    }

    var FONT = { petit: '12px', normal: '14px', grand: 'bold 18px', titre: 'bold 24px' };

    function mediaBox(ref, emoji, css, emojiSize) {
        var box = el('div', css + ';display:flex;align-items:center;justify-content:center;overflow:hidden');
        if (ref) {
            box.appendChild(el('span', 'font-size:22px;opacity:.5', '⏳'));
            getMedia(ref, function (url, err) {
                box.textContent = '';
                if (!url) {
                    box.appendChild(el('span', 'font-size:12px;opacity:.7;text-align:center', '🖼 ' + (err || 'indisponible')));
                    return;
                }
                var img = el('img', 'max-width:100%;max-height:100%;object-fit:contain;display:block');
                img.alt = '';
                img.draggable = false;
                img.src = url;
                box.appendChild(img);
            });
        } else if (emoji) {
            box.appendChild(el('span', 'font-size:' + (emojiSize || 56) + 'px;line-height:1', emoji));
        }
        return box;
    }

    var figureImgs = {};

    function renderFigure(f, cb) {
        if (figureImgs[f]) return cb(figureImgs[f].cloneNode());
        var use = function (res) {
            if (!res || !res.getImage) return;
            Promise.resolve(res.getImage()).then(function (img) {
                if (!img) return;
                figureImgs[f] = img;
                cb(img.cloneNode());
            }).catch(function () { /* rien */ });
        };
        try {
            var eng = api.getRoomEngine();
            var listener = { imageReady: function (r) { use(r); }, imageFailed: function () { /* rien */ } };
            var r = eng.getGenericRoomObjectImage('user', f, { x: 90, y: 0, z: 0 }, 64, listener, 0, null, null, -1, -1, 'std');
            if (r && r.data) use(r);
        } catch (e) { /* client sans rendu d'avatar : on garde l'icône */ }
    }

    function renderItem(it, ctx) {
        if (!it || typeof it.k !== 'string') return null;
        switch (it.k) {
            case 'ligne': {
                var size = typeof it.px === 'number' ? it.px + 'px' : (FONT[it.s] || FONT.normal);
                var d = el('div', 'font:' + size + '/1.35 Ubuntu,Arial,sans-serif;white-space:pre-wrap;word-break:break-word;'
                    + (it.s === 'titre' ? 'text-align:center;' : '') + 'color:' + col(it.c, 'inherit'), it.t || '');
                return d;
            }
            case 'carte': {
                var accent = col(it.c, '#8b7bff');
                var card = el('div', (ctx.inRow ? 'flex:0 1 128px;min-width:92px;' : '') + 'width:' + (ctx.inRow ? '128px' : '100%') + ';box-sizing:border-box;display:flex;flex-direction:column;'
                    + 'align-items:center;gap:6px;padding:8px;border-radius:10px;border:2px solid ' + accent + ';'
                    + 'background:linear-gradient(180deg,#3a3f5c,#24283a);box-shadow:0 4px 14px rgba(0,0,0,.45);text-align:center');
                card.className = 'rs-face';
                card.appendChild(mediaBox(it.img, it.e, 'width:100%;height:' + (ctx.inRow ? '120px' : '170px')
                    + ';border-radius:8px;background:rgba(0,0,0,.28)', ctx.inRow ? 52 : 72));
                card.appendChild(el('div', 'font:bold 15px/1.2 Ubuntu,Arial,sans-serif;color:' + accent, it.t || ''));
                if (it.d) card.appendChild(el('div', 'font:12px/1.35 Ubuntu,Arial,sans-serif;color:#d6d8e6;white-space:pre-wrap', it.d));
                if (!ctx.flip) return card;
                var outer = el('div', ctx.inRow ? 'flex:0 1 128px;min-width:92px' : 'width:100%');
                card.style.width = '100%';
                outer.className = 'rs-flip';
                var inner = el('div', 'transform:rotateY(180deg)');
                inner.className = 'rs-flip-in';
                var back = el('div', '', '?');
                back.className = 'rs-back';
                inner.append(card, back);
                outer.appendChild(inner);
                var delay = 350 + (ctx.flipN++) * 260;
                setTimeout(function () { inner.style.transform = 'rotateY(0deg)'; }, delay);
                return outer;
            }
            case 'image':
                return mediaBox(it.img, it.e, 'width:' + (it.w ? it.w + 'px' : '100%') + ';max-width:100%;min-height:40px;'
                    + (it.w ? '' : 'max-height:260px;') + 'margin:0 auto', 48);
            case 'bouton': {
                var b;
                if (it.in) {
                    b = el('button', '');
                    b.className = 'rs-wrap';
                    var inner2 = renderItem(it.in, ctx);
                    if (inner2) b.appendChild(inner2);
                } else {
                    b = el('button', 'background:' + col(it.c, '#4f7cff') + ';width:' + (ctx.inRow ? 'auto' : '100%'), it.t || '');
                    b.className = 'rs-btn';
                }
                b.type = 'button';
                b.addEventListener('click', function () { ctx.choose(it.n, it.l || it.t || ''); });
                ctx.buttons.push(b);
                return b;
            }
            case 'rangee': {
                var row = el('div', 'display:flex;flex-wrap:wrap;gap:8px;justify-content:center;align-items:stretch');
                var sub = Object.create(ctx);
                sub.inRow = true;
                (it.items || []).forEach(function (c) {
                    var e = renderItem(c, sub);
                    if (e) row.appendChild(e);
                });
                return row;
            }
            case 'jauge': {
                var r = it.m > 0 ? Math.max(0, Math.min(1, it.v / it.m)) : 0;
                var g = el('div', 'display:flex;flex-direction:column;gap:3px;min-width:120px;flex:1');
                var v = Math.round(it.v * 10) / 10, m = Math.round(it.m * 10) / 10;
                g.appendChild(el('div', 'font:bold 12px Ubuntu,Arial,sans-serif;display:flex;justify-content:space-between', ''));
                g.lastChild.append(el('span', '', it.t || ''), el('span', 'opacity:.8', v + ' / ' + m));
                var track = el('div', 'height:10px;background:#11131c;border:1px solid #000;border-radius:5px;overflow:hidden');
                track.appendChild(el('div', 'height:100%;width:' + Math.round(r * 100) + '%;background:' + col(it.c, barColor(r))));
                g.appendChild(track);
                return g;
            }
            case 'minuteur': {
                var end = Date.now() + (+it.s || 0) * 1000;
                var t = el('div', 'font:bold 22px/1 Ubuntu,Arial,sans-serif;text-align:center;letter-spacing:1px');
                var tick = function () {
                    var left = Math.max(0, Math.ceil((end - Date.now()) / 1000));
                    t.textContent = (it.t ? it.t + ' ' : '⏱ ') + Math.floor(left / 60) + ':' + ('0' + (left % 60)).slice(-2);
                    t.style.color = left <= 5 ? '#ff6b6b' : '#ffe27a';
                };
                tick();
                ctx.ticks.push(tick);
                return t;
            }
            case 'avatar': {
                var box = el('div', 'display:flex;flex-direction:column;align-items:center;gap:2px;min-width:64px');
                var holder = el('div', 'width:64px;height:112px;display:flex;align-items:flex-end;justify-content:center;font-size:40px', '👤');
                box.appendChild(holder);
                if (it.t) box.appendChild(el('div', 'font:bold 12px Ubuntu,Arial,sans-serif;max-width:120px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap', it.t));
                if (it.f) renderFigure(it.f, function (img) {
                    holder.textContent = '';
                    img.style.cssText = 'max-width:64px;max-height:112px';
                    holder.appendChild(img);
                });
                return box;
            }
        }
        return null;
    }

    function showPanel(d) {
        if (typeof d.id !== 'string') return;
        closePanel(d.id);
        if (d.close || d.room !== currentRoomId()) return;
        injectStyles();
        var opts = {};
        (d.opts || []).forEach(function (o) { opts[o] = true; });
        var width = opts.large ? 560 : opts.etroit ? 260 : 380;
        var wrap = el('div', 'position:fixed;inset:0;z-index:' + (++panelZ) + ';display:flex;justify-content:center;padding:70px 10px 90px;'
            + 'box-sizing:border-box;align-items:' + (opts.haut ? 'flex-start' : opts.bas ? 'flex-end' : 'center') + ';'
            + (opts.modal ? 'background:rgba(0,0,0,.45);pointer-events:auto' : 'pointer-events:none'));
        var box = el('div', 'pointer-events:auto;width:' + width + 'px;max-width:100%;max-height:100%;display:flex;flex-direction:column;'
            + 'background:linear-gradient(180deg,#2d3149,#1b1e2e);color:#f2f2f7;border:2px solid rgba(255,255,255,.2);border-radius:12px;'
            + 'box-shadow:0 12px 40px rgba(0,0,0,.6);font:14px/1.35 Ubuntu,Arial,sans-serif;animation:rs-pop .18s ease-out');
        box.className = 'rs-panel';
        var head = el('div', 'display:flex;align-items:center;gap:8px;padding:8px 10px;border-bottom:1px solid rgba(255,255,255,.12);cursor:move;user-select:none');
        head.appendChild(el('div', 'flex:1;font:bold 15px/1.2 Ubuntu,Arial,sans-serif;text-align:center', d.title || ''));
        var choose = function (n, label) {
            if (!panels[d.id] || panels[d.id].root !== wrap) return;
            send({ a: 'menu', id: d.id, i: n, l: String(label).slice(0, 200) });
            if (!opts.garder) closePanel(d.id);
            else ctx.buttons.forEach(function (b) {
                b.disabled = true;
                setTimeout(function () { b.disabled = false; }, 400);
            });
        };
        if (!opts.fixe) {
            var x = el('button', 'background:none;border:0;color:#fff;font:bold 18px/1 Arial;cursor:pointer;padding:0 4px;opacity:.8', '×');
            x.type = 'button';
            x.title = 'Fermer';
            x.addEventListener('mousedown', function (e) { e.stopPropagation(); });
            x.addEventListener('click', function () { choose(0, 'fermer'); closePanel(d.id); });
            head.appendChild(x);
        }
        var body = el('div', 'display:flex;flex-direction:column;gap:8px;padding:10px;overflow:auto');
        var ctx = { inRow: false, flip: !!opts.retourner, flipN: 0, buttons: [], ticks: [], choose: choose };
        (d.items || []).forEach(function (it) {
            var e = renderItem(it, ctx);
            if (e) body.appendChild(e);
        });
        box.append(head, body);
        wrap.appendChild(box);
        // déplacer le panneau en tirant son titre
        var dx = 0, dy = 0;
        head.addEventListener('mousedown', function (e) {
            var sx = e.clientX - dx, sy = e.clientY - dy;
            var move = function (ev) {
                dx = ev.clientX - sx;
                dy = ev.clientY - sy;
                box.style.transform = 'translate(' + dx + 'px,' + dy + 'px)';
            };
            var up = function () {
                document.removeEventListener('mousemove', move);
                document.removeEventListener('mouseup', up);
            };
            document.addEventListener('mousemove', move);
            document.addEventListener('mouseup', up);
        });
        // les touches tapées dans un panneau ne font pas marcher l'avatar
        ['keydown', 'keyup', 'keypress'].forEach(function (t) { box.addEventListener(t, function (e) { e.stopPropagation(); }); });
        document.body.appendChild(wrap);
        var p = { root: wrap, room: d.room, timer: null };
        if (ctx.ticks.length) p.timer = setInterval(function () { ctx.ticks.forEach(function (f) { f(); }); }, 250);
        panels[d.id] = p;
    }

    // --- voile, flash, secousse, bannière -----------------------------------------------------------
    var veilEl = null, veilKey = '', overlayVeilKey = '', bannerEl = null, bannerTimer = null;

    function setVeil(v) {
        var key = v ? JSON.stringify([v.c, v.o]) : '';
        var fade = v && typeof v.fade === 'number' ? v.fade : 1;
        if (key === veilKey) return;
        veilKey = key;
        if (!veilEl || !document.body.contains(veilEl)) {
            veilEl = el('div', 'position:fixed;inset:0;z-index:35;pointer-events:none;opacity:0');
            document.body.appendChild(veilEl);
        }
        veilEl.style.transition = 'opacity ' + fade + 's ease, background-color ' + fade + 's ease';
        if (v) veilEl.style.backgroundColor = col(v.c, '#000');
        // reflow pour que la transition parte
        void veilEl.offsetWidth;
        veilEl.style.opacity = v ? String(Math.max(0, Math.min(1, +v.o || 0))) : '0';
    }

    function flash(c, d) {
        var f = el('div', 'position:fixed;inset:0;z-index:41;pointer-events:none;opacity:.85;background:' + col(c, '#fff')
            + ';transition:opacity ' + (d || 0.5) + 's ease-out');
        document.body.appendChild(f);
        requestAnimationFrame(function () { requestAnimationFrame(function () { f.style.opacity = '0'; }); });
        setTimeout(function () { f.remove(); }, (d || 0.5) * 1000 + 100);
    }

    function shake(force) {
        injectStyles();
        var target = null, best = 0;
        if (v3.on && win3) { target = win3; best = Infinity; hurt3 = 18; }
        if (!target) document.querySelectorAll('canvas').forEach(function (c) {
            var a = c.clientWidth * c.clientHeight;
            if (a > best) { best = a; target = c; }
        });
        if (!target) return;
        var ms = 250 + 150 * (force || 2);
        target.style.animation = 'none';
        void target.offsetWidth;
        target.style.animation = 'rs-shake ' + ms + 'ms linear';
        setTimeout(function () { target.style.animation = ''; }, ms + 50);
    }

    function banner(text, secs, c) {
        injectStyles();
        if (bannerEl) bannerEl.remove();
        if (bannerTimer) clearTimeout(bannerTimer);
        bannerEl = el('div', 'position:fixed;left:50%;top:22%;z-index:650;pointer-events:none;white-space:pre;text-align:center;'
            + 'font:bold 46px/1.15 Georgia,"Times New Roman",serif;letter-spacing:2px;color:' + col(c, '#fff3c4') + ';'
            + 'text-shadow:0 0 18px rgba(0,0,0,.9),0 3px 6px #000;animation:rs-banner ' + secs + 's ease forwards', text);
        document.body.appendChild(bannerEl);
        var mine = bannerEl;
        bannerTimer = setTimeout(function () { mine.remove(); if (bannerEl === mine) bannerEl = null; }, secs * 1000 + 100);
    }

    // --- sons et musique ------------------------------------------------------------------------------
    var muted = false;
    try { muted = window.localStorage.getItem('roomscript-muted') === '1'; } catch (e) { /* rien */ }
    var music = null, musicKey = '', overlayMusicKey = '', sounds = [], blocked = false, soundBtn = null;

    function volumeOf(a) {
        return muted ? 0 : Math.max(0, Math.min(1, a.rsVolume || 0));
    }

    function tryPlay(a) {
        var p;
        try { p = a.play(); } catch (e) { p = null; }
        if (p && p.catch) p.catch(function (err) {
            if (err && err.name === 'NotAllowedError') { blocked = true; showSoundBtn(); }
        });
    }

    function showSoundBtn() {
        if (!soundBtn || !document.body.contains(soundBtn)) {
            soundBtn = el('button', 'position:fixed;right:14px;bottom:86px;z-index:475;border:2px solid rgba(255,255,255,.3);border-radius:18px;'
                + 'background:rgba(20,22,34,.85);color:#fff;font:bold 13px Ubuntu,Arial,sans-serif;padding:6px 12px;cursor:pointer');
            soundBtn.type = 'button';
            soundBtn.addEventListener('click', function () {
                if (blocked) {
                    blocked = false;
                    if (music) tryPlay(music);
                } else {
                    muted = !muted;
                    try { window.localStorage.setItem('roomscript-muted', muted ? '1' : '0'); } catch (e) { /* rien */ }
                    if (music) music.volume = volumeOf(music);
                    sounds.forEach(function (s) { s.volume = volumeOf(s); });
                }
                showSoundBtn();
            });
            document.body.appendChild(soundBtn);
        }
        soundBtn.textContent = blocked ? '🔊 Activer le son' : muted ? '🔇' : '🔊';
        soundBtn.title = blocked ? 'Ton navigateur attend un clic pour jouer le son' : muted ? 'Remettre le son' : 'Couper le son';
    }

    function hideSoundBtn() {
        if (soundBtn) soundBtn.remove();
        soundBtn = null;
    }

    // le premier clic dans la page débloque le son (règle des navigateurs)
    document.addEventListener('pointerdown', function () {
        if (!blocked) return;
        blocked = false;
        if (music) tryPlay(music);
        if (soundBtn) showSoundBtn();
    }, true);

    function playSound(d) {
        var room = d.room;
        if (d.snd && d.snd.k) { kit(d.snd.k, typeof d.v === 'number' ? d.v : 0.8); return; }
        getMedia(d.snd, function (url) {
            if (!url || currentRoomId() !== room) return;
            var a = new Audio(url);
            a.rsVolume = typeof d.v === 'number' ? d.v : 1;
            a.volume = volumeOf(a);
            sounds.push(a);
            while (sounds.length > 8) sounds.shift().pause();
            a.addEventListener('ended', function () {
                var i = sounds.indexOf(a);
                if (i >= 0) sounds.splice(i, 1);
            });
            tryPlay(a);
            showSoundBtn();
        });
    }

    function fadeOut(a) {
        var v = a.volume;
        var t = setInterval(function () {
            v -= 0.08;
            if (v <= 0) {
                clearInterval(t);
                a.pause();
                return;
            }
            a.volume = v;
        }, 60);
    }

    function setMusic(d) {
        if (d && d.snd && d.snd.k) d = null; // les sons du kit ne sont pas des musiques
        var key = d && d.snd ? JSON.stringify([d.snd.m, d.v]) : '';
        if (key === musicKey) return;
        musicKey = key;
        if (music) {
            fadeOut(music);
            music = null;
        }
        if (!key) return;
        var room = d.room;
        getMedia(d.snd, function (url) {
            if (!url || musicKey !== key || currentRoomId() !== room) return;
            var a = new Audio(url);
            a.loop = true;
            a.rsVolume = typeof d.v === 'number' ? d.v : 1;
            a.volume = 0;
            music = a;
            tryPlay(a);
            var target = volumeOf(a), v = 0;
            var t = setInterval(function () {
                if (music !== a) { clearInterval(t); return; }
                v = Math.min(volumeOf(a), v + 0.05);
                a.volume = v;
                if (v >= target || muted) clearInterval(t);
            }, 80);
            showSoundBtn();
        });
    }

    function stopSounds() {
        sounds.forEach(function (s) { s.pause(); });
        sounds = [];
        musicKey = '';
        if (music) fadeOut(music);
        music = null;
        hideSoundBtn();
    }

    function onFx2(d) {
        if (d.room !== currentRoomId()) return;
        switch (d.kind) {
            case 'voile': setVeil(d.off ? null : d); break;
            case 'flash': flash(d.c, d.d); if (v3.on && /^#?f{1,2}0{2,4}$/i.test(String(d.c).replace('#', '')) ) hurt3 = 18; break;
            case 'secouer': shake(d.f); break;
            case 'banniere': banner(String(d.x || ''), Math.max(0.5, Math.min(30, +d.d || 3)), d.c); break;
            case 'son': playSound(d); break;
            case 'musique': setMusic(d.off ? null : d); break;
            case 'part': onParticles(d); break;
            case 'meteo': setWeather(d.off ? null : d); break;
        }
    }

    /** Le script s'arrête ou le joueur change de room : tout ce qu'il affichait disparaît. */
    function resetFx(room) {
        sprClear();
        setDark(null, []);
        onDoom({ t: 'doom', on: false, s: 0 });
        setScreen3(null);
        fermer3();
        w3 = null;
        o3 = {};
        p3 = {};
        parts = [];
        emitters = [];
        setWeather(null);
        overlayWeatherKey = '';
        closePanels(room);
        setVeil(null);
        overlayVeilKey = '';
        overlayMusicKey = '';
        stopSounds();
        if (bannerEl) bannerEl.remove();
        bannerEl = null;
    }

    var watchedRoom = null;
    setInterval(function () {
        var r = currentRoomId();
        if (watchedRoom !== null && r !== watchedRoom) resetFx(null);
        watchedRoom = r;
    }, 500);

    // --- sprites : des images posées sur les cases, dessinées ici (le serveur n'envoie que ceux que ce joueur voit) ---
    var spr = {};              // id → { el, x, y, z, fx, fy, fz, t0, dur, size, key }
    var sprLayer = null, sprLooping = false, sprLastClick = 0;

    function sprEnsureLayer() {
        if (sprLayer && document.body.contains(sprLayer)) return;
        sprLayer = el('div', 'position:fixed;left:0;top:0;width:0;height:0;z-index:34;pointer-events:none');
        document.body.appendChild(sprLayer);
    }

    function sprPos(s, now) {
        var k = s.dur > 0 ? Math.min(1, (now - s.t0) / (s.dur * 1000)) : 1;
        return { x: s.fx + (s.x - s.fx) * k, y: s.fy + (s.y - s.fy) * k, z: s.fz + (s.z - s.fz) * k };
    }

    function sprContent(s, d) {
        var key = d.img ? 'm:' + d.img.m + ':' + (d.img.h || '') : 'e:' + (d.e || '');
        if (key === s.key) return;
        s.key = key;
        s.el.textContent = '';
        s.kind = !d.img ? kindOf(d.e) : null;
        if (s.kind) {
            // une créature ou un objet dessiné et animé par le moteur
            s.cv = el('canvas', 'display:block;width:100%;height:auto;pointer-events:none');
            s.el.appendChild(s.cv);
            s.isImg = true;
            return;
        }
        s.cv = null;
        if (d.img) {
            var img = el('img', 'width:100%;height:auto;display:block;pointer-events:none;user-select:none');
            img.alt = '';
            img.draggable = false;
            s.el.appendChild(img);
            getMedia(d.img, function (url) {
                if (url && s.key === key) img.src = url;
            });
            s.isImg = true;
        } else {
            s.el.appendChild(el('span', 'display:block;line-height:1;white-space:nowrap;text-shadow:0 2px 3px rgba(0,0,0,.5);pointer-events:none', d.e || ''));
            s.isImg = false;
        }
    }

    function sprRemove(id) {
        var s = spr[id];
        if (!s) return;
        s.el.remove();
        delete spr[id];
    }

    function sprClear() {
        Object.keys(spr).forEach(sprRemove);
    }

    function onSpr(d) {
        if (d.room !== currentRoomId()) return;
        sprEnsureLayer();
        if (d.reset) sprClear();
        (d.del || []).forEach(function (id) { sprRemove(id); });
        var now = performance.now();
        (d.up || []).forEach(function (u) {
            if (typeof u.i !== 'number' || typeof u.x !== 'number' || typeof u.y !== 'number') return;
            var s = spr[u.i];
            if (!s) {
                s = spr[u.i] = { el: el('div', 'position:fixed;left:0;top:0;transform:translate(-50%,-100%);display:none'),
                    x: u.x, y: u.y, z: +u.z || 0, fx: u.x, fy: u.y, fz: +u.z || 0, t0: now, dur: 0, key: null };
                s.el.addEventListener('click', function (e) {
                    e.stopPropagation();
                    var t = Date.now();
                    if (!s.click || t - sprLastClick < 120) return;
                    sprLastClick = t;
                    send({ a: 'sprite', i: u.i });
                });
                s.el.addEventListener('mousedown', function (e) { if (s.click) e.stopPropagation(); });
                sprLayer.appendChild(s.el);
            } else if (s.x !== u.x || s.y !== u.y || s.z !== (+u.z || 0)) {
                var p = sprPos(s, now);
                s.fx = p.x;
                s.fy = p.y;
                s.fz = p.z;
                s.t0 = now;
            }
            s.x = u.x;
            s.y = u.y;
            s.z = +u.z || 0;
            s.dur = Math.max(0, Math.min(30, +u.d || 0));
            if (!s.dur) { s.fx = s.x; s.fy = s.y; s.fz = s.z; }
            s.size = Math.max(0.2, Math.min(4, +u.s || 1));
            s.click = !!u.c;
            s.el.style.pointerEvents = s.click ? 'auto' : 'none';
            s.el.style.cursor = s.click ? 'pointer' : 'default';
            sprContent(s, u);
        });
        if (!sprLooping && Object.keys(spr).length) {
            sprLooping = true;
            requestAnimationFrame(sprFrame);
        }
    }

    // la case (x, y, z) → le point de l'écran, comme le moteur de la room le calcule pour ses objets
    function tileToScreen(geo, canvas, scale, x, y, z) {
        var p = geo.getScreenPoint({ x: x, y: y, z: z });
        if (!p) return null;
        var cw = canvas.isFlipped ? -canvas.width : canvas.width;
        var ch = canvas.isFlipped ? -canvas.height : canvas.height;
        return {
            x: Math.round(p.x) * scale + Math.round(cw / 2) + (canvas.screenOffsetX || 0),
            y: Math.round(p.y) * scale + Math.round(ch / 2) + (canvas.screenOffsetY || 0)
        };
    }

    function sprFrame() {
        var ids = Object.keys(spr);
        var roomId = currentRoomId();
        if (!ids.length || roomId !== overlay.room) {
            sprLooping = false;
            return;
        }
        var geo = null, canvas = null, scale = 1;
        try {
            var eng = api.getRoomEngine();
            geo = eng.getRoomInstanceGeometry(roomId, 1);
            canvas = eng.getRoomInstanceRenderingCanvas(roomId, 1);
            if (canvas) {
                if (typeof eng.getCanvasTransformScale === 'function') scale = eng.getCanvasTransformScale(canvas);
                else if (typeof canvas.scale === 'number') scale = canvas.scale;
            }
        } catch (e) {
            geo = null;
        }
        var now = performance.now();
        var abs = Math.abs(scale) || 1;
        ids.forEach(function (id) {
            var s = spr[id];
            var pt = null;
            if (geo && canvas) {
                var p = sprPos(s, now);
                try { pt = tileToScreen(geo, canvas, scale, p.x, p.y, p.z); } catch (e) { pt = null; }
                if (pt) s.depth = p.x + p.y;
            }
            if (!pt) {
                s.el.style.display = 'none';
                return;
            }
            s.el.style.display = 'block';
            s.ax = Math.round(pt.x);
            s.ay = Math.round(pt.y + 10 * abs);
            s.el.style.left = s.ax + 'px';
            s.el.style.top = s.ay + 'px';
            s.el.style.zIndex = String(Math.round(s.depth * 10) + 1000);
            if (s.kind && s.cv) {
                var kimg = kindImage(s.kind, now + (+id) * 37);
                if (s.cv.width !== kimg.width || s.cv.height !== kimg.height) { s.cv.width = kimg.width; s.cv.height = kimg.height; }
                var kc2 = s.cv.getContext('2d');
                kc2.clearRect(0, 0, s.cv.width, s.cv.height);
                kc2.drawImage(kimg, 0, 0);
                s.el.style.width = Math.round(kimg.width * s.size * abs) + 'px';
            } else if (s.isImg) s.el.style.width = Math.round(64 * s.size * abs) + 'px';
            else s.el.style.fontSize = Math.round(40 * s.size * abs) + 'px';
        });
        requestAnimationFrame(sprFrame);
    }

    // le cadre d'un sprite, d'après sa position (ancré en bas au centre) et sa taille affichée
    function sprRect(id) {
        var s = spr[id];
        if (!s || s.el.style.display === 'none' || typeof s.ax !== 'number') return null;
        var w = s.el.offsetWidth, h = s.el.offsetHeight;
        return { x: s.ax - w / 2, y: s.ay - h, width: w, height: h };
    }

    // --- particules : calculées ici, dans le navigateur (le script n'envoie que « tel effet, à tel endroit ») ------
    var PMAX = 1500;
    var parts = [], emitters = [], weather = null, weatherKey = '', overlayWeatherKey = '';
    var pCanvas = null, pCtx = null, pLooping = false, pW = 0, pH = 0;
    var FEU = ['#fff3b0', '#ffd54a', '#ff8c1a', '#ff3d00'];
    var CONFETTIS = ['#ff6b6b', '#ffe066', '#7ee787', '#6cb6ff', '#c77dff', '#ff9ff3'];

    function pEnsure() {
        if (pCanvas && document.body.contains(pCanvas)) return;
        pCanvas = el('canvas', 'position:fixed;left:0;top:0;width:100vw;height:100vh;z-index:37;pointer-events:none');
        document.body.appendChild(pCanvas);
        pCtx = pCanvas.getContext('2d');
        pW = pH = 0;
    }

    function rnd(a, b) { return a + Math.random() * (b - a); }
    function pick(l) { return l[Math.floor(Math.random() * l.length)]; }

    // le point de l'écran d'une case (x, y, z) ou d'un objet (« catégorie:id »)
    function pAnchor(src) {
        if (src.k) {
            var p = src.k.split(':');
            var r = null;
            try { r = p[0] === '-1' ? sprRect(p[1]) : api.getRoomEngine().getRoomObjectBoundingRectangle(overlay.room, +p[1], +p[0], 1); } catch (e) { r = null; }
            return r ? { x: r.x + r.width / 2, y: r.y + r.height * 0.45, s: 1 } : null;
        }
        try {
            var eng = api.getRoomEngine(), id = overlay.room;
            var geo = eng.getRoomInstanceGeometry(id, 1), c = eng.getRoomInstanceRenderingCanvas(id, 1);
            if (!geo || !c) return null;
            var sc = typeof eng.getCanvasTransformScale === 'function' ? eng.getCanvasTransformScale(c) : (c.scale || 1);
            var pt = tileToScreen(geo, c, sc, src.x, src.y, src.z || 0);
            return pt ? { x: pt.x, y: pt.y, s: Math.abs(sc) || 1 } : null;
        } catch (e) {
            return null;
        }
    }

    function pAdd(p) {
        if (parts.length >= PMAX) parts.shift();
        p.age = 0;
        parts.push(p);
    }

    // une particule de l'effet « e » au point a (s : échelle du zoom)
    function pSpawn(e, a, col, i, n) {
        var s = a.s, ang, sp;
        switch (e) {
            case 'explosion':
                ang = rnd(0, Math.PI * 2); sp = rnd(1.5, 7) * s;
                pAdd({ x: a.x, y: a.y, vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp - 1.5 * s, g: 0.06 * s, dr: 0.96, life: rnd(35, 70),
                    r: rnd(2, 6) * s, c: col || pick(FEU), add: true, shrink: true });
                break;
            case 'etincelles':
                ang = rnd(-Math.PI, 0); sp = rnd(2, 6) * s;
                pAdd({ x: a.x, y: a.y, vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp, g: 0.18 * s, dr: 0.98, life: rnd(25, 50),
                    r: rnd(1.2, 2.6) * s, c: col || '#ffd54a', add: true, trail: true });
                break;
            case 'fumee':
                pAdd({ x: a.x + rnd(-6, 6) * s, y: a.y, vx: rnd(-0.3, 0.3) * s, vy: rnd(-1.2, -0.5) * s, g: 0, dr: 0.99, life: rnd(60, 110),
                    r: rnd(5, 9) * s, grow: 0.25 * s, c: col || '#8a8f99', alpha: 0.35 });
                break;
            case 'feu':
                pAdd({ x: a.x + rnd(-8, 8) * s, y: a.y + 6 * s, vx: rnd(-0.4, 0.4) * s, vy: rnd(-2.2, -1) * s, g: -0.02 * s, dr: 0.97,
                    life: rnd(25, 45), r: rnd(3, 7) * s, c: col || null, fire: true, add: true, shrink: true });
                break;
            case 'confettis':
                ang = rnd(-Math.PI * 0.9, -Math.PI * 0.1); sp = rnd(3, 8) * s;
                pAdd({ x: a.x, y: a.y, vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp, g: 0.12 * s, dr: 0.97, life: rnd(70, 120),
                    w: rnd(4, 8) * s, h: rnd(2, 4) * s, rot: rnd(0, 6), vr: rnd(-0.3, 0.3), c: col || pick(CONFETTIS), rect: true, sway: 0.6 * s });
                break;
            case 'coeurs':
            case 'etoiles':
                ang = rnd(0, Math.PI * 2); sp = rnd(0.5, 2.5) * s;
                pAdd({ x: a.x + rnd(-10, 10) * s, y: a.y, vx: e === 'etoiles' ? Math.cos(ang) * sp : rnd(-0.5, 0.5) * s,
                    vy: e === 'etoiles' ? Math.sin(ang) * sp : rnd(-1.6, -0.7) * s, g: 0, dr: 0.98, life: rnd(50, 90),
                    glyph: e === 'coeurs' ? '❤' : '✦', size: rnd(10, 18) * s, c: col || (e === 'coeurs' ? '#ff5c8a' : '#fff3a0'),
                    rot: 0, vr: e === 'etoiles' ? rnd(-0.1, 0.1) : 0, sway: e === 'coeurs' ? 0.8 * s : 0, twinkle: e === 'etoiles' });
                break;
            case 'bulles':
                pAdd({ x: a.x + rnd(-12, 12) * s, y: a.y, vx: 0, vy: rnd(-1.6, -0.6) * s, g: 0, dr: 1, life: rnd(60, 110),
                    r: rnd(3, 8) * s, c: col || '#9fe3ff', ring: true, sway: 0.7 * s });
                break;
            case 'magie':
                pAdd({ cx: a, ang: (i / Math.max(1, n)) * Math.PI * 2 + rnd(0, 0.5), rad: rnd(8, 22) * s, vy: rnd(-1.2, -0.5) * s, oy: 0,
                    life: rnd(50, 80), r: rnd(1.5, 3.5) * s, c: col || pick(['#c77dff', '#7fdcff', '#ffffff']), add: true, orbit: true });
                break;
            case 'eclaboussures':
                ang = rnd(-Math.PI * 0.95, -Math.PI * 0.05); sp = rnd(2, 6) * s;
                pAdd({ x: a.x, y: a.y, vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp, g: 0.25 * s, dr: 0.98, life: rnd(30, 55),
                    r: rnd(1.5, 3.5) * s, c: col || '#c0392b' });
                break;
        }
    }

    var P_DEFAUT = { explosion: [70, 0], etincelles: [40, 0], fumee: [25, 1.5], feu: [40, 2], confettis: [90, 0], coeurs: [12, 1.2],
        bulles: [14, 1.5], etoiles: [24, 0], magie: [36, 1.5], eclaboussures: [30, 0] };

    function onParticles(d) {
        if (!P_DEFAUT[d.e]) return;
        pEnsure();
        var def = P_DEFAUT[d.e];
        var n = Math.max(1, Math.min(200, +d.n || def[0]));
        var dur = +d.d || def[1];
        var src = d.k ? { k: String(d.k) } : { x: +d.x, y: +d.y, z: +d.z || 0 };
        var col = typeof d.c === 'string' && COLOR_OK.test(d.c) ? d.c : null;
        if (dur > 0) {
            // un émetteur : les particules sortent pendant « dur » secondes, en suivant la cible si elle bouge
            emitters.push({ src: src, e: d.e, col: col, until: performance.now() + Math.min(10, dur) * 1000, perFrame: n / (Math.min(10, dur) * 60), acc: 0, i: 0, n: n });
        } else {
            var a = pAnchor(src);
            if (a) for (var i = 0; i < n; i++) pSpawn(d.e, a, col, i, n);
        }
        pStart();
    }

    function setWeather(w) {
        var key = w ? w.e + ':' + w.i : '';
        if (key === weatherKey) return;
        weatherKey = key;
        weather = w ? { e: w.e, i: Math.max(1, Math.min(3, +w.i || 2)) } : null;
        if (weather) { pEnsure(); pStart(); }
    }

    function pWeatherSpawn() {
        if (!weather) return;
        var rate = { neige: 1.2, pluie: 4, feuilles: 0.25, petales: 0.3 }[weather.e] * weather.i;
        var k = Math.floor(rate) + (Math.random() < rate % 1 ? 1 : 0);
        for (var i = 0; i < k; i++) {
            var x = rnd(-50, pW + 50);
            if (weather.e === 'neige') pAdd({ x: x, y: -10, vx: rnd(-0.3, 0.3), vy: rnd(0.6, 1.6), g: 0, dr: 1, life: 900, r: rnd(1.2, 3.2), c: '#ffffff', alpha: 0.85, sway: 0.5, sky: true });
            else if (weather.e === 'pluie') pAdd({ x: x, y: -20, vx: -1.2, vy: rnd(9, 13), g: 0, dr: 1, life: 200, len: rnd(8, 14), c: '#9ec9ff', alpha: 0.55, streak: true, sky: true });
            else pAdd({ x: x, y: -20, vx: rnd(-0.6, 0.2), vy: rnd(0.7, 1.4), g: 0, dr: 1, life: 1200, glyph: weather.e === 'feuilles' ? pick(['🍂', '🍁']) : '🌸',
                size: rnd(12, 20), rot: rnd(0, 6), vr: rnd(-0.04, 0.04), sway: 1.2, sky: true });
        }
    }

    function pStart() {
        if (pLooping) return;
        pLooping = true;
        requestAnimationFrame(pFrame);
    }

    function pFrame() {
        if (!pCanvas || currentRoomId() !== overlay.room) {
            parts = []; emitters = [];
            if (pCtx) pCtx.clearRect(0, 0, pW, pH);
            pLooping = false;
            return;
        }
        var dpr = window.devicePixelRatio || 1;
        var w = window.innerWidth, h = window.innerHeight;
        if (w !== pW || h !== pH) {
            pW = w; pH = h;
            pCanvas.width = Math.round(w * dpr);
            pCanvas.height = Math.round(h * dpr);
        }
        var now = performance.now();
        // les émetteurs
        for (var ei = emitters.length - 1; ei >= 0; ei--) {
            var em = emitters[ei];
            if (now > em.until) { emitters.splice(ei, 1); continue; }
            var a = pAnchor(em.src);
            if (!a) continue;
            em.acc += em.perFrame;
            while (em.acc >= 1) { pSpawn(em.e, a, em.col, em.i++, em.n); em.acc -= 1; }
        }
        pWeatherSpawn();
        var ctx = pCtx;
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        ctx.clearRect(0, 0, pW, pH);
        for (var i = parts.length - 1; i >= 0; i--) {
            var p = parts[i];
            p.age++;
            if (p.age > p.life || (p.sky && p.y > pH + 30)) { parts.splice(i, 1); continue; }
            var k = p.age / p.life;
            if (p.orbit) {
                p.ang += 0.12;
                p.oy += p.vy;
                var c0 = p.cx;
                p.x = c0.x + Math.cos(p.ang) * p.rad * (1 - k * 0.5);
                p.y = c0.y + p.oy + Math.sin(p.ang) * p.rad * 0.4;
            } else {
                p.vy += p.g || 0;
                p.vx *= p.dr || 1;
                p.vy *= p.dr || 1;
                p.x += p.vx + (p.sway ? Math.sin((p.age + i) * 0.07) * p.sway * 0.4 : 0);
                p.y += p.vy;
            }
            if (p.vr) p.rot += p.vr;
            if (p.grow) p.r += p.grow;
            var alpha = (p.alpha || 1) * (p.sky ? 1 : (k < 0.15 ? k / 0.15 : 1 - Math.max(0, (k - 0.5) / 0.5)));
            if (p.twinkle) alpha *= 0.6 + 0.4 * Math.sin(p.age * 0.4 + i);
            ctx.globalAlpha = Math.max(0, Math.min(1, alpha));
            ctx.globalCompositeOperation = p.add ? 'lighter' : 'source-over';
            var col = p.c;
            if (p.fire && !p.c) col = k < 0.3 ? '#fff3b0' : k < 0.55 ? '#ffd54a' : k < 0.8 ? '#ff8c1a' : '#ff3d00';
            var r = p.shrink ? p.r * (1 - k * 0.8) : p.r;
            if (p.glyph) {
                ctx.save();
                ctx.translate(p.x, p.y);
                if (p.rot) ctx.rotate(p.rot);
                ctx.font = Math.round(p.size) + 'px "Segoe UI Symbol","Apple Color Emoji",sans-serif';
                ctx.textAlign = 'center';
                ctx.textBaseline = 'middle';
                ctx.fillStyle = col || '#fff';
                ctx.fillText(p.glyph, 0, 0);
                ctx.restore();
            } else if (p.rect) {
                ctx.save();
                ctx.translate(p.x, p.y);
                ctx.rotate(p.rot);
                ctx.fillStyle = col;
                ctx.fillRect(-p.w / 2, -p.h / 2 * Math.abs(Math.cos(p.age * 0.15)), p.w, p.h * Math.abs(Math.cos(p.age * 0.15)) + 0.5);
                ctx.restore();
            } else if (p.streak) {
                ctx.strokeStyle = col;
                ctx.lineWidth = 1.2;
                ctx.beginPath();
                ctx.moveTo(p.x, p.y);
                ctx.lineTo(p.x - p.vx * 1.2, p.y - p.len);
                ctx.stroke();
            } else if (p.ring) {
                ctx.strokeStyle = col;
                ctx.lineWidth = 1.2;
                ctx.beginPath();
                ctx.arc(p.x, p.y, Math.max(0.5, r), 0, Math.PI * 2);
                ctx.stroke();
            } else {
                if (p.trail) {
                    ctx.strokeStyle = col;
                    ctx.lineWidth = Math.max(0.5, r);
                    ctx.beginPath();
                    ctx.moveTo(p.x, p.y);
                    ctx.lineTo(p.x - p.vx * 2, p.y - p.vy * 2);
                    ctx.stroke();
                }
                ctx.fillStyle = col;
                ctx.beginPath();
                ctx.arc(p.x, p.y, Math.max(0.3, r), 0, Math.PI * 2);
                ctx.fill();
            }
        }
        ctx.globalAlpha = 1;
        ctx.globalCompositeOperation = 'source-over';
        if (parts.length || emitters.length || weather) {
            requestAnimationFrame(pFrame);
        } else {
            pLooping = false;
        }
    }

    // --- sons du kit (« kit:tir ») : fabriqués par le navigateur, sans fichier ------------------------
    var actx = null;
    function audioCtx() {
        if (!actx) {
            var AC = window.AudioContext || window.webkitAudioContext;
            if (!AC) return null;
            actx = new AC();
        }
        if (actx.state === 'suspended') { actx.resume().catch(function () { /* rien */ }); }
        return actx;
    }

    function bruit(ac, dur) {
        var b = ac.createBuffer(1, Math.max(1, Math.floor(ac.sampleRate * dur)), ac.sampleRate);
        var d = b.getChannelData(0);
        for (var i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
        var s = ac.createBufferSource();
        s.buffer = b;
        return s;
    }

    function kit(nom, vol) {
        if (muted) return;
        var ac = audioCtx();
        if (!ac) return;
        if (ac.state !== 'running') { blocked = true; showSoundBtn(); }
        var t = ac.currentTime, out = ac.createGain();
        out.gain.value = Math.max(0, Math.min(1, vol == null ? 0.8 : vol)) * 0.5;
        out.connect(ac.destination);
        var env = function (node, a, d, peak) {
            var g = ac.createGain();
            g.gain.setValueAtTime(0.0001, t);
            g.gain.exponentialRampToValueAtTime(peak || 1, t + a);
            g.gain.exponentialRampToValueAtTime(0.0001, t + a + d);
            node.connect(g);
            g.connect(out);
            return g;
        };
        var osc = function (type, f0, f1, dur, a, peak, start) {
            var o = ac.createOscillator();
            o.type = type;
            o.frequency.setValueAtTime(f0, t + (start || 0));
            if (f1) o.frequency.exponentialRampToValueAtTime(f1, t + (start || 0) + dur);
            var g = ac.createGain();
            g.gain.setValueAtTime(0.0001, t + (start || 0));
            g.gain.exponentialRampToValueAtTime(peak || 0.8, t + (start || 0) + (a || 0.01));
            g.gain.exponentialRampToValueAtTime(0.0001, t + (start || 0) + dur);
            o.connect(g);
            g.connect(out);
            o.start(t + (start || 0));
            o.stop(t + (start || 0) + dur + 0.05);
        };
        var noise = function (dur, freq, q, peak, start) {
            var n = bruit(ac, dur), f = ac.createBiquadFilter();
            f.type = 'bandpass';
            f.frequency.value = freq;
            f.Q.value = q || 1;
            n.connect(f);
            var g = ac.createGain();
            g.gain.setValueAtTime(peak || 0.6, t + (start || 0));
            g.gain.exponentialRampToValueAtTime(0.0001, t + (start || 0) + dur);
            f.connect(g);
            g.connect(out);
            n.start(t + (start || 0));
        };
        switch (nom) {
            case 'tir': osc('sawtooth', 1200, 180, 0.18, 0.005, 0.5); osc('sine', 600, 90, 0.2, 0.005, 0.4); noise(0.08, 3000, 0.8, 0.25); break;
            case 'impact': noise(0.16, 900, 0.7, 0.8); osc('sine', 220, 70, 0.15, 0.005, 0.6); break;
            case 'mort': osc('sawtooth', 380, 50, 0.55, 0.02, 0.5); noise(0.4, 500, 0.5, 0.4); break;
            case 'ramasser': osc('triangle', 660, 0, 0.12, 0.005, 0.6); osc('triangle', 990, 0, 0.18, 0.005, 0.6, 0.09); osc('sine', 1320, 0, 0.2, 0.005, 0.4, 0.16); break;
            case 'porte': noise(0.9, 160, 0.6, 0.9); osc('square', 70, 45, 0.8, 0.05, 0.25); break;
            case 'degats': osc('sine', 150, 55, 0.25, 0.005, 0.9); noise(0.12, 400, 0.6, 0.5); break;
            case 'victoire': [523, 659, 784, 1047].forEach(function (f, i) { osc('triangle', f, 0, 0.35, 0.01, 0.55, i * 0.13); }); break;
            case 'boss': osc('sawtooth', 70, 48, 1.3, 0.1, 0.7); osc('sawtooth', 73, 50, 1.3, 0.1, 0.5); noise(1.2, 250, 0.4, 0.5); break;
            case 'levier': osc('square', 1400, 0, 0.03, 0.002, 0.4); osc('square', 900, 0, 0.04, 0.002, 0.4, 0.06); break;
            case 'magie': for (var k = 0; k < 6; k++) osc('sine', 900 + Math.random() * 1400, 0, 0.35, 0.02, 0.18, k * 0.05); break;
            case 'pas': noise(0.06, 300, 0.8, 0.25); break;
        }
    }

    // --- les créatures et objets dessinés et animés par le moteur 3D (« spectre », « torche:#ff9a3c »…) ----------
    var KINDS3 = { spectre: 1, slime: 1, demon: 1, gardien: 1, torche: 1, brasier: 1, cle: 1, potion: 1, coffre: 1, portail: 1,
        orbe: 1, boule_feu: 1, levier: 1, levier_on: 1, poussiere: 1, crane: 1 };
    var LIGHTS3 = { torche: ['#ff9a3c', 4.5], brasier: ['#ff7a2a', 6], portail: ['#b48cff', 4.5], orbe: ['#7fdcff', 3],
        boule_feu: ['#ff6a00', 3.5], levier_on: ['#5dff8a', 1.8], gardien: ['#ff3b3b', 3],
        cle: ['#ffd54a', 1.4], potion: ['#ff6b6b', 1.1], coffre: ['#ffe27a', 1.2], levier: ['#ff8a8a', 0.9] };
    var kindCache = {};

    function kindOf(e) {
        if (typeof e !== 'string') return null;
        var p = e.split(':');
        return KINDS3[p[0]] ? { k: p[0], c: p[1] && COLOR_OK.test(p[1]) ? p[1] : null } : null;
    }

    function drawKind(k, col, f, t) {
        var tall = { spectre: 1, demon: 1, gardien: 1, torche: 1, portail: 1 }[k];
        var W = 64, H = tall ? 96 : 64;
        if (k === 'gardien') { W = 96; H = 128; }
        var cv = document.createElement('canvas');
        cv.width = W; cv.height = H;
        var g = cv.getContext('2d');
        var ph = f / 8 * Math.PI * 2;
        var glow = function (x, y, r, c) {
            var gr = g.createRadialGradient(x, y, 0, x, y, r);
            gr.addColorStop(0, c); gr.addColorStop(1, 'rgba(0,0,0,0)');
            g.fillStyle = gr; g.beginPath(); g.arc(x, y, r, 0, 6.3); g.fill();
        };
        var flamme = function (x, y, s, c1, c2) {
            for (var i = 0; i < 3; i++) {
                var w = s * (1 - i * 0.28), hh = s * 1.9 * (1 - i * 0.2) * (0.9 + 0.12 * Math.sin(ph * 2 + i));
                g.fillStyle = i === 0 ? c1 : i === 1 ? c2 : '#fff6c8';
                g.beginPath();
                g.moveTo(x - w, y);
                g.quadraticCurveTo(x - w * 0.9, y - hh * 0.6, x + Math.sin(ph + i) * w * 0.3, y - hh);
                g.quadraticCurveTo(x + w * 0.9, y - hh * 0.6, x + w, y);
                g.closePath(); g.fill();
            }
        };
        switch (k) {
            case 'spectre': {
                var c = col || '#9fdcff', by = 8 + Math.sin(ph) * 4;
                glow(32, 40 + by, 34, 'rgba(120,200,255,0.25)');
                g.globalAlpha = 0.85;
                var gr = g.createLinearGradient(0, 10, 0, 90);
                gr.addColorStop(0, '#ffffff'); gr.addColorStop(0.45, c); gr.addColorStop(1, 'rgba(60,90,140,0)');
                g.fillStyle = gr;
                g.beginPath();
                g.moveTo(10, 50 + by);
                g.bezierCurveTo(10, 8 + by, 54, 8 + by, 54, 50 + by);
                for (var wv = 0; wv <= 4; wv++) g.lineTo(54 - wv * 11, 86 + by + Math.sin(ph * 2 + wv) * 5 * (wv % 2 ? 1 : -1));
                g.closePath(); g.fill();
                g.globalAlpha = 1;
                g.fillStyle = '#0b1a2e';
                g.beginPath(); g.ellipse(24, 38 + by, 5, 7, 0, 0, 6.3); g.ellipse(40, 38 + by, 5, 7, 0, 0, 6.3); g.fill();
                glow(24, 38 + by, 6, 'rgba(160,240,255,0.9)'); glow(40, 38 + by, 6, 'rgba(160,240,255,0.9)');
                g.fillStyle = '#0b1a2e'; g.beginPath(); g.ellipse(32, 54 + by, 6, 4 + Math.sin(ph) * 2, 0, 0, 6.3); g.fill();
                break;
            }
            case 'slime': {
                var c2 = col || '#5ee06a', sq = Math.sin(ph) * 4;
                g.fillStyle = 'rgba(0,0,0,0.3)'; g.beginPath(); g.ellipse(32, 60, 24, 4, 0, 0, 6.3); g.fill();
                var gs = g.createRadialGradient(26, 30 + sq, 4, 32, 40, 30);
                gs.addColorStop(0, '#eaffd8'); gs.addColorStop(0.35, c2); gs.addColorStop(1, '#1f6b2a');
                g.fillStyle = gs;
                g.beginPath(); g.moveTo(6, 60); g.bezierCurveTo(4, 20 + sq, 60, 20 + sq, 58, 60); g.closePath(); g.fill();
                g.fillStyle = '#fff'; g.beginPath(); g.arc(24, 40 + sq / 2, 6, 0, 6.3); g.arc(40, 40 + sq / 2, 6, 0, 6.3); g.fill();
                g.fillStyle = '#111'; g.beginPath(); g.arc(25, 41 + sq / 2, 3, 0, 6.3); g.arc(41, 41 + sq / 2, 3, 0, 6.3); g.fill();
                break;
            }
            case 'demon': {
                var c3 = col || '#c0392b';
                glow(32, 50, 40, 'rgba(255,80,20,' + (0.25 + 0.1 * Math.sin(ph * 2)) + ')');
                var gd = g.createLinearGradient(0, 14, 0, 94);
                gd.addColorStop(0, shade(c3, 1.2)); gd.addColorStop(1, shade(c3, 0.35));
                g.fillStyle = gd;
                g.beginPath(); g.moveTo(16, 94); g.lineTo(12, 50); g.quadraticCurveTo(10, 22, 32, 20); g.quadraticCurveTo(54, 22, 52, 50); g.lineTo(48, 94); g.closePath(); g.fill();
                g.fillStyle = '#2a0a06';
                g.beginPath(); g.moveTo(18, 26); g.quadraticCurveTo(8, 10, 6, 2); g.quadraticCurveTo(16, 10, 24, 22); g.fill();
                g.beginPath(); g.moveTo(46, 26); g.quadraticCurveTo(56, 10, 58, 2); g.quadraticCurveTo(48, 10, 40, 22); g.fill();
                glow(25, 36, 7, '#ffdd55'); glow(39, 36, 7, '#ffdd55');
                g.fillStyle = '#2a0a06'; g.fillRect(24, 48, 16, 3);
                flamme(32, 96, 10 + Math.sin(ph) * 2, 'rgba(255,90,20,0.7)', 'rgba(255,200,60,0.7)');
                break;
            }
            case 'gardien': {
                var pul = 0.5 + 0.5 * Math.sin(ph);
                glow(48, 60, 60, 'rgba(255,40,40,' + (0.15 + 0.15 * pul) + ')');
                var gg = g.createLinearGradient(0, 10, 0, 128);
                gg.addColorStop(0, '#5b5f6e'); gg.addColorStop(1, '#22242c');
                g.fillStyle = gg;
                g.beginPath(); g.moveTo(14, 126); g.lineTo(8, 56); g.lineTo(22, 30); g.lineTo(34, 14); g.lineTo(62, 14); g.lineTo(74, 30); g.lineTo(88, 56); g.lineTo(82, 126); g.closePath(); g.fill();
                g.fillStyle = '#3a3d48'; g.fillRect(0, 50, 18, 46); g.fillRect(78, 50, 18, 46);
                g.strokeStyle = 'rgba(255,70,70,' + (0.5 + 0.5 * pul) + ')'; g.lineWidth = 2;
                g.beginPath(); g.moveTo(48, 50); g.lineTo(40, 70); g.lineTo(56, 80); g.lineTo(44, 104); g.stroke();
                g.beginPath(); g.moveTo(26, 66); g.lineTo(32, 86); g.moveTo(70, 66); g.lineTo(64, 86); g.stroke();
                glow(38, 34, 9, '#ff4040'); glow(58, 34, 9, '#ff4040');
                g.fillStyle = '#fff2f2'; g.beginPath(); g.arc(38, 34, 2.5, 0, 6.3); g.arc(58, 34, 2.5, 0, 6.3); g.fill();
                break;
            }
            case 'torche': {
                g.fillStyle = '#4a2c14'; g.fillRect(29, 46, 6, 50);
                g.fillStyle = '#6b4321'; g.fillRect(25, 40, 14, 8);
                glow(32, 26, 30, 'rgba(255,150,50,0.35)');
                flamme(32, 42, 9, '#ff6a00', '#ffc23a');
                break;
            }
            case 'brasier': {
                glow(32, 22, 32, 'rgba(255,130,40,0.4)');
                flamme(32, 36, 16, '#ff5a00', '#ffb02e');
                g.fillStyle = '#3a3a40'; g.beginPath(); g.moveTo(8, 34); g.lineTo(56, 34); g.lineTo(48, 50); g.lineTo(16, 50); g.closePath(); g.fill();
                g.fillStyle = '#26262b'; g.fillRect(28, 50, 8, 12); g.fillRect(18, 60, 28, 4);
                break;
            }
            case 'cle': {
                var ky = 32 + Math.sin(ph) * 3;
                glow(32, ky, 22, 'rgba(255,215,80,0.35)');
                g.strokeStyle = '#f1c40f'; g.lineWidth = 5;
                g.beginPath(); g.arc(20, ky, 9, 0, 6.3); g.stroke();
                g.beginPath(); g.moveTo(29, ky); g.lineTo(54, ky); g.moveTo(46, ky); g.lineTo(46, ky + 8); g.moveTo(52, ky); g.lineTo(52, ky + 6); g.stroke();
                g.fillStyle = '#fff6c8'; g.fillRect(16 + (f % 8) * 4, ky - 2, 3, 3);
                break;
            }
            case 'potion': {
                var pc = col || '#e74c3c';
                glow(32, 40, 22, 'rgba(255,80,80,0.25)');
                g.fillStyle = 'rgba(220,240,255,0.55)';
                g.beginPath(); g.arc(32, 42, 15, 0, 6.3); g.fill(); g.fillRect(27, 14, 10, 18);
                g.fillStyle = pc; g.beginPath(); g.arc(32, 44, 13, 0, Math.PI); g.lineTo(19, 44); g.fill();
                g.fillRect(19, 38, 26, 6);
                g.fillStyle = '#8b5a2b'; g.fillRect(26, 9, 12, 7);
                g.fillStyle = 'rgba(255,255,255,0.7)'; g.fillRect(24, 32, 3, 8);
                break;
            }
            case 'coffre': {
                g.fillStyle = '#6b4321'; g.fillRect(8, 30, 48, 30);
                g.fillStyle = '#7d5129'; g.beginPath(); g.moveTo(8, 30); g.quadraticCurveTo(32, 12, 56, 30); g.fill();
                g.fillStyle = '#c9a227'; g.fillRect(8, 34, 48, 4); g.fillRect(29, 30, 6, 30);
                glow(32, 44, 6, '#ffe27a');
                break;
            }
            case 'portail': {
                glow(32, 50, 34, 'rgba(180,140,255,0.4)');
                for (var r = 0; r < 3; r++) {
                    g.strokeStyle = ['#b48cff', '#7fdcff', '#ffffff'][r]; g.lineWidth = 4 - r;
                    g.beginPath(); g.ellipse(32, 50, 22 - r * 5, 38 - r * 9, 0, ph + r, ph + r + 4.6); g.stroke();
                }
                glow(32, 50, 14, 'rgba(255,255,255,0.8)');
                break;
            }
            case 'orbe': {
                var oy = 30 + Math.sin(ph) * 4;
                glow(32, oy, 28, 'rgba(127,220,255,0.45)');
                var go = g.createRadialGradient(28, oy - 4, 2, 32, oy, 14);
                go.addColorStop(0, '#ffffff'); go.addColorStop(0.5, col || '#7fdcff'); go.addColorStop(1, '#1b4f8a');
                g.fillStyle = go; g.beginPath(); g.arc(32, oy, 13, 0, 6.3); g.fill();
                break;
            }
            case 'boule_feu': {
                glow(32, 32, 30, 'rgba(255,120,20,0.5)');
                var gb = g.createRadialGradient(32, 32, 2, 32, 32, 18);
                gb.addColorStop(0, '#fff6c8'); gb.addColorStop(0.4, '#ffb02e'); gb.addColorStop(1, 'rgba(255,60,0,0)');
                g.fillStyle = gb; g.beginPath(); g.arc(32 + Math.sin(ph * 3) * 2, 32, 18, 0, 6.3); g.fill();
                break;
            }
            case 'levier':
            case 'levier_on': {
                var on = k === 'levier_on';
                g.fillStyle = '#3a3d48'; g.fillRect(18, 40, 28, 20);
                g.strokeStyle = '#8b8f9c'; g.lineWidth = 5;
                g.beginPath(); g.moveTo(32, 46); g.lineTo(on ? 48 : 16, on ? 30 : 22); g.stroke();
                g.fillStyle = on ? '#5dff8a' : '#ff5d5d'; g.beginPath(); g.arc(on ? 48 : 16, on ? 30 : 22, 5, 0, 6.3); g.fill();
                if (on) glow(32, 50, 20, 'rgba(93,255,138,0.35)');
                break;
            }
            case 'poussiere': {
                for (var q = 0; q < 6; q++) {
                    var rr = 6 + f * 2 + q * 2;
                    g.fillStyle = 'rgba(200,200,210,' + Math.max(0, 0.5 - f * 0.06) + ')';
                    g.beginPath(); g.arc(32 + Math.cos(q) * f * 2.5, 40 + Math.sin(q * 2) * f * 2, rr, 0, 6.3); g.fill();
                }
                break;
            }
            case 'crane': {
                g.fillStyle = '#e8e2d0'; g.beginPath(); g.arc(32, 42, 14, 0, 6.3); g.fill(); g.fillRect(24, 50, 16, 10);
                g.fillStyle = '#1a1a1a'; g.beginPath(); g.arc(26, 42, 4, 0, 6.3); g.arc(38, 42, 4, 0, 6.3); g.fill();
                break;
            }
        }
        return cv;
    }

    function kindImage(kc, t) {
        var f = Math.floor(t / 110) % 8;
        var key = kc.k + ':' + (kc.c || '') + ':' + f;
        if (!kindCache[key]) kindCache[key] = drawKind(kc.k, kc.c, f, t);
        return kindCache[key];
    }

    // les données (pixels) d'une texture, pour dessiner le sol et le plafond en perspective
    var texData3 = {};
    function texPixels(key, def) {
        var cached = texData3[key];
        if (cached && cached.ready) return cached.px;
        var cv = texture3Def(key, def);
        try {
            var px = new Uint32Array(cv.getContext('2d').getImageData(0, 0, 64, 64).data.buffer);
            texData3[key] = { px: px, ready: !def.m || cv.loaded };
            return px;
        } catch (e) {
            return null;
        }
    }

    function lumieresAt(x, y, lights, now) {
        var b = w3.lumiere, warm = 0;
        for (var i = 0; i < lights.length; i++) {
            var L = lights[i], dx = x - L.x, dy = y - L.y, d2 = dx * dx + dy * dy;
            if (d2 >= L.r2) continue;
            var k = 1 - Math.sqrt(d2) / L.r;
            var v = k * k * L.i;
            b += v;
            warm += v * L.w;
        }
        return [b, warm];
    }

    // --- la vue 3D (raycasting) : une fenêtre où l'on joue, la room et le chat restent autour -------------
    var w3 = null;                       // { room, rows, murs, sols, sol, plafond, lumiere }
    var v3 = { on: false, x: 1.5, y: 1.5, a: 0 };
    var o3 = {}, p3 = {}, bolts3 = [];
    var win3 = null, c3 = null, x3 = null, c3Loop = false, keys3 = {}, last3 = 0, lastSend3 = 0, sent3 = null, flash3 = 0, lastShot3 = 0;
    var tex3 = {}, emo3 = {}, mini3 = true, taille3 = 'grand', img3 = null, hurt3 = 0;
    var RES3 = 400, FOV3 = 0.66, R3 = 0.2;

    function rng(seed) {
        return function () {
            seed |= 0; seed = seed + 0x6D2B79F5 | 0;
            var t = Math.imul(seed ^ seed >>> 15, 1 | seed);
            t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t;
            return ((t ^ t >>> 14) >>> 0) / 4294967296;
        };
    }

    var shadeCtx = document.createElement('canvas').getContext('2d');
    function shade(col, f) {
        shadeCtx.fillStyle = '#888';
        shadeCtx.fillStyle = col;
        var h = shadeCtx.fillStyle;
        if (h[0] !== '#') return col;
        var r = parseInt(h.substr(1, 2), 16), g = parseInt(h.substr(3, 2), 16), b = parseInt(h.substr(5, 2), 16);
        var k = function (v) { return Math.max(0, Math.min(255, Math.round(f >= 1 ? v + (255 - v) * (f - 1) : v * f))); };
        return 'rgb(' + k(r) + ',' + k(g) + ',' + k(b) + ')';
    }

    function defTex(v, dflt) {
        if (v && typeof v === 'object') return v;
        if (typeof v === 'string' && COLOR_OK.test(v)) return { p: 'uni', c: v };
        return dflt;
    }

    // une texture 64 × 64 : un motif dessiné ici, ou une image de la bibliothèque
    function texture3Def(key, def) {
        if (tex3[key]) return tex3[key];
        var cv = document.createElement('canvas');
        cv.width = cv.height = 64;
        var g = cv.getContext('2d');
        var col = typeof def.c === 'string' && COLOR_OK.test(def.c) ? def.c : '#888';
        var R = rng(key.length * 131 + key.charCodeAt(key.length - 1) * 7919 + 13);
        var p = def.p;
        if (def.m) {
            g.fillStyle = '#555'; g.fillRect(0, 0, 64, 64);
            getMedia(def, function (url) {
                if (!url) return;
                var im = new Image();
                im.onload = function () { g.drawImage(im, 0, 0, 64, 64); cv.loaded = true; delete texData3[key]; };
                im.src = url;
            });
        } else if (p === 'brique') {
            g.fillStyle = shade(col, 0.45); g.fillRect(0, 0, 64, 64);
            for (var row = 0; row < 4; row++) for (var bx = -1; bx < 3; bx++) {
                var x0 = bx * 32 + (row % 2) * 16;
                g.fillStyle = shade(col, 0.85 + R() * 0.3);
                g.fillRect(x0 + 1, row * 16 + 1, 30, 14);
                g.fillStyle = 'rgba(0,0,0,0.18)'; g.fillRect(x0 + 1, row * 16 + 12, 30, 3);
                g.fillStyle = 'rgba(255,255,255,0.06)'; g.fillRect(x0 + 1, row * 16 + 1, 30, 2);
            }
        } else if (p === 'pierre' || p === 'mousse' || p === 'runes') {
            g.fillStyle = shade(col, 0.4); g.fillRect(0, 0, 64, 64);
            for (var k = 0; k < 14; k++) {
                var sx = R() * 64, sy = R() * 64, sw = 12 + R() * 18, sh = 9 + R() * 12;
                g.fillStyle = shade(col, 0.75 + R() * 0.45);
                g.beginPath();
                if (g.roundRect) g.roundRect(sx - sw / 2, sy - sh / 2, sw, sh, 4); else g.rect(sx - sw / 2, sy - sh / 2, sw, sh);
                g.fill();
            }
            if (p === 'mousse') for (var m = 0; m < 40; m++) { g.fillStyle = 'rgba(70,140,60,' + (0.3 + R() * 0.4) + ')'; g.fillRect(R() * 64, 40 + R() * 24, 3 + R() * 4, 2 + R() * 3); }
            if (p === 'runes') {
                g.strokeStyle = 'rgba(120,220,255,0.85)'; g.lineWidth = 2;
                g.beginPath(); g.moveTo(22, 18); g.lineTo(32, 10); g.lineTo(42, 18); g.lineTo(32, 26); g.closePath();
                g.moveTo(32, 26); g.lineTo(32, 46); g.moveTo(24, 38); g.lineTo(40, 38); g.stroke();
            }
        } else if (p === 'bois' || p === 'porte' || p === 'poutres') {
            for (var pl = 0; pl < 4; pl++) {
                g.fillStyle = shade(col, 0.85 + R() * 0.25); g.fillRect(pl * 16, 0, 16, 64);
                g.fillStyle = 'rgba(0,0,0,0.35)'; g.fillRect(pl * 16, 0, 1, 64);
                g.strokeStyle = 'rgba(0,0,0,0.15)';
                for (var gr = 0; gr < 3; gr++) { g.beginPath(); var gx = pl * 16 + 3 + R() * 10; g.moveTo(gx, 0); g.bezierCurveTo(gx + 3, 20, gx - 3, 44, gx + 1, 64); g.stroke(); }
            }
            if (p === 'poutres') { g.fillStyle = shade(col, 0.35); g.fillRect(0, 28, 64, 8); }
            if (p === 'porte') {
                g.strokeStyle = shade(col, 0.4); g.lineWidth = 4; g.strokeRect(2, 2, 60, 62);
                g.fillStyle = '#5a5f6a'; g.fillRect(4, 14, 56, 4); g.fillRect(4, 46, 56, 4);
                g.fillStyle = '#d9b45a'; g.beginPath(); g.arc(50, 34, 3, 0, 6.3); g.fill();
            }
        } else if (p === 'metal' || p === 'grille') {
            var gd = g.createLinearGradient(0, 0, 64, 64);
            gd.addColorStop(0, shade(col, 1.25)); gd.addColorStop(0.5, shade(col, 0.85)); gd.addColorStop(1, shade(col, 1.1));
            g.fillStyle = gd; g.fillRect(0, 0, 64, 64);
            if (p === 'grille') {
                g.fillStyle = 'rgba(0,0,0,0.75)';
                for (var gi = 0; gi < 4; gi++) for (var gj = 0; gj < 4; gj++) g.fillRect(gi * 16 + 3, gj * 16 + 3, 10, 10);
            } else {
                g.strokeStyle = 'rgba(0,0,0,0.4)'; g.strokeRect(1, 1, 62, 30); g.strokeRect(1, 33, 62, 30);
                g.fillStyle = shade(col, 1.4);
                [[5, 5], [58, 5], [5, 27], [58, 27], [5, 37], [58, 37], [5, 59], [58, 59]].forEach(function (r) { g.beginPath(); g.arc(r[0], r[1], 1.8, 0, 6.3); g.fill(); });
            }
        } else if (p === 'dalles') {
            g.fillStyle = shade(col, 0.5); g.fillRect(0, 0, 64, 64);
            for (var di = 0; di < 2; di++) for (var dj = 0; dj < 2; dj++) {
                g.fillStyle = shade(col, 0.8 + R() * 0.35); g.fillRect(di * 32 + 1, dj * 32 + 1, 30, 30);
                for (var dn = 0; dn < 8; dn++) { g.fillStyle = 'rgba(0,0,0,0.12)'; g.fillRect(di * 32 + R() * 28, dj * 32 + R() * 28, 2, 2); }
            }
        } else if (p === 'lave' || p === 'eau') {
            var lava = p === 'lave';
            g.fillStyle = lava ? '#c22a00' : shade(col, 0.6); g.fillRect(0, 0, 64, 64);
            for (var ln = 0; ln < 26; ln++) {
                var lx = R() * 64, ly = R() * 64, lr = 4 + R() * 9;
                var lg = g.createRadialGradient(lx, ly, 0, lx, ly, lr);
                lg.addColorStop(0, lava ? '#ffd23a' : shade(col, 1.35)); lg.addColorStop(1, 'rgba(0,0,0,0)');
                g.fillStyle = lg; g.beginPath(); g.arc(lx, ly, lr, 0, 6.3); g.fill();
                g.beginPath(); g.arc(lx + 64, ly, lr, 0, 6.3); g.arc(lx - 64, ly, lr, 0, 6.3); g.arc(lx, ly + 64, lr, 0, 6.3); g.arc(lx, ly - 64, lr, 0, 6.3); g.fill();
            }
        } else {
            g.fillStyle = col; g.fillRect(0, 0, 64, 64);
            for (var n = 0; n < 120; n++) { g.fillStyle = 'rgba(0,0,0,' + (R() * 0.12) + ')'; g.fillRect(R() * 64, R() * 64, 2, 2); }
        }
        tex3[key] = cv;
        return cv;
    }

    function texture3(ch) {
        var def = (w3 && w3.murs && w3.murs[ch]) || { p: ch === 'P' ? 'porte' : 'brique', c: ch === 'P' ? '#7a4a22' : '#8b3a2b' };
        return texture3Def('m' + ch, def);
    }

    // l'image d'un objet : une créature ou un objet dessiné par le moteur, une image, ou un emoji
    function image3(o, now) {
        if (o.img) {
            if (!o.im && !o.loading) {
                o.loading = true;
                getMedia(o.img, function (url) {
                    if (!url) return;
                    var im = new Image();
                    im.onload = function () { o.im = im; };
                    im.src = url;
                });
            }
            return o.im || null;
        }
        var kc = kindOf(o.e);
        if (kc) return kindImage(kc, now + (o.i || 0) * 37);
        var e = o.e || '?';
        if (!emo3[e]) {
            var cv = document.createElement('canvas');
            cv.width = cv.height = 96;
            var g = cv.getContext('2d');
            g.font = '80px "Apple Color Emoji","Segoe UI Emoji",sans-serif';
            g.textAlign = 'center'; g.textBaseline = 'middle';
            g.fillText(e, 48, 54);
            emo3[e] = cv;
        }
        return emo3[e];
    }

    function marchable3(c) {
        return c === '.' || c === ' ' || !!(w3 && w3.sols && w3.sols[c]);
    }

    function libre3(x, y) {
        if (!w3) return false;
        var ix = Math.floor(x), iy = Math.floor(y);
        if (iy < 0 || iy >= w3.rows.length || ix < 0 || ix >= w3.rows[iy].length) return false;
        return marchable3(w3.rows[iy][ix]);
    }

    var TAILLES3 = { petit: [480, 300], grand: [760, 470] };

    function placer3() {
        if (!win3) return;
        if (taille3 === 'plein') {
            win3.style.cssText = 'position:fixed;inset:0;z-index:39;display:flex;flex-direction:column;background:#000';
            return;
        }
        var t = TAILLES3[taille3];
        var w = Math.min(t[0], window.innerWidth - 20), h = Math.min(t[1], window.innerHeight - 140);
        win3.style.cssText = 'position:fixed;z-index:39;display:flex;flex-direction:column;background:#000;border:2px solid rgba(255,255,255,.25);'
            + 'border-radius:10px;overflow:hidden;box-shadow:0 12px 40px rgba(0,0,0,.6);width:' + w + 'px;height:' + (h + 30) + 'px;'
            + 'left:' + (win3.dx != null ? win3.dx : Math.round((window.innerWidth - w) / 2)) + 'px;top:' + (win3.dy != null ? win3.dy : 70) + 'px';
    }

    // --- la télé : le jeu 3D dessiné sur l'écran d'un furni de la room (ecran3d) -----------------------------
    var scr3 = null, scrKey3 = '', tv3 = null, tvHint3 = null, cam3 = null, idle3 = null;

    function setScreen3(e) {
        var key = e ? JSON.stringify(e) : '';
        if (key === scrKey3) return;
        scrKey3 = key;
        var m = e && Array.isArray(e.m) && e.m.length === 4 ? e.m.map(function (v) { return Math.max(0, Math.min(0.45, +v || 0)); }) : [0.08, 0.08, 0.08, 0.08];
        scr3 = e && /^(10|20):\d+$/.test(String(e.k)) ? { k: String(e.k), m: m, p: e.p === 'g' || e.p === 'd' ? e.p : '' } : null;
        if (tv3) { tv3.remove(); tvHint3.remove(); tv3 = tvHint3 = null; c3 = null; }
        dmFermer();
        if (scr3) {
            if (win3) { win3.remove(); win3 = null; c3 = null; }
            if (document.pointerLockElement) { try { document.exitPointerLock(); } catch (er) { /* rien */ } }
            creerTele3();
            if (dm && dm.on) dmOuvrir(); else demarrer3();
        } else if (v3.on) {
            ouvrir3();
        }
    }

    // --- Doom sur la télé : le vrai moteur, dans une iframe isolée (sans accès à la page ni à la session) ----------
    // Le joueur aux commandes reçoit les touches ; ses commandes partent au serveur, qui les relaie aux spectateurs.
    var dm = null, dmIf = null, dmLbl = null, dmKey = '', dmHist = [], dmReady = false, dmLoop = false, dmKeys = {};
    var DM_URL = /^\/[A-Za-z0-9_\/-]*\/$/;

    function onDoom(d) {
        if (d.t === 'dmc') {
            if (!dm || d.s !== dm.s || dm.role !== 'spect' || typeof d.c !== 'string') return;
            dmHist.push({ i: +d.i, c: d.c });
            if (dmIf && dmReady) dmIf.contentWindow.postMessage({ t: 'cmds', i: +d.i, c: d.c }, '*');
            return;
        }
        var on = !!d.on && DM_URL.test(String(d.url || ''));
        dm = on ? { on: true, s: +d.s || 0, role: d.s ? (d.role === 'pilote' ? 'pilote' : 'spect') : '', ep: +d.ep || 1, map: +d.map || 1,
            sk: +d.sk || 3, n: String(d.n || ''), url: String(d.url) } : null;
        var key = dm ? [dm.url, dm.s, dm.role, dm.ep, dm.map, dm.sk].join('|') : '';
        if (key !== dmKey) {
            dmKey = key;
            dmHist = [];
            dmFermer();
            if (dm && scr3 && tv3) dmOuvrir();
        }
        if (!dm && scr3 && tv3) { c3.style.display = 'block'; demarrer3(); }
        dmLabel();
    }

    function dmOuvrir() {
        if (!dm || !tv3) return;
        dmFermer();
        c3.style.display = 'none';
        dmReady = false;
        dmIf = document.createElement('iframe');
        dmIf.setAttribute('sandbox', 'allow-scripts');
        dmIf.setAttribute('allow', 'autoplay');
        dmIf.setAttribute('referrerpolicy', 'no-referrer');
        dmIf.style.cssText = 'position:absolute;border:0;background:#000;pointer-events:none;box-shadow:0 0 14px rgba(255,80,40,.45)';
        var mode = dm.s ? dm.role : 'demo';
        dmIf.src = dm.url + 'index.html#mode=' + mode + '&ep=' + dm.ep + '&map=' + dm.map + '&sk=' + dm.sk + '&s=' + dm.s;
        dmLbl = el('div', 'position:absolute;height:1.6em;display:flex;align-items:center;justify-content:center;pointer-events:none;'
            + 'font:bold 11px Ubuntu,Arial,sans-serif;color:#fff;text-shadow:0 1px 2px #000;white-space:nowrap;overflow:hidden');
        tv3.append(dmIf, dmLbl);
        dmLabel();
        if (!dmLoop) { dmLoop = true; requestAnimationFrame(dmFrame); }
    }

    function dmFermer() {
        dmRelacher();
        if (dmIf) dmIf.remove();
        if (dmLbl) dmLbl.remove();
        dmIf = dmLbl = null;
        dmReady = false;
    }

    function dmLabel() {
        if (!dmLbl || !dm) return;
        dmLbl.textContent = dm.role === 'pilote' ? '' : dm.s ? '🎮 ' + (dm.n || 'Un joueur') + ' joue à DOOM' : '🛋 Assieds-toi pour jouer à DOOM';
        dmLbl.style.background = dmLbl.textContent ? 'rgba(0,0,0,.45)' : 'transparent';
    }

    function dmFrame() {
        if (!dmIf || !dm || !scr3) { dmLoop = false; return; }
        placerTele3();
        requestAnimationFrame(dmFrame);
    }

    window.addEventListener('message', function (e) {
        if (!dmIf || e.source !== dmIf.contentWindow) return;
        var d = e.data;
        if (!d || typeof d !== 'object') return;
        if (d.t === 'ready') {
            dmReady = true;
            dmHist.forEach(function (h) { dmIf.contentWindow.postMessage({ t: 'cmds', i: h.i, c: h.c }, '*'); });
        } else if (d.t === 'cmds' && dm && dm.s && dm.role === 'pilote' && typeof d.c === 'string' && /^([0-9a-f]{10}){1,140}$/.test(d.c)) {
            send({ a: 'dm', s: dm.s, i: +d.i, c: d.c });
        }
    });

    // les touches de Doom (codes du moteur) : flèches, tir, ouvrir, armes
    var DM_CODES = { ArrowLeft: 0xac, ArrowUp: 0xad, ArrowRight: 0xae, ArrowDown: 0xaf, Space: 0x9d, ShiftLeft: 32, ShiftRight: 32,
        Digit1: 49, Digit2: 50, Digit3: 51, Digit4: 52, Digit5: 53, Digit6: 54, Digit7: 55 };
    function dmTouche(code, down) {
        if (!dmIf || !dmReady) return;
        if (down && dmKeys[code]) return;
        dmKeys[code] = down;
        dmIf.contentWindow.postMessage({ t: 'key', k: DM_CODES[code], d: down }, '*');
    }
    function dmRelacher() {
        Object.keys(dmKeys).forEach(function (c) { if (dmKeys[c]) dmTouche(c, false); });
        dmKeys = {};
    }
    window.addEventListener('keydown', function (e) {
        if (!dm || dm.role !== 'pilote' || !dmIf) return;
        var tg = e.target, ecrit = tg && (tg.tagName === 'INPUT' || tg.tagName === 'TEXTAREA') && tg.value;
        if (e.code === 'Escape') {
            e.preventDefault(); e.stopPropagation();
            send({ a: 'q3' });
            return;
        }
        if (!DM_CODES[e.code]) return;
        if ((e.code === 'Space' || e.code.indexOf('Digit') === 0 || e.code.indexOf('Shift') === 0) && ecrit) return;
        e.preventDefault(); e.stopPropagation();
        dmTouche(e.code, true);
    }, true);
    window.addEventListener('keyup', function (e) {
        if (dm && dm.role === 'pilote' && DM_CODES[e.code] && dmKeys[e.code]) dmTouche(e.code, false);
    }, true);
    window.addEventListener('blur', dmRelacher);

    function creerTele3() {
        if (tv3 && document.body.contains(tv3)) return;
        tv3 = el('div', 'position:fixed;z-index:33;pointer-events:none;transform-origin:0 0;display:none;overflow:visible');
        c3 = el('canvas', 'position:absolute;display:block;image-rendering:pixelated;background:#000;box-shadow:0 0 14px rgba(120,190,255,.45)');
        x3 = c3.getContext('2d');
        tv3.appendChild(c3);
        tvHint3 = el('div', 'position:fixed;z-index:40;pointer-events:none;display:none;transform:translateX(-50%);background:rgba(10,12,24,.88);'
            + 'color:#fff;font:bold 11px Ubuntu,Arial,sans-serif;padding:3px 9px;border-radius:6px;white-space:nowrap;border:1px solid rgba(255,255,255,.2)',
            '⬆ ⬇ ⬅ ➡ jouer  ·  Espace : tirer  ·  Échap : se lever');
        document.body.append(tv3, tvHint3);
    }

    // l'écran suit le furni (zoom, déplacement de la vue) ; sur un mur, il penche comme le mur
    function placerTele3() {
        if (!tv3 || !c3) return null;
        var p = scr3.k.split(':'), r = null;
        try { r = api.getRoomEngine().getRoomObjectBoundingRectangle(currentRoomId(), +p[1], +p[0], 1); } catch (e) { r = null; }
        if (!r || !(r.width > 6) || !(r.height > 6)) {
            tv3.style.display = 'none';
            tvHint3.style.display = 'none';
            return null;
        }
        var sk = scr3.p === 'g' ? -1 : scr3.p === 'd' ? 1 : 0;
        var hFull = Math.max(6, r.height - (sk ? r.width / 2 : 0));
        var top = sk < 0 ? r.y + r.width / 2 : r.y;
        tv3.style.display = 'block';
        tv3.style.left = Math.round(r.x) + 'px';
        tv3.style.top = Math.round(top) + 'px';
        tv3.style.width = Math.round(r.width) + 'px';
        tv3.style.height = Math.round(hFull) + 'px';
        tv3.style.transform = sk ? 'skewY(' + (sk * 26.565) + 'deg)' : 'none';
        var m = scr3.m;   // haut, droite, bas, gauche
        c3.style.left = (m[3] * 100) + '%';
        c3.style.top = (m[0] * 100) + '%';
        c3.style.width = ((1 - m[1] - m[3]) * 100) + '%';
        c3.style.height = ((1 - m[0] - m[2]) * 100) + '%';
        if (dmIf) {
            dmIf.style.left = c3.style.left; dmIf.style.top = c3.style.top;
            dmIf.style.width = c3.style.width; dmIf.style.height = c3.style.height;
            dmLbl.style.left = c3.style.left; dmLbl.style.width = c3.style.width;
            dmLbl.style.top = 'calc(' + c3.style.top + ' + ' + c3.style.height + ' - 1.6em)';
        }
        if (v3.on || (dm && dm.role === 'pilote')) {
            tvHint3.textContent = dm && dm.role === 'pilote' ? '⬆ ⬇ ⬅ ➡ bouger  ·  Espace : tirer  ·  Maj : ouvrir  ·  1-7 : armes  ·  Échap : se lever'
                : '⬆ ⬇ ⬅ ➡ jouer  ·  Espace : tirer  ·  Échap : se lever';
            tvHint3.style.display = 'block';
            tvHint3.style.left = Math.round(r.x + r.width / 2) + 'px';
            tvHint3.style.top = Math.round(r.y + r.height + 6) + 'px';
        } else tvHint3.style.display = 'none';
        return { w: r.width * (1 - m[1] - m[3]), h: hFull * (1 - m[0] - m[2]) };
    }

    function demarrer3() {
        if (c3Loop) return;
        c3Loop = true;
        last3 = performance.now();
        requestAnimationFrame(frame3);
    }

    // ce que montre l'écran : sa propre partie, sinon celle d'un joueur (on la regarde), sinon le donjon qui tourne
    function camera3(dt) {
        if (v3.on) return v3;
        var ids = Object.keys(p3).sort(function (a, b) { return a - b; });
        var t;
        if (ids.length) {
            var q = p3[ids[0]];
            t = { x: q.x, y: q.y, a: q.a, id: ids[0], n: q.n };
        } else {
            if (!idle3 || idle3.rows !== w3.rows) idle3 = centreLibre3();
            if (!idle3) return null;
            idle3.a += dt * 0.25;
            t = { x: idle3.x, y: idle3.y, a: idle3.a, id: null, n: '' };
        }
        if (!cam3 || cam3.id !== t.id || Math.abs(cam3.x - t.x) + Math.abs(cam3.y - t.y) > 3) {
            cam3 = { x: t.x, y: t.y, a: t.a, id: t.id, n: t.n };
        } else {
            var k = 1 - Math.exp(-dt * 9);
            cam3.x += (t.x - cam3.x) * k;
            cam3.y += (t.y - cam3.y) * k;
            var da = Math.atan2(Math.sin(t.a - cam3.a), Math.cos(t.a - cam3.a));
            cam3.a += da * k;
            cam3.n = t.n;
        }
        return cam3;
    }

    function centreLibre3() {
        var best = null, cy = w3.rows.length / 2, cx = (w3.rows[0] || []).length / 2;
        for (var y = 0; y < w3.rows.length; y++) for (var x = 0; x < w3.rows[y].length; x++) {
            if (!marchable3(w3.rows[y][x])) continue;
            var d = (x + 0.5 - cx) * (x + 0.5 - cx) + (y + 0.5 - cy) * (y + 0.5 - cy);
            if (!best || d < best.d) best = { x: x + 0.5, y: y + 0.5, a: 0, d: d, rows: w3.rows };
        }
        return best;
    }

    function ouvrir3() {
        if (scr3) {
            creerTele3();
            v3.on = true;
            sent3 = null;
            demarrer3();
            return;
        }
        if (!win3 || !document.body.contains(win3)) {
            win3 = el('div', '');
            var head = el('div', 'height:30px;flex:0 0 30px;display:flex;align-items:center;gap:6px;padding:0 8px;background:linear-gradient(#2d3149,#1b1e2e);'
                + 'color:#fff;font:bold 13px Ubuntu,Arial,sans-serif;cursor:move;user-select:none');
            var titre = el('div', 'flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis', '⚔ Vue 3D');
            win3.titre = titre;
            var bouton = function (label, tip, fn) {
                var b = el('button', 'background:rgba(255,255,255,.1);border:1px solid rgba(255,255,255,.25);border-radius:5px;color:#fff;font:bold 12px Arial;cursor:pointer;padding:2px 7px', label);
                b.type = 'button';
                b.title = tip;
                b.addEventListener('mousedown', function (e) { e.stopPropagation(); });
                b.addEventListener('click', fn);
                return b;
            };
            head.append(titre,
                bouton('▭', 'Petite fenêtre', function () { taille3 = 'petit'; placer3(); }),
                bouton('▢', 'Grande fenêtre', function () { taille3 = 'grand'; placer3(); }),
                bouton('⛶', 'Plein écran', function () { taille3 = 'plein'; placer3(); }),
                bouton('✖', 'Quitter la 3D', function () { send({ a: 'q3' }); fermer3(); }));
            head.addEventListener('mousedown', function (e) {
                if (taille3 === 'plein') return;
                var r = win3.getBoundingClientRect(), ox = e.clientX - r.left, oy = e.clientY - r.top;
                var move = function (ev) { win3.dx = ev.clientX - ox; win3.dy = ev.clientY - oy; placer3(); };
                var up = function () { document.removeEventListener('mousemove', move); document.removeEventListener('mouseup', up); };
                document.addEventListener('mousemove', move);
                document.addEventListener('mouseup', up);
            });
            c3 = el('canvas', 'flex:1;width:100%;min-height:0;image-rendering:pixelated;cursor:crosshair;outline:none;display:block');
            c3.tabIndex = 0;
            x3 = c3.getContext('2d');
            c3.addEventListener('click', function () {
                c3.focus();
                audioCtx();
                if (document.pointerLockElement !== c3) { try { c3.requestPointerLock(); } catch (e) { /* rien */ } }
                else tirer3();
            });
            c3.addEventListener('mousemove', function (e) {
                if (document.pointerLockElement === c3) v3.a += (e.movementX || 0) * 0.0028;
            });
            var hint = el('div', 'flex:0 0 auto;padding:3px 8px;background:#11131c;color:#aab;font:11px Ubuntu,Arial,sans-serif;white-space:nowrap;overflow:hidden;text-overflow:ellipsis',
                'Clique dans la vue pour jouer (souris = viser, Échap la libère) · ZQSD/WASD/flèches · clic/Espace = tirer · M = carte · clique dans le chat pour parler');
            win3.append(head, c3, hint);
            document.body.appendChild(win3);
            placer3();
        }
        v3.on = true;
        sent3 = null;
        if (!c3Loop) {
            c3Loop = true;
            last3 = performance.now();
            requestAnimationFrame(frame3);
        }
        setTimeout(function () { if (c3) c3.focus(); }, 50);
    }

    function fermer3() {
        v3.on = false;
        keys3 = {};
        if (c3 && document.pointerLockElement === c3) { try { document.exitPointerLock(); } catch (e) { /* rien */ } }
        if (win3) {
            win3.remove();
            win3 = null;
            if (!scr3) c3 = null;
        }
        if (!scr3 && tv3) { tv3.remove(); tvHint3.remove(); tv3 = tvHint3 = null; c3 = null; }
        bolts3 = [];
    }

    function tirer3() {
        var t = performance.now();
        if (t - lastShot3 < 250) return;
        lastShot3 = t;
        flash3 = 8;
        kit('tir', 0.5);
        send({ a: 'tir' });
    }

    var CODES3 = { KeyW: 1, KeyS: 1, KeyA: 1, KeyD: 1, ArrowUp: 1, ArrowDown: 1, ArrowLeft: 1, ArrowRight: 1, Space: 1, KeyM: 1 };
    function actif3(t) {
        if (!v3.on || !c3) return false;
        if (document.pointerLockElement === c3) return true;
        return t === c3 || document.activeElement === c3;
    }
    window.addEventListener('keydown', function (e) {
        if (scr3 && tv3 && v3.on) {
            // sur la télé : les flèches pilotent (même avec le chat ouvert), Espace tire, Échap fait se lever
            var tg = e.target, ecrit = tg && (tg.tagName === 'INPUT' || tg.tagName === 'TEXTAREA') && tg.value;
            if (e.code === 'Escape') {
                e.preventDefault(); e.stopPropagation();
                send({ a: 'q3' });
                fermer3();
                return;
            }
            if (e.code.indexOf('Arrow') === 0) {
                e.preventDefault(); e.stopPropagation();
                keys3[e.code] = true;
                return;
            }
            if (e.code === 'Space' && !ecrit) {
                e.preventDefault(); e.stopPropagation();
                tirer3();
            }
            return;
        }
        if (!CODES3[e.code] || !actif3(e.target)) return;
        e.preventDefault();
        e.stopPropagation();
        if (e.code === 'Space') { tirer3(); return; }
        if (e.code === 'KeyM') { mini3 = !mini3; return; }
        keys3[e.code] = true;
    }, true);
    window.addEventListener('keyup', function (e) {
        if (CODES3[e.code]) keys3[e.code] = false;
    }, true);
    window.addEventListener('blur', function () { keys3 = {}; });

    function bouger3(dt) {
        var sp = 3 * dt, rot = 2.4 * dt;
        if (keys3.ArrowLeft) v3.a -= rot;
        if (keys3.ArrowRight) v3.a += rot;
        var dx = Math.cos(v3.a), dy = Math.sin(v3.a), mx = 0, my = 0;
        if (keys3.KeyW || keys3.ArrowUp) { mx += dx; my += dy; }
        if (keys3.KeyS || keys3.ArrowDown) { mx -= dx; my -= dy; }
        if (keys3.KeyA) { mx += dy; my -= dx; }
        if (keys3.KeyD) { mx -= dy; my += dx; }
        var l = Math.hypot(mx, my);
        if (l > 0) {
            mx = mx / l * sp; my = my / l * sp;
            var nx = v3.x + mx, ny = v3.y + my;
            if (libre3(nx + Math.sign(mx) * R3, v3.y)) v3.x = nx;
            if (libre3(v3.x, ny + Math.sign(my) * R3)) v3.y = ny;
        }
        var t = performance.now();
        if (t - lastSend3 > 140 && (!sent3 || Math.abs(sent3.x - v3.x) + Math.abs(sent3.y - v3.y) > 0.02 || Math.abs(sent3.a - v3.a) > 0.05)) {
            lastSend3 = t;
            sent3 = { x: v3.x, y: v3.y, a: v3.a };
            send({ a: 'p3', x: Math.round(v3.x * 100) / 100, y: Math.round(v3.y * 100) / 100, an: Math.round(v3.a * 100) / 100 });
        }
    }

    function frame3(now) {
        if (dm && dm.on) { c3Loop = false; return; }   // la télé montre Doom
        if (!(v3.on || scr3) || !w3 || !c3 || currentRoomId() !== w3.room) {
            c3Loop = false;
            if (v3.on && w3 && currentRoomId() !== w3.room) fermer3();
            return;
        }
        var dt = Math.min(0.1, (now - last3) / 1000);
        last3 = now;
        if (v3.on) bouger3(dt);
        var W, H;
        if (scr3) {
            var tvs = placerTele3();
            if (!tvs) { requestAnimationFrame(frame3); return; }
            W = Math.max(120, Math.min(RES3, Math.round(tvs.w * 1.6)));
            H = Math.max(70, Math.min(320, Math.round(W * tvs.h / Math.max(1, tvs.w))));
        } else {
            var cw = c3.clientWidth || 1, ch = c3.clientHeight || 1;
            W = RES3; H = Math.max(150, Math.min(400, Math.round(RES3 * ch / cw)));
        }
        var C = camera3(dt);
        if (!C) { requestAnimationFrame(frame3); return; }
        if (c3.width !== W || c3.height !== H) { c3.width = W; c3.height = H; img3 = null; }
        var g = x3;
        g.imageSmoothingEnabled = false;
        var dirX = Math.cos(C.a), dirY = Math.sin(C.a), plX = -dirY * FOV3, plY = dirX * FOV3;
        // les lumières : torches, brasiers, portails… et la lueur du bâton
        var lights = [{ x: C.x, y: C.y, r: 3.2, r2: 10.24, i: 0.55 + (flash3 > 0 ? 0.6 : 0), w: 0 }];
        Object.keys(o3).forEach(function (id) {
            var o = o3[id];
            if (o.v === 0) return;
            var kc = kindOf(o.e);
            var L = kc && LIGHTS3[kc.k];
            if (!L) return;
            var fl = kc.k === 'torche' || kc.k === 'brasier' ? 0.9 + 0.12 * Math.sin(now / 80 + o.i * 1.7) : 1;
            lights.push({ x: o.x, y: o.y, r: L[1], r2: L[1] * L[1], i: 1.1 * fl, w: kc.k === 'portail' || kc.k === 'orbe' ? 0.1 : 1 });
        });
        bolts3.forEach(function (b) { if (now - b.t0 < 160) lights.push({ x: b.ex, y: b.ey, r: 3, r2: 9, i: 0.9, w: 0.2 }); });
        // sol et plafond en perspective, éclairés
        if (!img3) img3 = g.createImageData(W, H);
        var buf = new Uint32Array(img3.data.buffer);
        var solPx = texPixels('sol', w3.sol), plafPx = texPixels('plafond', w3.plafond);
        var rdx0 = dirX - plX, rdy0 = dirY - plY, rdx1 = dirX + plX, rdy1 = dirY + plY;
        var half = H / 2, anim = Math.floor(now / 70);
        for (var y = Math.floor(half) + 1; y < H; y++) {
            var rowDist = half / (y - half);
            var stX = rowDist * (rdx1 - rdx0) / W, stY = rowDist * (rdy1 - rdy0) / W;
            var fx = C.x + rowDist * rdx0, fy = C.y + rowDist * rdy0;
            var fog = Math.max(0, 1 - rowDist / 15);
            var yc = H - y - 1, lb = 1, lw = 0;
            for (var x = 0; x < W; x++) {
                if ((x & 3) === 0) { var LL = lumieresAt(fx, fy, lights, now); lb = Math.min(1.3, LL[0]) * fog; lw = LL[1] * fog; }
                var cx = Math.floor(fx), cy = Math.floor(fy);
                var tx = (64 * (fx - cx)) & 63, ty = (64 * (fy - cy)) & 63;
                var row = w3.rows[cy], cc = row ? row[cx] : null, px = solPx;
                if (cc && w3.sols[cc]) {
                    px = texPixels('s' + cc, w3.sols[cc]);
                    if (w3.sols[cc].p === 'lave' || w3.sols[cc].p === 'eau') { tx = (tx + anim) & 63; ty = (ty + (anim >> 1)) & 63; }
                }
                var bb = (cc && w3.sols[cc] && w3.sols[cc].p === 'lave') ? Math.max(lb, 0.9 * fog + 0.1) : lb;
                var c = px ? px[ty * 64 + tx] : 0xff333333;
                var r = c & 255, gg = (c >> 8) & 255, bl = (c >> 16) & 255;
                buf[y * W + x] = 0xff000000 | (Math.min(255, bl * bb) << 16) | (Math.min(255, gg * bb + lw * 30) << 8) | Math.min(255, r * bb + lw * 60);
                var cpx = plafPx ? plafPx[ty * 64 + tx] : 0xff222222;
                var cr = cpx & 255, cg = (cpx >> 8) & 255, cbl = (cpx >> 16) & 255, cb2 = lb * 0.8;
                buf[yc * W + x] = 0xff000000 | (Math.min(255, cbl * cb2) << 16) | (Math.min(255, cg * cb2 + lw * 20) << 8) | Math.min(255, cr * cb2 + lw * 45);
                fx += stX; fy += stY;
            }
        }
        g.putImageData(img3, 0, 0);
        // les murs
        var zb = new Float32Array(W);
        for (var xw = 0; xw < W; xw++) {
            var cam = 2 * xw / W - 1, rdx = dirX + plX * cam, rdy = dirY + plY * cam;
            var mapX = Math.floor(C.x), mapY = Math.floor(C.y);
            var ddx = Math.abs(1 / rdx), ddy = Math.abs(1 / rdy), stepX, stepY, sdx, sdy, side = 0, wch = null;
            if (rdx < 0) { stepX = -1; sdx = (C.x - mapX) * ddx; } else { stepX = 1; sdx = (mapX + 1 - C.x) * ddx; }
            if (rdy < 0) { stepY = -1; sdy = (C.y - mapY) * ddy; } else { stepY = 1; sdy = (mapY + 1 - C.y) * ddy; }
            for (var n = 0; n < 128; n++) {
                if (sdx < sdy) { sdx += ddx; mapX += stepX; side = 0; } else { sdy += ddy; mapY += stepY; side = 1; }
                if (mapY < 0 || mapY >= w3.rows.length || mapX < 0 || mapX >= w3.rows[mapY].length) { wch = '#'; break; }
                var mc = w3.rows[mapY][mapX];
                if (!marchable3(mc)) { wch = mc; break; }
            }
            var perp = side === 0 ? sdx - ddx : sdy - ddy;
            if (perp < 0.01) perp = 0.01;
            zb[xw] = perp;
            if (!wch) continue;
            var lh = H / perp, top = H / 2 - lh / 2;
            var wx = side === 0 ? C.y + perp * rdy : C.x + perp * rdx;
            wx -= Math.floor(wx);
            var tex = Math.floor(wx * 64);
            if ((side === 0 && rdx > 0) || (side === 1 && rdy < 0)) tex = 63 - tex;
            g.drawImage(texture3(wch), tex, 0, 1, 64, xw, top, 1, lh);
            var hx = C.x + perp * rdx * 0.98, hy = C.y + perp * rdy * 0.98;
            var WL = lumieresAt(hx, hy, lights, now), wfog = Math.max(0, 1 - perp / 15);
            var bri = Math.min(1.25, WL[0]) * wfog * (side ? 0.82 : 1);
            if (bri < 0.99) { g.fillStyle = 'rgba(0,0,0,' + Math.min(0.95, 1 - bri).toFixed(2) + ')'; g.fillRect(xw, top, 1, lh); }
            if (WL[1] * wfog > 0.05) { g.fillStyle = 'rgba(255,140,50,' + Math.min(0.35, WL[1] * wfog * 0.25).toFixed(2) + ')'; g.fillRect(xw, top, 1, lh); }
        }
        // les objets, créatures et autres joueurs (de loin à près)
        var list = [];
        Object.keys(o3).forEach(function (id) {
            var o = o3[id];
            if (o.v === 0) return;
            var k = o.dur > 0 ? Math.min(1, (now - o.t0) / (o.dur * 1000)) : 1;
            var kc = kindOf(o.e);
            list.push({ x: o.fx + (o.x - o.fx) * k, y: o.fy + (o.y - o.fy) * k, im: image3(o, now), s: o.s || 1, h: o.h || 0, glow: !!(kc && LIGHTS3[kc.k]) });
        });
        Object.keys(p3).forEach(function (id) {
            var p = p3[id];
            if (C.id != null && String(C.id) === id) return;   // celui qu'on regarde jouer
            if (!p.im && !p.loading && p.f) {
                p.loading = true;
                renderFigure(p.f, function (img) { p.im = img; });
            }
            list.push({ x: p.x, y: p.y, im: p.im || image3({ e: '🧍' }, now), s: 1, h: 0, n: p.n });
        });
        list.forEach(function (s) { s.d = (s.x - C.x) * (s.x - C.x) + (s.y - C.y) * (s.y - C.y); });
        list.sort(function (a, b) { return b.d - a.d; });
        var inv = 1 / (plX * dirY - dirX * plY);
        var proj = function (wx2, wy2) {
            var sx2 = wx2 - C.x, sy2 = wy2 - C.y;
            return { tX: inv * (dirY * sx2 - dirX * sy2), tY: inv * (-plY * sx2 + plX * sy2) };
        };
        list.forEach(function (s) {
            if (!s.im) return;
            var pr = proj(s.x, s.y), tX = pr.tX, tY = pr.tY;
            if (tY <= 0.15) return;
            var scx = (W / 2) * (1 + tX / tY), unit = H / tY;
            var iw = s.im.naturalWidth || s.im.width || 1, ih = s.im.naturalHeight || s.im.height || 1;
            var sh = unit * 0.9 * s.s, sw = sh * iw / ih;
            var bottom = H / 2 + unit * 0.5 - s.h * unit, topY = bottom - sh;
            var x0 = Math.floor(scx - sw / 2), x1 = Math.floor(scx + sw / 2);
            var SL = lumieresAt(s.x, s.y, lights, now);
            var b = s.glow ? 1 : Math.max(0.12, Math.min(1.25, SL[0]) * Math.max(0, 1 - Math.sqrt(s.d) / 15));
            g.filter = b < 0.98 || b > 1.02 ? 'brightness(' + b.toFixed(2) + ')' : 'none';
            for (var xx = Math.max(0, x0); xx < Math.min(W, x1); xx++) {
                if (tY >= zb[xx]) continue;
                g.drawImage(s.im, Math.floor((xx - (scx - sw / 2)) * iw / sw), 0, 1, ih, xx, topY, 1, sh);
            }
            g.filter = 'none';
            if (s.n && tY < 9 && scx > 0 && scx < W && tY < zb[Math.max(0, Math.min(W - 1, Math.floor(scx)))]) {
                g.font = 'bold 9px Ubuntu,Arial,sans-serif';
                g.textAlign = 'center';
                g.fillStyle = '#000'; g.fillText(s.n, scx + 1, topY - 2);
                g.fillStyle = '#fff'; g.fillText(s.n, scx, topY - 3);
            }
        });
        // les tirs (les siens et ceux des autres)
        g.globalCompositeOperation = 'lighter';
        bolts3 = bolts3.filter(function (b) { return now - b.t0 < 300; });
        bolts3.forEach(function (b) {
            var age = (now - b.t0) / 300, pts = [];
            for (var k2 = 0; k2 <= 12; k2++) {
                var t2 = k2 / 12, wx3 = b.x + (b.ex - b.x) * t2, wy3 = b.y + (b.ey - b.y) * t2;
                var p2 = proj(wx3, wy3);
                if (p2.tY <= 0.12) continue;
                var sxp = (W / 2) * (1 + p2.tX / p2.tY);
                if (sxp < -50 || sxp > W + 50) continue;
                if (sxp >= 0 && sxp < W && p2.tY > zb[Math.floor(sxp)] + 0.05) continue;
                pts.push([sxp, H / 2 + (0.5 - 0.42) * H / p2.tY, p2.tY]);
            }
            if (pts.length > 1 && age < 0.6) {
                g.strokeStyle = 'rgba(120,200,255,' + (0.8 * (1 - age)).toFixed(2) + ')';
                g.lineWidth = 3;
                g.beginPath(); g.moveTo(pts[0][0], pts[0][1]);
                for (var q = 1; q < pts.length; q++) g.lineTo(pts[q][0], pts[q][1]);
                g.stroke();
                g.strokeStyle = 'rgba(255,255,255,' + (0.9 * (1 - age)).toFixed(2) + ')'; g.lineWidth = 1; g.stroke();
            }
            var pe = proj(b.ex, b.ey);
            if (pe.tY > 0.12) {
                var ex = (W / 2) * (1 + pe.tX / pe.tY), ey = H / 2 + (0.5 - 0.42) * H / pe.tY, rr = Math.max(3, (b.hit ? 26 : 12) / pe.tY) * (0.5 + age);
                if (ex > -40 && ex < W + 40 && pe.tY < (zb[Math.max(0, Math.min(W - 1, Math.floor(ex)))] || 99) + 0.3) {
                    var sg = g.createRadialGradient(ex, ey, 0, ex, ey, rr);
                    sg.addColorStop(0, 'rgba(255,255,255,' + (1 - age) + ')'); sg.addColorStop(0.4, b.hit ? 'rgba(255,200,80,' + (1 - age) + ')' : 'rgba(120,200,255,' + (0.7 - age * 0.7) + ')'); sg.addColorStop(1, 'rgba(0,0,0,0)');
                    g.fillStyle = sg; g.beginPath(); g.arc(ex, ey, rr, 0, 6.3); g.fill();
                }
            }
        });
        g.globalCompositeOperation = 'source-over';
        if (!v3.on) {
            // l'écran de la room : on regarde quelqu'un jouer, ou le donjon tourne en attendant un joueur
            var tvTxt = C.id != null ? '🎮 ' + (C.n || 'Un joueur') + ' joue' : '🛋 Assieds-toi pour jouer !';
            g.font = 'bold ' + Math.max(9, Math.round(H / 14)) + 'px Ubuntu,Arial,sans-serif';
            g.textAlign = 'center';
            var tw = g.measureText(tvTxt).width + 14, th = Math.max(13, Math.round(H / 10));
            g.fillStyle = 'rgba(0,0,0,.55)';
            g.fillRect(W / 2 - tw / 2, H - th - 4, tw, th);
            g.fillStyle = C.id != null ? '#7fdcff' : (Math.floor(now / 600) % 2 ? '#ffe066' : '#ffffff');
            g.fillText(tvTxt, W / 2, H - 4 - th * 0.28);
            g.textAlign = 'left';
            // un léger balayage d'écran de télé
            g.fillStyle = 'rgba(255,255,255,0.035)';
            for (var sl = (Math.floor(now / 40) % 3); sl < H; sl += 3) g.fillRect(0, sl, W, 1);
            requestAnimationFrame(frame3);
            return;
        }
        // le bâton magique et le viseur
        var bx = W * 0.72, by = H, bob = Math.sin(now / 260) * (keys3.KeyW || keys3.KeyS || keys3.ArrowUp || keys3.ArrowDown ? 3 : 0.8);
        g.strokeStyle = '#4a2c14'; g.lineWidth = 6;
        g.beginPath(); g.moveTo(bx + 30, by + 4); g.lineTo(bx - 4, by - H * 0.28 + bob); g.stroke();
        g.strokeStyle = '#8b5a2b'; g.lineWidth = 3;
        g.beginPath(); g.moveTo(bx + 28, by + 4); g.lineTo(bx - 5, by - H * 0.28 + bob); g.stroke();
        var orb = flash3 > 0 ? 11 + flash3 : 8 + Math.sin(now / 200) * 1.5;
        var oy = by - H * 0.3 + bob;
        var og = g.createRadialGradient(bx - 5, oy, 1, bx - 5, oy, orb * 2.2);
        og.addColorStop(0, '#ffffff'); og.addColorStop(0.35, flash3 > 0 ? '#ffe27a' : '#7fdcff'); og.addColorStop(1, 'rgba(0,0,0,0)');
        g.fillStyle = og; g.beginPath(); g.arc(bx - 5, oy, orb * 2.2, 0, 6.3); g.fill();
        if (flash3 > 0) flash3--;
        g.strokeStyle = 'rgba(255,255,255,0.85)'; g.lineWidth = 1;
        g.beginPath(); g.moveTo(W / 2 - 6, H / 2); g.lineTo(W / 2 - 2, H / 2); g.moveTo(W / 2 + 2, H / 2); g.lineTo(W / 2 + 6, H / 2);
        g.moveTo(W / 2, H / 2 - 6); g.lineTo(W / 2, H / 2 - 2); g.moveTo(W / 2, H / 2 + 2); g.lineTo(W / 2, H / 2 + 6); g.stroke();
        // blessé : un voile rouge sur les bords
        if (hurt3 > 0) {
            var vg = g.createRadialGradient(W / 2, H / 2, H * 0.3, W / 2, H / 2, W * 0.7);
            vg.addColorStop(0, 'rgba(255,0,0,0)'); vg.addColorStop(1, 'rgba(200,0,0,' + (hurt3 / 20).toFixed(2) + ')');
            g.fillStyle = vg; g.fillRect(0, 0, W, H);
            hurt3--;
        }
        // la carte
        if (mini3 && w3.rows.length <= 48) {
            var cs = Math.max(2, Math.floor(70 / Math.max(w3.rows.length, w3.rows[0].length)));
            g.globalAlpha = 0.75;
            g.fillStyle = '#000'; g.fillRect(4, 4, w3.rows[0].length * cs + 2, w3.rows.length * cs + 2);
            for (var my = 0; my < w3.rows.length; my++) for (var mx = 0; mx < w3.rows[my].length; mx++) {
                var mc2 = w3.rows[my][mx];
                if (!marchable3(mc2)) { g.fillStyle = mc2 === 'P' ? '#c58a3a' : '#9aa0b5'; g.fillRect(5 + mx * cs, 5 + my * cs, cs, cs); }
                else if (mc2 !== '.' && mc2 !== ' ') { g.fillStyle = '#c2410c'; g.fillRect(5 + mx * cs, 5 + my * cs, cs, cs); }
            }
            Object.keys(p3).forEach(function (id) { g.fillStyle = '#6cb6ff'; g.fillRect(5 + p3[id].x * cs - 1, 5 + p3[id].y * cs - 1, 3, 3); });
            g.fillStyle = '#ffe066';
            g.beginPath(); g.arc(5 + C.x * cs, 5 + C.y * cs, 2, 0, 6.3); g.fill();
            g.strokeStyle = '#ffe066'; g.beginPath(); g.moveTo(5 + C.x * cs, 5 + C.y * cs); g.lineTo(5 + (C.x + dirX * 1.5) * cs, 5 + (C.y + dirY * 1.5) * cs); g.stroke();
            g.globalAlpha = 1;
        }
        requestAnimationFrame(frame3);
    }

    function onMsg3(d) {
        if (d.t === 'w3d') {
            w3 = { room: d.room, rows: (d.rows || []).map(function (r) { return String(r).split(''); }), murs: d.murs || {}, sols: d.sols || {},
                sol: defTex(d.sol, { p: 'uni', c: '#3a3a3a' }), plafond: defTex(d.plafond, { p: 'uni', c: '#1b1b2a' }),
                lumiere: typeof d.lumiere === 'number' ? d.lumiere : 1 };
            tex3 = {};
            texData3 = {};
            idle3 = null;
            if (scr3) demarrer3();
            if (win3 && win3.titre && d.titre) win3.titre.textContent = '⚔ ' + d.titre;
        } else if (d.t === 'm3d') {
            if (w3 && w3.rows[d.y] && typeof d.c === 'string') w3.rows[d.y][d.x] = d.c.charAt(0);
        } else if (d.t === 'v3d') {
            if (d.fix) { v3.x = +d.x; v3.y = +d.y; sent3 = null; return; }
            if (d.on) {
                v3.x = +d.x; v3.y = +d.y; v3.a = +d.a || 0;
                ouvrir3();
            } else {
                fermer3();
            }
        } else if (d.t === 'o3d') {
            if (d.reset) o3 = {};
            (d.del || []).forEach(function (id) { delete o3[id]; });
            var now = performance.now();
            (d.up || []).forEach(function (u) {
                var o = o3[u.i];
                if (!o) {
                    o = o3[u.i] = { i: u.i, x: u.x, y: u.y, fx: u.x, fy: u.y, t0: now, dur: 0 };
                } else if (o.x !== u.x || o.y !== u.y) {
                    var k = o.dur > 0 ? Math.min(1, (now - o.t0) / (o.dur * 1000)) : 1;
                    o.fx = o.fx + (o.x - o.fx) * k; o.fy = o.fy + (o.y - o.fy) * k; o.t0 = now;
                }
                var key = u.img ? 'm:' + u.img.m + (u.img.h || '') : 'e:' + u.e;
                if (key !== o.key) { o.key = key; o.im = null; o.loading = false; }
                o.x = u.x; o.y = u.y; o.dur = +u.d || 0; o.s = +u.s || 1; o.h = +u.h || 0; o.v = u.v === 0 ? 0 : 1;
                o.img = u.img || null; o.e = u.e;
                if (!o.dur) { o.fx = o.x; o.fy = o.y; }
            });
        } else if (d.t === 'p3d') {
            var seen = {};
            (d.l || []).forEach(function (p) {
                seen[p.u] = true;
                var q = p3[p.u] || (p3[p.u] = {});
                if (q.f !== p.f) { q.f = p.f; q.im = null; q.loading = false; }
                q.x = +p.x; q.y = +p.y; q.a = +p.a; q.n = String(p.n || '');
            });
            Object.keys(p3).forEach(function (u) { if (!seen[u]) delete p3[u]; });
        } else if (d.t === 't3d') {
            bolts3.push({ x: +d.x, y: +d.y, ex: +d.ex, ey: +d.ey, hit: !!d.hit, t0: performance.now() });
            if (bolts3.length > 30) bolts3.shift();
            var mine = Math.abs(+d.x - v3.x) < 0.6 && Math.abs(+d.y - v3.y) < 0.6;
            if (!mine) kit('tir', 0.25);
            if (d.hit) kit('impact', mine ? 0.6 : 0.3);
        }
    }

    // --- obscurité : un voile noir percé par les lumières (joueurs, torches, cases…) -------------------
    var dark = null, darkLights = [], dCanvas = null, dCtx = null, dLooping = false;

    function setDark(d, lights) {
        dark = d && typeof d.o === 'number' ? { o: Math.max(0, Math.min(0.97, d.o)), c: COLOR_OK.test(d.c || '') ? d.c : '#05060c' } : null;
        darkLights = Array.isArray(lights) ? lights.slice(0, 120) : [];
        if (dark) {
            if (!dCanvas || !document.body.contains(dCanvas)) {
                dCanvas = el('canvas', 'position:fixed;left:0;top:0;width:100vw;height:100vh;z-index:36;pointer-events:none');
                document.body.appendChild(dCanvas);
                dCtx = dCanvas.getContext('2d');
            }
            if (!dLooping) { dLooping = true; requestAnimationFrame(darkFrame); }
        } else if (dCanvas) {
            dCanvas.remove();
            dCanvas = null;
        }
    }

    function hexRgb(c) {
        shadeCtx.fillStyle = '#000';
        shadeCtx.fillStyle = c;
        var h = shadeCtx.fillStyle;
        if (h[0] !== '#') return [255, 170, 90];
        return [parseInt(h.substr(1, 2), 16), parseInt(h.substr(3, 2), 16), parseInt(h.substr(5, 2), 16)];
    }

    function darkFrame(now) {
        if (!dark || !dCanvas || currentRoomId() !== overlay.room) {
            dLooping = false;
            if (dCanvas && currentRoomId() !== overlay.room) { dCanvas.remove(); dCanvas = null; dark = null; }
            return;
        }
        var dpr = window.devicePixelRatio || 1, w = window.innerWidth, h = window.innerHeight;
        if (dCanvas.width !== Math.round(w * dpr) || dCanvas.height !== Math.round(h * dpr)) {
            dCanvas.width = Math.round(w * dpr);
            dCanvas.height = Math.round(h * dpr);
        }
        var g = dCtx;
        g.setTransform(dpr, 0, 0, dpr, 0, 0);
        g.globalCompositeOperation = 'source-over';
        g.clearRect(0, 0, w, h);
        var rgb = hexRgb(dark.c);
        g.fillStyle = 'rgba(' + rgb[0] + ',' + rgb[1] + ',' + rgb[2] + ',' + dark.o + ')';
        g.fillRect(0, 0, w, h);
        // l'échelle du zoom de la room (pour la taille des halos)
        var scale = 1;
        try {
            var eng = api.getRoomEngine(), cvs = eng.getRoomInstanceRenderingCanvas(overlay.room, 1);
            if (cvs) scale = Math.abs(typeof eng.getCanvasTransformScale === 'function' ? eng.getCanvasTransformScale(cvs) : (cvs.scale || 1)) || 1;
        } catch (e) { /* rien */ }
        var spots = [];
        darkLights.forEach(function (L) {
            var pt = null;
            if (L.k) {
                var p = String(L.k).split(':'), r = null;
                try { r = p[0] === '-1' ? sprRect(p[1]) : api.getRoomEngine().getRoomObjectBoundingRectangle(overlay.room, +p[1], +p[0], 1); } catch (e) { r = null; }
                if (r) pt = { x: r.x + r.width / 2, y: r.y + r.height * 0.62 };
            } else {
                pt = pAnchor({ x: +L.x, y: +L.y, z: +L.z || 0 });
            }
            if (pt) spots.push({ x: pt.x, y: pt.y, r: (+L.r || 3) * 42 * scale, c: L.c || null, f: 1 });
        });
        // les créatures et objets lumineux (torches, brasiers, portail…) éclairent tout seuls
        Object.keys(spr).forEach(function (id) {
            var s = spr[id];
            if (!s.kind || !LIGHTS3[s.kind.k] || s.el.style.display === 'none') return;
            var r = sprRect(id);
            if (!r) return;
            var L = LIGHTS3[s.kind.k];
            var fl = s.kind.k === 'torche' || s.kind.k === 'brasier' ? 0.92 + 0.1 * Math.sin(now / 85 + +id * 1.7) : 1;
            spots.push({ x: r.x + r.width / 2, y: r.y + r.height * 0.45, r: L[1] * 40 * scale * fl, c: L[0], f: fl });
        });
        // on perce le voile…
        g.globalCompositeOperation = 'destination-out';
        spots.forEach(function (s) {
            var gr = g.createRadialGradient(s.x, s.y, 0, s.x, s.y, s.r);
            gr.addColorStop(0, 'rgba(0,0,0,1)'); gr.addColorStop(0.55, 'rgba(0,0,0,0.75)'); gr.addColorStop(1, 'rgba(0,0,0,0)');
            g.fillStyle = gr;
            g.beginPath(); g.ellipse(s.x, s.y, s.r, s.r * 0.62, 0, 0, 6.3); g.fill();
        });
        // … et on teinte la lumière (chaude pour les flammes)
        g.globalCompositeOperation = 'lighter';
        spots.forEach(function (s) {
            if (!s.c) return;
            var c = hexRgb(s.c);
            var gr = g.createRadialGradient(s.x, s.y, 0, s.x, s.y, s.r * 0.8);
            gr.addColorStop(0, 'rgba(' + c[0] + ',' + c[1] + ',' + c[2] + ',' + (0.22 * s.f).toFixed(2) + ')'); gr.addColorStop(1, 'rgba(0,0,0,0)');
            g.fillStyle = gr;
            g.beginPath(); g.ellipse(s.x, s.y, s.r * 0.8, s.r * 0.5, 0, 0, 6.3); g.fill();
        });
        g.globalCompositeOperation = 'source-over';
        requestAnimationFrame(darkFrame);
    }

    function onMessage(data) {
        if (!data || typeof data.t !== 'string') return;
        if (data.t === 'fx') {
            playFx(data);
            return;
        }
        if (data.t === 'menu') {
            showMenu(data);
            return;
        }
        if (data.t === 'overlay') {
            overlay = { room: data.room, hud: data.hud || '', bars: data.bars || [], keys: !!data.keys };
            renderOverlay();
            if (data.room === currentRoomId()) {
                // voile et musique de toute la room : appliqués seulement quand ils changent
                var vk = data.veil ? JSON.stringify(data.veil) : '';
                if (vk !== overlayVeilKey) {
                    overlayVeilKey = vk;
                    setVeil(data.veil || null);
                }
                setDark(data.dark || null, data.lights || []);
                setScreen3(data.e3 || null);
                var wk = data.weather ? JSON.stringify(data.weather) : '';
                if (wk !== overlayWeatherKey) {
                    overlayWeatherKey = wk;
                    setWeather(data.weather || null);
                }
                var mk = data.music ? JSON.stringify(data.music) : '';
                if (mk !== overlayMusicKey) {
                    overlayMusicKey = mk;
                    setMusic(data.music || null);
                }
            }
            return;
        }
        if (data.t === 'panel') {
            showPanel(data);
            return;
        }
        if (data.t === 'fx2') {
            onFx2(data);
            return;
        }
        if (data.t === 'media') {
            onMediaMsg(data);
            return;
        }
        if (data.t === 'reset') {
            resetFx(data.room);
            return;
        }
        if (data.t === 'spr') {
            onSpr(data);
            return;
        }
        if (data.t === 'doom' || data.t === 'dmc') {
            if (data.room === currentRoomId()) onDoom(data);
            return;
        }
        if (data.t === 'w3d' || data.t === 'v3d' || data.t === 'o3d' || data.t === 'p3d' || data.t === 'm3d' || data.t === 't3d') {
            if (data.room === currentRoomId() || data.t === 'w3d') onMsg3(data);
            return;
        }
        if (data.t === 'open') {
            open();
            return;
        }
        if (!ui) return;
        switch (data.t) {
            case 'src':
                if (!parts || parts.length !== data.n || data.i === 0) parts = new Array(data.n);
                parts[data.i] = data.s;
                for (var i = 0; i < parts.length; i++) if (parts[i] == null) return;
                ui.text.value = parts.join('');
                parts = null;
                ui.refreshGutter();
                break;
            case 'room':
                ui.setRoom(data);
                break;
            case 'state':
                state = data;
                ui.render();
                break;
            case 'log':
                ui.addLog(data.lvl, data.msg);
                break;
            case 'saved':
                if (data.ok) ui.addLog('ok', 'enregistré ✔');
                else {
                    ui.setError(data.line || 0, data.msg || 'erreur');
                    ui.addLog('err', (data.line ? 'ligne ' + data.line + ' : ' : '') + (data.msg || 'erreur'));
                }
                break;
            case 'export':
                if (!exportParts || exportParts.length !== data.n || data.i === 0) exportParts = new Array(data.n);
                exportParts[data.i] = data.s;
                for (var k = 0; k < exportParts.length; k++) if (exportParts[k] == null) return;
                copyText(exportParts.join(''));
                exportParts = null;
                break;
            case 'denied':
                ui.addLog('err', 'Seul le propriétaire de la room (ou quelqu\'un avec des droits) peut modifier son script.');
                break;
        }
    }

    window.OctanePlugins.register({
        name: 'roomscript',
        label: 'Script',
        icon: 'icon-wired',
        onInit: function (a) {
            api = a;
            api.onChannel(CH, function (data) { onMessage(data); });
        },
        onOpen: open,
        onClose: function () {
            if (api) api.destroyWindow(WIN);
            ui = null;
        }
    });
})();
