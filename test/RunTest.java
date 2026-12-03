package roomscript;

import java.nio.file.*;
import java.util.*;

/** Lance un script sans room : java roomscript.RunTest script.rs test.rs grille=200,apercu=16 */
public class RunTest {
    public static void main(String[] args) throws Exception {
        String src = Files.readString(Path.of(args[0])) + "\n" + Files.readString(Path.of(args[1]));
        Map<String, List<Values.Furni>> tags = new HashMap<>();
        int id = 1000;
        for (String kv : args[2].split(",")) {
            String[] p = kv.split("=");
            List<Values.Furni> l = new ArrayList<>();
            for (int i = 0; i < Integer.parseInt(p[1]); i++) l.add(new Values.Furni(id++));
            tags.put(p[0], l);
        }
        Ast.Program prog = Parser.parse(src);
        Engine e = new Engine(null, null, prog);
        e.testTags = tags;
        e.testEcho = true;
        Engine.Ctx c = new Engine.Ctx();
        c.noWait = false;
        c.locals.put("moi", new Values.Player(1, "lucas"));
        long t0 = System.nanoTime();
        try {
            e.exec(prog.init(), c);
        } catch (ScriptError err) {
            System.out.println("ERREUR " + err);
        } catch (Engine.StopSignal | Engine.ReturnSignal ignored) {
        }
        System.out.printf("(%d instructions, %.1f ms)%n", c.steps, (System.nanoTime() - t0) / 1e6);
    }
}
