package roomscript;

import java.text.Normalizer;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/** Découpe le texte d'un script en jetons. Les mots sont mis en minuscules et sans accents. */
final class Lexer {
    enum T { NUM, STR, ID, TAG, OP, NL, EOF }

    record Tok(T t, String s, double n, int line) {
        /** Forme mot-clé : minuscules (les mots-clés ignorent la casse, pas les noms de variables). */
        String k() {
            return t == T.ID ? s.toLowerCase(Locale.ROOT) : s;
        }

        boolean is(String v) {
            return (t == T.OP || t == T.ID) && k().equals(v);
        }
    }

    /** Accolades échappées (\{ \}) : gardées à part pour ne pas les prendre pour une interpolation. */
    static final char LBRACE = '\u0001', RBRACE = '\u0002';

    static String stripAccents(String s) {
        return Normalizer.normalize(s, Normalizer.Form.NFD).replaceAll("\\p{M}", "");
    }

    static String fold(String s) {
        String n = Normalizer.normalize(s, Normalizer.Form.NFD).replaceAll("\\p{M}", "");
        return n.toLowerCase(Locale.ROOT);
    }

    static List<Tok> lex(String src, int line) {
        List<Tok> out = new ArrayList<>();
        int i = 0, depth = 0, n = src.length();
        while (i < n) {
            char c = src.charAt(i);
            if (c == '\n') {
                if (depth == 0) out.add(new Tok(T.NL, "\n", 0, line));
                line++;
                i++;
                continue;
            }
            if (c == ';') {
                if (depth == 0) out.add(new Tok(T.NL, ";", 0, line));
                i++;
                continue;
            }
            if (c == '\r' || c == ' ' || c == '\t' || c == ' ') {
                i++;
                continue;
            }
            if (c == '/' && i + 1 < n && src.charAt(i + 1) == '/') {
                while (i < n && src.charAt(i) != '\n') i++;
                continue;
            }
            if (Character.isDigit(c)) {
                int s = i;
                while (i < n && Character.isDigit(src.charAt(i))) i++;
                if (i + 1 < n && src.charAt(i) == '.' && Character.isDigit(src.charAt(i + 1))) {
                    i++;
                    while (i < n && Character.isDigit(src.charAt(i))) i++;
                }
                String num = src.substring(s, i);
                out.add(new Tok(T.NUM, num, Double.parseDouble(num), line));
                continue;
            }
            if (Character.isLetter(c) || c == '_') {
                int s = i;
                while (i < n && (Character.isLetterOrDigit(src.charAt(i)) || src.charAt(i) == '_')) i++;
                out.add(new Tok(T.ID, stripAccents(src.substring(s, i)), 0, line));
                continue;
            }
            if (c == '#') {
                int s = ++i;
                while (i < n && (Character.isLetterOrDigit(src.charAt(i)) || src.charAt(i) == '_')) i++;
                if (i == s) throw new ScriptError(line, "un nom de tag est attendu après #");
                out.add(new Tok(T.TAG, fold(src.substring(s, i)), 0, line));
                continue;
            }
            if (c == '"' || c == '“' || c == '«') {
                char close = c == '"' ? '"' : (c == '“' ? '”' : '»');
                StringBuilder sb = new StringBuilder();
                int startLine = line;
                i++;
                while (true) {
                    if (i >= n || src.charAt(i) == '\n')
                        throw new ScriptError(startLine, "guillemet fermant manquant");
                    char d = src.charAt(i);
                    if (d == close) {
                        i++;
                        break;
                    }
                    if (d == '\\' && i + 1 < n) {
                        char e = src.charAt(i + 1);
                        switch (e) {
                            case 'n' -> sb.append('\n');
                            case '{' -> sb.append(LBRACE);
                            case '}' -> sb.append(RBRACE);
                            default -> sb.append(e);
                        }
                        i += 2;
                        continue;
                    }
                    sb.append(d);
                    i++;
                }
                out.add(new Tok(T.STR, sb.toString(), 0, startLine));
                continue;
            }
            String two = i + 1 < n ? src.substring(i, i + 2) : "";
            if (two.equals("==") || two.equals("!=") || two.equals("<=") || two.equals(">=") || two.equals("+=")
                    || two.equals("-=")) {
                out.add(new Tok(T.OP, two, 0, line));
                i += 2;
                continue;
            }
            if ("+-*/%()[],.=<>{}:".indexOf(c) >= 0) {
                if (c == '(' || c == '[' || c == '{') depth++;
                if ((c == ')' || c == ']' || c == '}') && depth > 0) depth--;
                out.add(new Tok(T.OP, String.valueOf(c), 0, line));
                i++;
                continue;
            }
            throw new ScriptError(line, "caractère inattendu « " + c + " »");
        }
        out.add(new Tok(T.NL, "\n", 0, line));
        out.add(new Tok(T.EOF, "", 0, line));
        return out;
    }
}
