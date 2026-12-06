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
        ['3D', 'monde3d {carte: ["#####", "#...#", "#####"], murs: {"#": "pierre:#777"}, sol: "#333", plafond: "#111"}\nvue3d moi, vrai, 1.5, 1.5   ·   vue3d moi, faux\no = objet3d("👻", 3.5, 1.5)   ·   deplacer3d o, 2.5, 1.5, 0.3   ·   supprimer o\nquand tire … fin   (cible = objet ou joueur touché)   ·   moi.x3d moi.y3d   ·   distance3d(o, moi)   ·   ligne_de_vue(o, moi)\nmur3d_en(x, y)   ·   mur3d x, y, "."  (ouvrir une porte)   ·   exemple complet : La Crypte'],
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
        document.querySelectorAll('canvas').forEach(function (c) {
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
            case 'flash': flash(d.c, d.d); break;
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
            if (s.isImg) s.el.style.width = Math.round(64 * s.size * abs) + 'px';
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

    // --- la vue 3D (raycasting) : le niveau, les objets et les autres joueurs, dessinés ici -------------
    var w3 = null;                       // { room, rows: [[c…]…], murs, sol, plafond }
    var v3 = { on: false, x: 1.5, y: 1.5, a: 0 };
    var o3 = {}, p3 = {};
    var c3 = null, x3 = null, c3Loop = false, keys3 = {}, last3 = 0, lastSend3 = 0, sent3 = null, flash3 = 0, lastShot3 = 0;
    var tex3 = {}, emo3 = {}, quit3 = null, hint3 = null, mini3 = true;
    var RES3 = 420, FOV3 = 0.66, R3 = 0.2;

    function rng(seed) {
        return function () {
            seed |= 0; seed = seed + 0x6D2B79F5 | 0;
            var t = Math.imul(seed ^ seed >>> 15, 1 | seed);
            t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t;
            return ((t ^ t >>> 14) >>> 0) / 4294967296;
        };
    }

    function shade(col, f) {
        var cv = document.createElement('canvas').getContext('2d');
        cv.fillStyle = col;
        var h = cv.fillStyle;
        if (h[0] !== '#') return col;
        var r = parseInt(h.substr(1, 2), 16), g = parseInt(h.substr(3, 2), 16), b = parseInt(h.substr(5, 2), 16);
        var k = function (v) { return Math.max(0, Math.min(255, Math.round(f >= 1 ? v + (255 - v) * (f - 1) : v * f))); };
        return 'rgb(' + k(r) + ',' + k(g) + ',' + k(b) + ')';
    }

    // la texture 64 × 64 d'un caractère de mur
    function texture3(ch) {
        if (tex3[ch]) return tex3[ch];
        var def = (w3 && w3.murs && w3.murs[ch]) || { p: ch === 'P' ? 'porte' : 'brique', c: '#8b3a2b' };
        var cv = document.createElement('canvas');
        cv.width = cv.height = 64;
        var g = cv.getContext('2d');
        var col = typeof def.c === 'string' && COLOR_OK.test(def.c) ? def.c : '#888';
        var R = rng(ch.charCodeAt(0) * 7919 + 13);
        if (def.m) {
            g.fillStyle = '#555';
            g.fillRect(0, 0, 64, 64);
            getMedia(def, function (url) {
                if (!url) return;
                var im = new Image();
                im.onload = function () { g.drawImage(im, 0, 0, 64, 64); };
                im.src = url;
            });
        } else if (def.p === 'brique') {
            g.fillStyle = shade(col, 0.45); g.fillRect(0, 0, 64, 64);
            for (var row = 0; row < 4; row++) for (var bx = -1; bx < 3; bx++) {
                var x0 = bx * 32 + (row % 2) * 16;
                g.fillStyle = shade(col, 0.85 + R() * 0.3);
                g.fillRect(x0 + 1, row * 16 + 1, 30, 14);
                g.fillStyle = 'rgba(0,0,0,0.18)'; g.fillRect(x0 + 1, row * 16 + 12, 30, 3);
            }
        } else if (def.p === 'pierre') {
            g.fillStyle = shade(col, 0.4); g.fillRect(0, 0, 64, 64);
            for (var k = 0; k < 14; k++) {
                var sx = R() * 64, sy = R() * 64, sw = 12 + R() * 18, sh = 9 + R() * 12;
                g.fillStyle = shade(col, 0.75 + R() * 0.45);
                g.beginPath();
                if (g.roundRect) g.roundRect(sx - sw / 2, sy - sh / 2, sw, sh, 4); else g.rect(sx - sw / 2, sy - sh / 2, sw, sh);
                g.fill();
            }
        } else if (def.p === 'bois' || def.p === 'porte') {
            for (var pl = 0; pl < 4; pl++) {
                g.fillStyle = shade(col, 0.85 + R() * 0.25); g.fillRect(pl * 16, 0, 16, 64);
                g.fillStyle = 'rgba(0,0,0,0.35)'; g.fillRect(pl * 16, 0, 1, 64);
                g.strokeStyle = 'rgba(0,0,0,0.15)';
                for (var gr = 0; gr < 3; gr++) { g.beginPath(); var gx = pl * 16 + 3 + R() * 10; g.moveTo(gx, 0); g.bezierCurveTo(gx + 3, 20, gx - 3, 44, gx + 1, 64); g.stroke(); }
            }
            if (def.p === 'porte') {
                g.strokeStyle = shade(col, 0.4); g.lineWidth = 4; g.strokeRect(2, 2, 60, 62);
                g.fillStyle = '#d9b45a'; g.beginPath(); g.arc(50, 34, 3, 0, 6.3); g.fill();
            }
        } else if (def.p === 'metal') {
            var gd = g.createLinearGradient(0, 0, 64, 64);
            gd.addColorStop(0, shade(col, 1.25)); gd.addColorStop(0.5, shade(col, 0.85)); gd.addColorStop(1, shade(col, 1.1));
            g.fillStyle = gd; g.fillRect(0, 0, 64, 64);
            g.strokeStyle = 'rgba(0,0,0,0.4)'; g.strokeRect(1, 1, 62, 30); g.strokeRect(1, 33, 62, 30);
            g.fillStyle = shade(col, 1.4);
            [[5, 5], [58, 5], [5, 27], [58, 27], [5, 37], [58, 37], [5, 59], [58, 59]].forEach(function (r) { g.beginPath(); g.arc(r[0], r[1], 1.8, 0, 6.3); g.fill(); });
        } else {
            g.fillStyle = col; g.fillRect(0, 0, 64, 64);
            for (var n = 0; n < 120; n++) { g.fillStyle = 'rgba(0,0,0,' + (R() * 0.12) + ')'; g.fillRect(R() * 64, R() * 64, 2, 2); }
        }
        tex3[ch] = cv;
        return cv;
    }

    // l'image d'un objet (emoji dessiné, ou image de la bibliothèque)
    function image3(o) {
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

    function libre3(x, y) {
        if (!w3) return false;
        var ix = Math.floor(x), iy = Math.floor(y);
        if (iy < 0 || iy >= w3.rows.length || ix < 0 || ix >= w3.rows[iy].length) return false;
        var c = w3.rows[iy][ix];
        return c === '.' || c === ' ';
    }

    function ouvrir3() {
        if (!c3 || !document.body.contains(c3)) {
            c3 = el('canvas', 'position:fixed;left:0;top:0;width:100vw;height:100vh;z-index:39;image-rendering:pixelated;cursor:crosshair;background:#000');
            x3 = c3.getContext('2d');
            c3.addEventListener('click', function () {
                if (document.pointerLockElement !== c3) { try { c3.requestPointerLock(); } catch (e) { /* rien */ } }
                else tirer3();
            });
            c3.addEventListener('mousemove', function (e) {
                if (document.pointerLockElement === c3) v3.a += (e.movementX || 0) * 0.0028;
            });
            document.body.appendChild(c3);
            quit3 = el('button', 'position:fixed;right:14px;top:14px;z-index:42;border:2px solid rgba(255,255,255,.35);border-radius:8px;'
                + 'background:rgba(20,22,34,.85);color:#fff;font:bold 13px Ubuntu,Arial,sans-serif;padding:6px 12px;cursor:pointer', '✖ Quitter la 3D');
            quit3.type = 'button';
            quit3.addEventListener('click', function () { send({ a: 'q3' }); fermer3(); });
            document.body.appendChild(quit3);
            hint3 = el('div', 'position:fixed;left:50%;bottom:18px;transform:translateX(-50%);z-index:42;pointer-events:none;padding:5px 12px;border-radius:8px;'
                + 'background:rgba(20,22,34,.7);color:#fff;font:12px Ubuntu,Arial,sans-serif', 'Clique pour viser à la souris · ZQSD / WASD / flèches pour bouger · clic ou Espace pour tirer · M : carte · Échap libère la souris');
            document.body.appendChild(hint3);
        }
        v3.on = true;
        sent3 = null;
        if (!c3Loop) {
            c3Loop = true;
            last3 = performance.now();
            requestAnimationFrame(frame3);
        }
    }

    function fermer3() {
        v3.on = false;
        keys3 = {};
        if (document.pointerLockElement === c3) { try { document.exitPointerLock(); } catch (e) { /* rien */ } }
        if (c3) c3.remove();
        if (quit3) quit3.remove();
        if (hint3) hint3.remove();
        c3 = quit3 = hint3 = null;
    }

    function tirer3() {
        var t = performance.now();
        if (t - lastShot3 < 250) return;
        lastShot3 = t;
        flash3 = 8;
        send({ a: 'tir' });
    }

    var CODES3 = { KeyW: 1, KeyS: 1, KeyA: 1, KeyD: 1, ArrowUp: 1, ArrowDown: 1, ArrowLeft: 1, ArrowRight: 1, Space: 1, KeyM: 1 };
    window.addEventListener('keydown', function (e) {
        if (!v3.on || !CODES3[e.code]) return;
        var t = e.target;
        if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return;
        e.preventDefault();
        e.stopPropagation();
        if (e.code === 'Space') { tirer3(); return; }
        if (e.code === 'KeyM') { mini3 = !mini3; return; }
        keys3[e.code] = true;
    }, true);
    window.addEventListener('keyup', function (e) {
        if (CODES3[e.code]) keys3[e.code] = false;
    }, true);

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
        if (!v3.on || !w3 || !c3 || currentRoomId() !== w3.room) {
            c3Loop = false;
            if (v3.on && w3 && currentRoomId() !== w3.room) fermer3();
            return;
        }
        var dt = Math.min(0.1, (now - last3) / 1000);
        last3 = now;
        bouger3(dt);
        var W = RES3, H = Math.max(180, Math.round(RES3 * window.innerHeight / Math.max(1, window.innerWidth)));
        if (c3.width !== W || c3.height !== H) { c3.width = W; c3.height = H; }
        var g = x3;
        g.imageSmoothingEnabled = false;
        // plafond et sol
        var gc = g.createLinearGradient(0, 0, 0, H / 2);
        gc.addColorStop(0, shade(w3.plafond, 1.1)); gc.addColorStop(1, shade(w3.plafond, 0.35));
        g.fillStyle = gc; g.fillRect(0, 0, W, H / 2);
        var gs = g.createLinearGradient(0, H / 2, 0, H);
        gs.addColorStop(0, shade(w3.sol, 0.3)); gs.addColorStop(1, shade(w3.sol, 1.05));
        g.fillStyle = gs; g.fillRect(0, H / 2, W, H / 2);
        var dirX = Math.cos(v3.a), dirY = Math.sin(v3.a), plX = -dirY * FOV3, plY = dirX * FOV3;
        var zb = new Float32Array(W);
        for (var x = 0; x < W; x++) {
            var cam = 2 * x / W - 1, rdx = dirX + plX * cam, rdy = dirY + plY * cam;
            var mapX = Math.floor(v3.x), mapY = Math.floor(v3.y);
            var ddx = Math.abs(1 / rdx), ddy = Math.abs(1 / rdy), stepX, stepY, sdx, sdy, side = 0, ch = null;
            if (rdx < 0) { stepX = -1; sdx = (v3.x - mapX) * ddx; } else { stepX = 1; sdx = (mapX + 1 - v3.x) * ddx; }
            if (rdy < 0) { stepY = -1; sdy = (v3.y - mapY) * ddy; } else { stepY = 1; sdy = (mapY + 1 - v3.y) * ddy; }
            for (var n = 0; n < 128; n++) {
                if (sdx < sdy) { sdx += ddx; mapX += stepX; side = 0; } else { sdy += ddy; mapY += stepY; side = 1; }
                if (mapY < 0 || mapY >= w3.rows.length || mapX < 0 || mapX >= w3.rows[mapY].length) { ch = '#'; break; }
                var c = w3.rows[mapY][mapX];
                if (c !== '.' && c !== ' ') { ch = c; break; }
            }
            var perp = side === 0 ? sdx - ddx : sdy - ddy;
            if (perp < 0.01) perp = 0.01;
            zb[x] = perp;
            if (!ch) continue;
            var lh = H / perp, top = H / 2 - lh / 2;
            var wx = side === 0 ? v3.y + perp * rdy : v3.x + perp * rdx;
            wx -= Math.floor(wx);
            var tx = Math.floor(wx * 64);
            if ((side === 0 && rdx > 0) || (side === 1 && rdy < 0)) tx = 63 - tx;
            g.drawImage(texture3(ch), tx, 0, 1, 64, x, top, 1, lh);
            var dark = Math.min(0.88, (side ? 0.22 : 0) + perp / 13);
            if (dark > 0.02) { g.fillStyle = 'rgba(0,0,0,' + dark.toFixed(2) + ')'; g.fillRect(x, top, 1, lh); }
        }
        // les objets et les autres joueurs (de loin à près)
        var list = [];
        Object.keys(o3).forEach(function (id) {
            var o = o3[id];
            if (o.v === 0) return;
            var k = o.dur > 0 ? Math.min(1, (now - o.t0) / (o.dur * 1000)) : 1;
            list.push({ x: o.fx + (o.x - o.fx) * k, y: o.fy + (o.y - o.fy) * k, im: image3(o), s: o.s || 1, h: o.h || 0 });
        });
        Object.keys(p3).forEach(function (id) {
            var p = p3[id];
            if (!p.im && !p.loading && p.f) {
                p.loading = true;
                renderFigure(p.f, function (img) { p.im = img; });
            }
            list.push({ x: p.x, y: p.y, im: p.im || image3({ e: '🧍' }), s: 1, h: 0, n: p.n });
        });
        list.forEach(function (s) { s.d = (s.x - v3.x) * (s.x - v3.x) + (s.y - v3.y) * (s.y - v3.y); });
        list.sort(function (a, b) { return b.d - a.d; });
        var inv = 1 / (plX * dirY - dirX * plY);
        list.forEach(function (s) {
            if (!s.im) return;
            var sx = s.x - v3.x, sy = s.y - v3.y;
            var tX = inv * (dirY * sx - dirX * sy), tY = inv * (-plY * sx + plX * sy);
            if (tY <= 0.15) return;
            var scx = (W / 2) * (1 + tX / tY);
            var unit = H / tY;
            var iw = s.im.naturalWidth || s.im.width || 1, ih = s.im.naturalHeight || s.im.height || 1;
            var sh = unit * 0.9 * s.s, sw = sh * iw / ih;
            var bottom = H / 2 + unit * 0.5 - s.h * unit;
            var topY = bottom - sh;
            var x0 = Math.floor(scx - sw / 2), x1 = Math.floor(scx + sw / 2);
            for (var xx = Math.max(0, x0); xx < Math.min(W, x1); xx++) {
                if (tY >= zb[xx]) continue;
                var txx = Math.floor((xx - (scx - sw / 2)) * iw / sw);
                g.drawImage(s.im, txx, 0, 1, ih, xx, topY, 1, sh);
            }
            if (s.n && tY < 9 && scx > 0 && scx < W && tY < zb[Math.max(0, Math.min(W - 1, Math.floor(scx)))]) {
                g.font = 'bold 9px Ubuntu,Arial,sans-serif';
                g.textAlign = 'center';
                g.fillStyle = '#000'; g.fillText(s.n, scx + 1, topY - 2);
                g.fillStyle = '#fff'; g.fillText(s.n, scx, topY - 3);
            }
        });
        // le bâton magique et le viseur
        var bx = W * 0.72, by = H;
        g.strokeStyle = '#5a3a1a'; g.lineWidth = 6;
        g.beginPath(); g.moveTo(bx + 30, by + 4); g.lineTo(bx - 4, by - H * 0.28); g.stroke();
        g.strokeStyle = '#8b5a2b'; g.lineWidth = 3;
        g.beginPath(); g.moveTo(bx + 28, by + 4); g.lineTo(bx - 5, by - H * 0.28); g.stroke();
        var orb = flash3 > 0 ? 11 + flash3 : 8 + Math.sin(now / 200) * 1.5;
        var og = g.createRadialGradient(bx - 5, by - H * 0.3, 1, bx - 5, by - H * 0.3, orb * 2.2);
        og.addColorStop(0, '#ffffff'); og.addColorStop(0.35, flash3 > 0 ? '#ffe27a' : '#7fdcff'); og.addColorStop(1, 'rgba(0,0,0,0)');
        g.fillStyle = og; g.beginPath(); g.arc(bx - 5, by - H * 0.3, orb * 2.2, 0, 6.3); g.fill();
        if (flash3 > 0) {
            g.strokeStyle = 'rgba(255,240,160,' + (flash3 / 8) + ')'; g.lineWidth = 2;
            g.beginPath(); g.moveTo(bx - 5, by - H * 0.3); g.lineTo(W / 2, H / 2); g.stroke();
            flash3--;
        }
        g.strokeStyle = 'rgba(255,255,255,0.85)'; g.lineWidth = 1;
        g.beginPath(); g.moveTo(W / 2 - 6, H / 2); g.lineTo(W / 2 - 2, H / 2); g.moveTo(W / 2 + 2, H / 2); g.lineTo(W / 2 + 6, H / 2);
        g.moveTo(W / 2, H / 2 - 6); g.lineTo(W / 2, H / 2 - 2); g.moveTo(W / 2, H / 2 + 2); g.lineTo(W / 2, H / 2 + 6); g.stroke();
        // la carte
        if (mini3 && w3.rows.length <= 48) {
            var cs = Math.max(2, Math.floor(70 / Math.max(w3.rows.length, w3.rows[0].length)));
            g.globalAlpha = 0.75;
            g.fillStyle = '#000'; g.fillRect(4, 4, w3.rows[0].length * cs + 2, w3.rows.length * cs + 2);
            for (var my = 0; my < w3.rows.length; my++) for (var mx = 0; mx < w3.rows[my].length; mx++) {
                var cc = w3.rows[my][mx];
                if (cc !== '.' && cc !== ' ') { g.fillStyle = cc === 'P' ? '#c58a3a' : '#9aa0b5'; g.fillRect(5 + mx * cs, 5 + my * cs, cs, cs); }
            }
            Object.keys(p3).forEach(function (id) { g.fillStyle = '#6cb6ff'; g.fillRect(5 + p3[id].x * cs - 1, 5 + p3[id].y * cs - 1, 3, 3); });
            g.fillStyle = '#ffe066';
            g.beginPath(); g.arc(5 + v3.x * cs, 5 + v3.y * cs, 2, 0, 6.3); g.fill();
            g.strokeStyle = '#ffe066'; g.beginPath(); g.moveTo(5 + v3.x * cs, 5 + v3.y * cs); g.lineTo(5 + (v3.x + dirX * 1.5) * cs, 5 + (v3.y + dirY * 1.5) * cs); g.stroke();
            g.globalAlpha = 1;
        }
        requestAnimationFrame(frame3);
    }

    function onMsg3(d) {
        if (d.t === 'w3d') {
            w3 = { room: d.room, rows: (d.rows || []).map(function (r) { return String(r).split(''); }), murs: d.murs || {},
                sol: typeof d.sol === 'string' && COLOR_OK.test(d.sol) ? d.sol : '#3a3a3a',
                plafond: typeof d.plafond === 'string' && COLOR_OK.test(d.plafond) ? d.plafond : '#1b1b2a' };
            tex3 = {};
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
                    o = o3[u.i] = { x: u.x, y: u.y, fx: u.x, fy: u.y, t0: now, dur: 0 };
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
        }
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
        if (data.t === 'w3d' || data.t === 'v3d' || data.t === 'o3d' || data.t === 'p3d' || data.t === 'm3d') {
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
