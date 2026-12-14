import java.time.*;

class Cobranca {
    LocalDateTime vencimento() { return LocalDateTime.now(); }
    Instant amanha(Instant i) { return i.plus(24, ChronoUnit.HOURS); }
    boolean bissexto(int ano) { return ano % 4 == 0; }
    String fuso() { return "-03:00"; }
}
