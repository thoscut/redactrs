<a id="erste-schritte"></a>

# Erste Schritte mit der Oberfläche

Diese Seite ist für alle, die einen Kontoauszug oder eine Rechnung schwärzen
wollen und **nicht** mit der Kommandozeile arbeiten. Sie braucht etwa zehn
Minuten. Wer danach mehr wissen will, findet alles Weitere unter
[Grafische Oberfläche](oberflaeche.md).

## Worum es geht, in einem Satz

redact-rs entfernt Angaben wie IBAN, Kontonummer oder Telefonnummer **aus der
Datei** — nicht nur aus dem Bild — und schreibt das Ergebnis als neue Datei
neben das Original. Das Original bleibt unverändert.

## Was Sie vorher wissen sollten

Das Programm **findet nicht alles von selbst.** Es sucht nach Mustern: eine
IBAN sieht immer ähnlich aus, eine Telefonnummer auch. **Namen, Anschriften,
Verwendungszwecke und Text in eingescannten Seiten** sehen nicht nach einem
Muster aus — die müssen Sie selbst markieren. Die Oberfläche erinnert Sie
daran mit dem Satz „Nie gesucht: …“ unter der Trefferzahl.

Eine hohe Trefferzahl heißt also nicht „fertig“, sondern „das hat das
Programm übernommen — der Rest ist Ihre Aufgabe“.

## Probieren ohne eigene Daten

Wer zuerst üben möchte, erzeugt einen erfundenen Kontoauszug:

```bash
redact-rs --write-demo kontoauszug.pdf
```

Unter Windows geht das in der Eingabeaufforderung im Ordner der entpackten
Dateien mit `redact-rs.exe --write-demo kontoauszug.pdf`. Die Datei enthält
nur Musterdaten („Max Mustermann“) und eignet sich für alle Schritte unten.

## In fünf Schritten zur geschwärzten Datei

### 1. Öffnen

Programm starten (unter Windows: Doppelklick auf `redact-rs-gui.exe`) und das
PDF ins Fenster ziehen oder „Öffnen“ wählen (Strg+O). Ist die Datei mit einem
Passwort geschützt, fragt das Programm danach.

Gleich nach dem Öffnen sucht das Programm. Rechts steht die **Trefferliste**,
auf der Seite ist jeder Treffer farbig umrahmt.

### 2. Treffer durchsehen

Gehen Sie die Liste von oben nach unten durch. Ein Klick auf einen Eintrag
springt zur Stelle im Dokument.

* **Häkchen gesetzt** heißt: wird geschwärzt.
* **Häkchen entfernen**, wenn etwas stehen bleiben soll — etwa die Telefonnummer
  der Bank, die ohnehin öffentlich ist.

### 3. Fehlendes selbst markieren

Jetzt kommt der wichtigste Schritt. Sehen Sie **jede Seite** an und suchen Sie,
was noch geschützt werden muss: Ihren Namen, Ihre Anschrift, Namen von
Empfängern, Verwendungszwecke.

Über jede solche Stelle ziehen Sie mit der Maus ein Rechteck. Ohne Maus:
„Rechteck“ (Strg+R) legt eines in der Seitenmitte an, die Pfeiltasten
verschieben es, Strg+Pfeil ändert die Größe. Ein falsches Rechteck löscht die
Entf-Taste; Strg+Z nimmt jeden Schritt zurück.

**Steht Ihr Name auf mehreren Seiten?** Ziehen Sie das Rechteck einmal über
den Namen. Rechts unter „Auswahl“ erscheint dann der Knopf
„„Ihr Name“ überall schwärzen“. Er markiert den Namen auf allen anderen Seiten
mit. Sehen Sie trotzdem jede Seite an: ein Name, der am Zeilenende
umgebrochen ist, wird so nicht gefunden.

Wollen Sie sehen, wie das Ergebnis aussehen wird, setzen Sie rechts unter
„Ausgabe“ das Häkchen **„Ergebnis zeigen“**: dann stehen da schwarze Balken statt
farbiger Rahmen.

### 4. Exportieren

„Exportieren“ (Strg+S) schreibt eine **neue** Datei, standardmäßig mit dem
Zusatz `_geschwaerzt` im Namen. Das Original wird nie überschrieben.

