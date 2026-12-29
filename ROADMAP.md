# Roadmap

Was als Nächstes kommt, was gerade läuft und was bewusst später kommt. Die
Liste ist ein Arbeitsstand, keine Zusage: was erledigt ist, wandert ins
[`CHANGELOG.md`](CHANGELOG.md) und fliegt hier raus. Was das Werkzeug heute
nicht leistet, steht ausführlich unter
[Was dieses Werkzeug nicht leistet](docs/grenzen.md); diese Datei sagt nur,
in welcher Reihenfolge davon etwas angegangen wird.

Stand: 29.12.2026, veröffentlicht ist
[0.9.0](https://github.com/thoscut/redactrs/releases/tag/v0.9.0).

## In Arbeit

### Nächste Fassung

* Die umsetzbaren Punkte aus dem Fünf-Perspektiven-Review (unten): der Satz
  „Nie gesucht“ in jeder Zusammenfassung, eine Seitenleiste ohne Scheinzahl
  vor dem ersten Dokument und die Einsteigerseite
  [Erste Schritte mit der Oberfläche](docs/erste-schritte.md).
* Was die drei Expertenrunden danach umgesetzt haben (unten), allen voran
  „… überall schwärzen“ für Namen. Einzelheiten im
  [`CHANGELOG.md`](CHANGELOG.md) unter „Unveröffentlicht“.

## Aus dem Fünf-Perspektiven-Review (Dezember 2026)

Fünf Blickwinkel auf den Stand nach 0.9.0: Technik und Sicherheit,
Gestaltung, Psychologie des Nutzerverhaltens, Pädagogik und ein kritischer
Gesamtblick. Was ohne Entscheidung umsetzbar war, ist umgesetzt (siehe
oben). Hier steht, was offen ist — nach Wirkung geordnet, nicht nach
Blickwinkel. Der Befund dahinter steht jeweils in einem Satz dabei, damit
die Reihenfolge nachprüfbar bleibt.

### Zuerst

* **Ein eigener Unterordner als Vorgabe für die Ausgabe.** *(Psychologie.)*
  Seit Runde 1 der Expertenrunden (unten) zeigt „Im Ordner zeigen“ die
  geschwärzte Datei; daneben liegt weiterhin das Original mit fast
  gleichem Namen. Ein Unterordner `geschwaerzt/` trennte beide räumlich.
  Ändert, wo Dateien landen, und damit Skripte — braucht eine
  Entscheidung.

### Danach

* **Vorschau des Ergebnisses.** *(Gestaltung.)* Auf der Seite stehen
  Rahmen, nicht Balken. Wie die Ausgabe aussieht, sieht man erst nach dem
  Export in einem anderen Programm. Ein Umschalter „Ergebnis zeigen“, der
  die Rechtecke so malt, wie sie geschrieben werden (Balken, weiß, Ersatz),
  schlösse die Lücke zwischen Absicht und Ergebnis.
* **Umschalter für Ansicht und Thema nur als Symbol.** *(Gestaltung.)*
  Widerspricht der eigenen Regel der Leiste („Symbol und Text, nie nur ein
  Symbol“, `crates/redact-gui/src/toolbar.rs`); der Grund ist die Breite bei
  1280 Punkt. Ausweg: beide in ein Menü „Ansicht“ mit Text.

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

## Aus den drei Expertenrunden (Dezember 2026)

Drei Durchgänge nacheinander, jeder mit denselben fünf Blickwinkeln
(Technik, Gestaltung, Psychologie, Pädagogik, Kritik) und jeder auf dem
Ergebnis des vorigen. Was umgesetzt ist, steht im
[`CHANGELOG.md`](CHANGELOG.md) unter „Unveröffentlicht“; hier steht, was
jede Runde gefunden hat und was davon offen bleibt.

### Runde 1 — die drei Punkte „Zuerst“ aus dem Fünf-Perspektiven-Review

Umgesetzt: „… überall schwärzen“ für den Text unter einem Rechteck,
„vollständig gelesen“ statt „vollständig geprüft“, „Im Ordner zeigen“ nach
dem Export.

Neu gefunden und offen:

* **Varianten eines Namens.** *(Kritik.)* „überall“ findet „Erika
  Beispiel“ in jeder Schreibweise von Groß/klein und Leerraum, aber nicht
  „E. Beispiel“, „Beispiel, Erika“ oder den Nachnamen allein. Denkbar: nach
  „überall“ anbieten, auch jedes einzelne Wort ab vier Buchstaben zu
  suchen — mit Vorschau der Fundzahl, weil „Beispiel“ auch ein gewöhnliches
  Wort ist.
* **Der Fund über einen Zeilenumbruch** ist mit „überall“ dringender
  geworden: wer sich darauf verlässt, übersieht den einen umbrochenen
  Namen. Steht unter „Später, nach Bedarf“; die Doku warnt an beiden
  Stellen.

### Runde 2 — „Danach“: was die Trefferliste und der Export sagen

Umgesetzt: die Art des Treffers in jeder Zeile, der Text unter einem
selbst gezogenen Rechteck in Liste und Auswahl, der Hinweis auf nie
angesehene Seiten beim Export, die Hilfe mit F1. Der Hinweis ersetzt den
Vorschlag „Seiten als durchgesehen abhaken“: die Oberfläche merkt selbst,
welche Seite in der Hauptansicht stand, und kostet so keinen Klick.

Neu gefunden und offen:

* **„Angesehen“ ist nicht „geprüft“.** *(Psychologie, Kritik.)* Wer mit
  Bild ab durchblättert, gilt für jede Seite als „angesehen“, auch nach
  einer Zehntelsekunde. Eine Mindestzeit je Seite wäre Gängelei; ehrlicher
  ist, das Wort im Hinweis so zu lassen und es in der Doku zu erklären (ist
  geschehen). Beobachten, ob es als Entwarnung gelesen wird.
* **Spaltenbreite der Art bei großer Schrift.** *(Gestaltung.)* Die Spalte
  ist 56 Punkt breit; mit einer größeren Systemschrift wird „Steuer-ID“
  abgeschnitten. Die Breite sollte aus der Schrift folgen, nicht fest sein.
* **Hilfe bei installierten Paketen.** *(Technik, Pädagogik.)* F1 sucht
  `doku/` neben dem Programm. Wer das Binary nach `/usr/local/bin` kopiert,
  bekommt nur den Hinweis, wo die Seiten liegen. Ein Paket (deb, Homebrew)
  bräuchte einen zweiten Suchort, etwa `../share/doc/redact-rs/`.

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
