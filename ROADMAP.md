# Roadmap

Was als Nächstes kommt, was gerade läuft und was bewusst später kommt. Die
Liste ist ein Arbeitsstand, keine Zusage: was erledigt ist, wandert ins
[`CHANGELOG.md`](CHANGELOG.md) und fliegt hier raus. Was das Werkzeug heute
nicht leistet, steht ausführlich unter
[Was dieses Werkzeug nicht leistet](docs/grenzen.md); diese Datei sagt nur,
in welcher Reihenfolge davon etwas angegangen wird.

Stand: 04.12.2026, veröffentlicht ist
[0.9.0](https://github.com/thoscut/redactrs/releases/tag/v0.9.0).

## In Arbeit

### Nächste Fassung

* Die umsetzbaren Punkte aus dem Fünf-Perspektiven-Review (unten): der Satz
  „Nie gesucht“ in jeder Zusammenfassung, eine Seitenleiste ohne Scheinzahl
  vor dem ersten Dokument und die Einsteigerseite
  [Erste Schritte mit der Oberfläche](docs/erste-schritte.md). Einzelheiten
  im [`CHANGELOG.md`](CHANGELOG.md) unter „Unveröffentlicht“.

## Aus dem Fünf-Perspektiven-Review (Dezember 2026)

Fünf Blickwinkel auf den Stand nach 0.9.0: Technik und Sicherheit,
Gestaltung, Psychologie des Nutzerverhaltens, Pädagogik und ein kritischer
Gesamtblick. Was ohne Entscheidung umsetzbar war, ist umgesetzt (siehe
oben). Hier steht, was offen ist — nach Wirkung geordnet, nicht nach
Blickwinkel. Der Befund dahinter steht jeweils in einem Satz dabei, damit
die Reihenfolge nachprüfbar bleibt.

### Zuerst

* **Gezogenes Rechteck auf alle gleichen Stellen übertragen.**
  *(Kritik, Psychologie.)* Die größte Lücke in der Praxis ist nicht ein
  weiteres Leck im Parser, sondern der Name des Kontoinhabers: kein Muster
  findet ihn, und wer ihn auf Seite 1 von Hand schwärzt, übersieht ihn auf
  Seite 4. Vorschlag: zieht man ein Rechteck über Text, bietet die
  Oberfläche an, „diesen Text überall schwärzen“ — technisch ein Eintrag
  der Buchungsliste, den heute nur kennt, wer CSV schreibt.
* **„vollständig geprüft“ heißt „vollständig gelesen“.** *(Psychologie.)*
  Der Stapel meldet „20 Datei(en): 20 vollständig geprüft“; gemeint ist,
  dass jede Stelle der Datei gelesen werden konnte, verstanden wird „die
  Dateien sind sicher“. Das Wort steht in CLI, Oberfläche, Rückgabewerten
  und Doku — die Umbenennung braucht eine Entscheidung und einen Eintrag
  unter *Geändert*. Bis dahin steht der Satz „Nie gesucht“ direkt darunter.
* **Verwechslung von Original und Ergebnis.** *(Psychologie.)* Die Doku
  nennt sie selbst den „wahrscheinlichsten Fehler überhaupt“, die
  Oberfläche tut nichts dagegen: beide Dateien liegen nebeneinander und
  unterscheiden sich nur im Zusatz. Denkbar: nach dem Export „Im Ordner
  zeigen“ mit markierter Ausgabe, oder ein eigener Unterordner als
  Vorgabe. Letzteres ändert Verhalten und braucht eine Entscheidung.

### Danach

* **Seiten als „durchgesehen“ abhaken.** *(Psychologie.)* Die Doku
  verlangt die Sichtprüfung jeder Seite; die Oberfläche merkt nicht, ob sie
  stattfand. Ein Häkchen je Miniatur und ein Hinweis beim Export, wenn
  Seiten nie gezeigt wurden, machte aus der Bitte einen Ablauf. Kostet
  einen Klick je Seite — deshalb eine Entscheidung, keine Korrektur.
* **Vorschau des Ergebnisses.** *(Gestaltung.)* Auf der Seite stehen
  Rahmen, nicht Balken. Wie die Ausgabe aussieht, sieht man erst nach dem
  Export in einem anderen Programm. Ein Umschalter „Ergebnis zeigen“, der
  die Rechtecke so malt, wie sie geschrieben werden (Balken, weiß, Ersatz),
  schlösse die Lücke zwischen Absicht und Ergebnis.
* **Art des Treffers in der Zeile.** *(Gestaltung, Pädagogik.)* Die
  Trefferliste zeigt Seite und Wert, die Art (IBAN, BIC, Telefon) erst nach
  einem Klick oder in der Sprechblase. Bei „12345678901“ ist ohne Art nicht
  zu sehen, ob das eine Steuer-ID oder eine Kontonummer ist. Braucht eine
  kurze Bezeichnung je Muster, die es heute nicht gibt (nur `id` und lange
  Beschreibung).
* **Umschalter für Ansicht und Thema nur als Symbol.** *(Gestaltung.)*
  Widerspricht der eigenen Regel der Leiste („Symbol und Text, nie nur ein
  Symbol“, `crates/redact-gui/src/toolbar.rs`); der Grund ist die Breite bei
  1280 Punkt. Ausweg: beide in ein Menü „Ansicht“ mit Text.
* **Hilfe aus der Oberfläche heraus.** *(Pädagogik.)* Das HTML-Buch liegt
  in jedem Release-Archiv, die Oberfläche verweist nirgends darauf. Ein
  Knopf oder F1, der `doku/index.html` neben dem Programm öffnet, sofern es
  dort liegt — ohne Netz, wie alles andere.

### Aufräumen, ohne Eile

* **Nutzer- und Entwicklerdoku trennen.** *(Pädagogik, Kritik.)*
  `docs/oberflaeche.md` und `docs/grenzen.md` nennen Funktionsnamen,
  Testnamen und Quelltextpfade mitten im Bedientext. Für Prüfer ist das ein
  Beleg, für Anwender Lärm. Vorschlag: Belege in aufklappbare Abschnitte
  oder nach `docs/architektur.md`; die neue Seite
  [Erste Schritte](docs/erste-schritte.md) zeigt den Ton.
* **Eine Seite „Sicherheit in einer Minute“.** *(Pädagogik, Kritik.)*
  `SECURITY.md` hat über 2 000 Zeilen, `CHANGELOG.md` über 1 600. Je mehr
  geschrieben steht, desto weniger wird gelesen — auch das Wichtige. Oben
  in `SECURITY.md` eine Zusammenfassung: was zugesichert ist, was nicht,
  was der Nutzer tun muss, mit Verweisen nach unten.
* **Testdateien nach Thema statt nach Prüfrunde benennen.** *(Technik.)*
  `zq_ui_tests.rs`, `rev6_tests.rs`, `zg_r4_tests.rs`: wer einen Test zur
  Tastatur sucht, muss die Geschichte der Prüfrunden kennen. Ein
  Umbenennen ohne inhaltliche Änderung, am besten in einem eigenen PR.
* **Große Module teilen.** *(Technik.)* `redact-gui/src/app.rs` (rund
  6 900 Zeilen), `redact-pdf/src/content.rs` (6 200) und
  `redact-gui/src/state.rs` (5 500) tragen jeweils mehrere Aufgaben. Kein
  Fehler heute, aber jede weitere Prüfrunde wird dort teurer.
* **egui/eframe auf eine aktuelle Fassung heben.** *(Technik.)* Die
  Oberfläche steht auf 0.29; mehrere Umgehungen im Code (das abgeschaltete
  Widget, das den Tabulator verschluckt) beziehen sich auf genau diese
  Fassung. Ein eigener PR mit Durchlauf aller Oberflächentests.

## Bekannt, wartet auf andere

* Die Hinweise von `cargo audit` auf nicht mehr gepflegte Crates (`zvariant`,
  `zvariant_derive`, `zbus_names`) kommen nur indirekt über den Dateidialog
  (`rfd` → `ashpd` → `zbus`). Sie verschwinden erst mit einer `rfd`-Fassung,
  die auf `zbus` 6 aufsetzt; die gibt es noch nicht.

## Später, nach Bedarf

Aus der Liste der Grenzen in `docs/grenzen.md`. Jeder Punkt ist ein eigenes
Vorhaben; welcher zuerst kommt, hängt davon ab, welche Dokumente in der
Praxis daran scheitern.

* **Treffer über einen Zeilenumbruch hinweg** (eine IBAN, die auf zwei Zeilen
  umbricht). Muster und Buchungsliste sehen heute nur eine Textzeile.
* **Namen, Adressen, Freitexte.** Es gibt kein Muster und keine
  Named-Entity-Erkennung; heute geht das nur über Buchungsliste, manuelle
  Region oder die GUI.
* **OCR für gescannte Seiten.** Text in Rasterbildern wird nicht gefunden,
  nur von Hand gezogene Bereiche werden geschwärzt. Der `/Alt` eines Bildes
  gehört zum selben blinden Fleck.
* **JPEG 2000 und CCITT-Fax dekodieren**, damit eine Schwärzung darauf nicht
  abbricht.
* **Kein Kernabzug unter Windows.** Unter Linux und den übrigen
  Unix-Systemen ist er abgeschaltet, unter Windows ist nichts umgesetzt.
* **Vektorgrafiken und Type3-Fonts.** Als Pfad gezeichneter Text ist
  unsichtbar, Type3-Fonts werden nur genähert behandelt.

## Wie ein Punkt hier landet

Eine neue Fehlerklasse aus einer Prüfrunde kommt in die
[`PRUEFLISTE.md`](PRUEFLISTE.md), nicht hierher. Hierher gehört, was eine
Entscheidung braucht oder über mehr als einen PR geht.