Gleich danach prüft das Programm die neue Datei: es sucht darin nach allen
Texten, die gerade entfernt wurden. Das Ergebnis steht unten in der
Statuszeile. Steht dort eine Warnung, lesen Sie sie, bevor Sie weitermachen.
Haben Sie eine Seite nie aufgeschlagen, sagt die Warnung auch das — „Seite 4
nie angesehen“. Blättern Sie dorthin, prüfen Sie die Seite und exportieren
Sie noch einmal.

### 5. Ergebnis ansehen und richtig weitergeben

Öffnen Sie die neue Datei — in redact-rs selbst oder in Ihrem gewohnten
PDF-Betrachter — und sehen Sie jede Seite an. Dann:

* **Die richtige Datei verschicken.** Die Verwechslung von Original und
  Ergebnis ist der häufigste Fehler überhaupt. Die richtige trägt
  `_geschwaerzt` im Namen. Der Knopf „Im Ordner zeigen“ unten rechts öffnet
  den Ordner mit genau dieser Datei.
* **Das Protokoll nicht mitschicken.** Neben der Ausgabe entsteht eine Datei
  mit `_audit` im Namen. Sie hält fest, was geschwärzt wurde, und kann dazu
  Klartext enthalten. Sie gehört zu Ihren Unterlagen, nicht zum Empfänger.
  Dasselbe gilt für eine gespeicherte Review-Datei (`_review`).

## Was die Farben bedeuten

| Zeichen | Farbe | Bedeutung |
|---|---|---|
| ● Kreis | blau | Ein Muster hat das gefunden (IBAN, BIC, …) |
| ◆ Raute | grün | steht auf Ihrer Liste „schwärzen“ |
| ■ Quadrat | rot | steht auf Ihrer Liste „schützen“ — bleibt stehen |
| ▲ Dreieck | orange | haben Sie selbst gezogen |

## Wörter, die Ihnen begegnen

| Wort | Bedeutung |
|---|---|
| **Treffer** | eine Stelle, die das Programm als schützenswert vorschlägt |
| **Schwärzung** | ein Treffer, der beim Export wirklich entfernt wird (Häkchen gesetzt) |
| **Muster** | eine Suchregel, etwa „IBAN“; die Liste steht unter „Muster einzeln“ |
| **Buchungsliste** | eine selbst geschriebene Tabelle mit Wörtern, die immer geschwärzt (oder immer geschützt) werden sollen — praktisch für den eigenen Namen ([Einzelheiten](kommandozeile.md#buchungsliste)) |
| **Polsterung** | wie weit der schwarze Balken über den Text hinausreicht |
| **Review** | der gespeicherte Arbeitsstand: welche Treffer an- und abgewählt sind. Enthält die Treffer im Klartext |
| **Protokoll / Audit-Log** | Nachweis, was beim Export geschehen ist. Enthält unter Umständen Klartext |
| **NICHT GEPRÜFT** | ein Teil der Datei konnte nicht gelesen werden; was dort steht, ist **nicht** geschwärzt. Diese Stelle von Hand prüfen |

## Hilfe im Programm

**F1** oder der Knopf „Hilfe“ unten rechts öffnet diese Anleitung samt allen
anderen Seiten im Browser — ohne Internet, die Seiten liegen im Ordner
`doku` neben dem Programm.

## Wenn etwas nicht klappt

* **Ein Wort wird nicht gefunden, obwohl es da steht.** Das ist bei Namen der
  Normalfall (siehe oben). Rechteck darüber ziehen.
* **Eine eingescannte Seite zeigt gar keine Treffer.** Das Programm kann Text
  in Bildern nicht lesen. Rechtecke von Hand ziehen — sie werden im Bild
  wirklich überschrieben ([Einzelheiten](bilder.md)).
* **„NICHT GEPRÜFT“ in der Statuszeile.** Siehe Wörterliste oben; mehr unter
  [Was dieses Werkzeug nicht leistet](grenzen.md).

Wer sicher wissen will, dass ein bestimmter Text nicht mehr in der Datei
steht, liest danach [Prüfen, ob die Schwärzung gewirkt hat](pruefen.md).
