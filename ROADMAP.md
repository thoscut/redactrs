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
* **Testdateien nach Thema statt nach Prüfrunde benennen.** *(Technik.)*
  `zq_ui_tests.rs`, `rev6_tests.rs`, `zg_r4_tests.rs`: wer einen Test zur
  Tastatur sucht, muss die Geschichte der Prüfrunden kennen. Ein
  Umbenennen ohne inhaltliche Änderung, am besten in einem eigenen PR.
* **Große Module teilen.** *(Technik.)* `redact-gui/src/app.rs` (rund
  7 100 Zeilen), `redact-pdf/src/content.rs` (6 200) und
  `redact-gui/src/state.rs` (5 900) tragen jeweils mehrere Aufgaben. Kein
  Fehler heute, aber jede weitere Prüfrunde wird dort teurer — die drei
  Expertenrunden haben `app.rs` und `state.rs` um zusammen rund 600 Zeilen
  wachsen lassen. Ein naheliegender erster Schnitt: Export und
  Nachprüfung aus `app.rs` in ein eigenes Modul.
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

### Runde 3 — sehen, was herauskommt, und wissen, worauf man sich verlässt

Umgesetzt: „Ergebnis zeigen“ unter „Ausgabe“ (die Seite so, wie sie
geschrieben wird) und „In einer Minute“ am Anfang von
[`SECURITY.md`](SECURITY.md).

Neu gefunden und offen — das ist zugleich der Blick der Kritik auf alle
drei Runden:

* **Die Oberfläche kann jetzt mehr, als eine Seite der Doku trägt.**
  *(Pädagogik.)* `docs/oberflaeche.md` ist um vier Abschnitte gewachsen.
  Die Einsteigerseite hält Schritt, aber die Reihenfolge der Referenzseite
  folgt der Entstehung, nicht dem Arbeitsablauf (öffnen, durchsehen,
  ergänzen, prüfen, exportieren). Umstellen, wenn der nächste Abschnitt
  dazukommt.
* **„Ergebnis zeigen“ zeigt das Seitenbild des Originals darunter.**
  *(Technik, Gestaltung.)* Gemalt wird über dem gerasterten Original. Bei
  einem Bild, aus dem die Pixel herausgeschnitten werden, sieht das gleich
  aus; bei Text, der neben einem Balken stehen bleibt, ebenso. Ein echtes
  Rendern der geschwärzten Fassung (schwärzen im Speicher, dann rastern)
  wäre die ehrliche Vorschau — und zeigte auch, was die Polsterung beim
  Nachbartext wirklich wegnimmt. Kostet je Seite einen Schwärzungslauf.
* **Ein von Hand gezogenes Rechteck schneidet Buchstaben an.**
  *(Gestaltung, Psychologie.)* Erst „Ergebnis zeigen“ macht es sichtbar:
  wer „Musterfirma GmbH“ mit der Maus umfährt, trifft halbe Buchstaben
  links und rechts. „… überall schwärzen“ legt seine Rechtecke dagegen
  genau auf die Glyphen. Denkbar: ein gezogenes Rechteck über Text auf die
  Glyphenkästen einrasten lassen (mit Alt zum Abschalten). Ändert, was die
  Hand zieht — braucht eine Entscheidung.
* **Ein Rückgabewert für „nie angesehene Seiten“ gibt es nicht.**
  *(Kritik.)* Der Hinweis lebt nur in der Oberfläche. Das ist richtig so —
  die Kommandozeile hat keine Ansicht —, aber das Audit-Log der Oberfläche
  könnte festhalten, welche Seiten gezeigt wurden. Dann stünde im Nachweis,
  ob die Sichtprüfung stattfand.
* **Drei Runden haben die Oberfläche um fünf Bedienelemente erweitert.**
  *(Gestaltung, Kritik.)* Jedes ist begründet, zusammen machen sie die
  rechte Spalte und die Statuszeile voller. Bevor ein sechstes dazukommt,
  lohnt eine Runde mit echten Nutzern statt mit Gutachtern: welche der
  Hinweise werden gelesen, welche weggeklickt?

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
