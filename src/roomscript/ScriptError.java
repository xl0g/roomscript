package roomscript;

/** Une erreur dans le script, avec sa ligne. */
final class ScriptError extends RuntimeException {
    final int line;

    ScriptError(int line, String message) {
        super(message, null, false, false);
        this.line = line;
    }

    @Override
    public String toString() {
        return "ligne " + line + " : " + getMessage();
    }
}
