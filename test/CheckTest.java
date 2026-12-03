package roomscript;

import java.nio.file.*;
import java.util.*;

/** Vérifie les scripts de test/cases (Checker) et lance leurs blocs « test ». */
public class CheckTest {
    public static void main(String[] args) throws Exception {
        List<Path> files = new ArrayList<>();
        try (var ds = Files.newDirectoryStream(Path.of(args[0]), "*.rs")) {
            for (Path p : ds) files.add(p);
        }
        Collections.sort(files);
        for (Path p : files) {
            Ast.Program prog;
            try {
                prog = Parser.parse(Files.readString(p));
            } catch (ScriptError e) {
                continue; // les erreurs de syntaxe sont testées ailleurs
            }
            List<Checker.Diag> d = Checker.check(prog, null);
            System.out.println("== " + p.getFileName() + " : " + d.size() + " remarque(s)");
            for (Checker.Diag x : d) System.out.println("   " + (x.error() ? "ERREUR " : "attention ") + x);
            for (Ast.Test t : prog.tests()) {
                Engine e = new Engine(null, null, prog);
                e.testPlayer = new Values.Player(1, "lucas");
                Engine.Ctx c = new Engine.Ctx();
                c.locals.put("moi", e.testPlayer);
                String err = null;
                try {
                    e.exec(prog.init(), c);
                    e.exec(t.body(), c);
                } catch (ScriptError x) {
                    err = x.toString();
                } catch (Engine.StopSignal | Engine.ReturnSignal | Engine.BreakSignal x) {
                }
                System.out.println("   test « " + t.name() + " » : " + (err == null && e.testFailures.isEmpty() ? "OK" : "ÉCHEC " + err + " " + e.testFailures)
                        + " (" + e.testChecks + " vérifs)");
            }
        }
    }
}
