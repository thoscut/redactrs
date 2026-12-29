//! Drei Expertenrunden (Dezember 2026): Tests der Oberfläche aus Runde 1
//! (Ergebnis im Ordner zeigen) und Runde 2 (unten).
//!
//! Runde 1: Ergebnis im Ordner zeigen.
//!
//! Original und Ergebnis liegen nebeneinander und unterscheiden sich nur im
//! Zusatz `_geschwaerzt`; die Verwechslung beim Verschicken nennt die Doku
//! selbst den häufigsten Fehler. Nach einem Export bietet die Statuszeile
//! deshalb „Im Ordner zeigen“ an — für die **Ausgabe**, nicht das Original,
//! und nur für das Dokument, zu dem sie gehört.
//!
//! `cargo test -p redact-gui --lib zr_`

use super::*;

use redact_pdf::testing::{build_pdf, TextItem};

fn tmp(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zr-r1-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn dokument(text: &str) -> Vec<u8> {
    build_pdf(&[vec![TextItem::new(72.0, 700.0, 10.0, text)]])
}

/// Nach dem Export kennt die Oberfläche die Ausgabe; nach dem Wechsel zu
/// einem anderen Dokument nicht mehr.
///
/// Mutation (die Zeile `self.last_output = None` in `load_bytes` entfernt):
/// nach dem Wechsel zeigte der Knopf die Ausgabe des **vorigen** Dokuments —
/// rot.
#[test]
fn zr_r1_die_ausgabe_wird_gezeigt_und_gilt_nur_ihrem_dokument() {
    let dir = tmp("ordner");
    let out = dir.join("eins_geschwaerzt.pdf");
    let mut app = RedactApp::silent(Config {
        no_patterns: true,
        ..Config::default()
    });
    app.open_bytes_and_analyze(&dokument("Zeile eins"), "eins.pdf");
    assert_eq!(app.state.last_output, None, "vor dem Export gibt es nichts");
    app.state
        .add_manual_region(0, redact_core::Rect::new(70.0, 695.0, 140.0, 712.0), "Test")
        .unwrap();

    app.export_to(out.clone());
    app.wait_for_export();
    app.wait_for_export_checks();
    assert_eq!(
        app.state.last_output.as_deref(),
        Some(out.as_path()),
        "{} {:?}",
        app.state.status,
        app.error
    );

    app.open_bytes_and_analyze(&dokument("Zeile zwei"), "zwei.pdf");
    assert_eq!(app.state.last_output, None);

    std::fs::remove_dir_all(&dir).ok();
}

/// Der Befehl zeigt auf die **Ausgabe** (macOS, Windows) bzw. ihren Ordner
/// (sonst) — und eine verschwundene Datei startet gar nichts.
#[test]
fn zr_r1_der_dateimanager_bekommt_die_ausgabe() {
    let dir = tmp("befehl");
    let out = dir.join("auszug_geschwaerzt.pdf");
    let (program, args) = reveal_command(&out);
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if cfg!(target_os = "macos") {
        assert_eq!(program, "open");
        assert_eq!(args, vec!["-R".to_string(), out.display().to_string()]);
    } else if cfg!(windows) {
        assert_eq!(program, "explorer");
        assert_eq!(args, vec![format!("/select,{}", out.display())]);
    } else {
        assert_eq!(program, "xdg-open");
        assert_eq!(args, vec![dir.display().to_string()]);
    }

    // Die Datei gibt es nicht: nichts starten, sagen warum.
    let why = reveal_in_file_manager(&out).unwrap_err();
    assert!(why.contains("auszug_geschwaerzt.pdf"), "{why}");

    std::fs::remove_dir_all(&dir).ok();
}

// ===========================================================================
// Runde 2: Art in der Zeile, Text unter Handrechtecken, nie angesehene
// Seiten, Hilfe
// ===========================================================================

/// Jede eingebaute Art hat ein Wort, das in die Spalte passt; ein fremdes
/// Muster zeigt seine ID.
#[test]
fn zr_r2_jede_trefferart_hat_ein_kurzes_wort() {
    use crate::state::short_kind;
    use redact_core::{MatchType, Source};
    for def in redact_patterns::builtin_patterns() {
        let kind = short_kind(&Source::Pattern {
            pattern_id: def.id.clone(),
            confidence: 0.9,
        });
        assert!(
            kind != def.id && kind.chars().count() <= 9,
            "{} → {kind}",
            def.id
        );
    }
    assert_eq!(
        short_kind(&Source::Pattern {
            pattern_id: "mein_muster".into(),
            confidence: 0.9
        }),
        "mein_must…"
    );
    assert_eq!(
        short_kind(&Source::Booking {
            booking_id: "b1".into(),
            match_type: MatchType::Negative
        }),
        "Schutz"
    );
    assert_eq!(
        short_kind(&Source::Manual {
            reason: "überall: Erika".into()
        }),
        "überall"
    );
}

/// Ein selbst gezogenes Rechteck zeigt in der Liste den Text darunter —
/// schreibt ihn aber nicht in die Region (sonst suchte die Nachprüfung ein
/// halbes Wort).
#[test]
fn zr_r2_ein_handrechteck_zeigt_seinen_text_ohne_ihn_zu_tragen() {
    let mut app = RedactApp::silent(Config {
        no_patterns: true,
        ..Config::default()
    });
    app.open_bytes_and_analyze(&dokument("Inhaberin Erika Beispiel"), "eins.pdf");
    let index = app
        .state
        .add_manual_region(0, redact_core::Rect::new(60.0, 690.0, 400.0, 715.0), "")
        .unwrap();
    assert_eq!(app.state.regions[index].label(), "S.1 (ohne Text)");
    assert_eq!(app.state.row_label(index), "S.1 Inhaberin Erika Beispiel");
    assert_eq!(app.state.regions[index].region.text, None);

    // Über einer leeren Stelle bleibt es bei „(ohne Text)“.
    let leer = app
        .state
        .add_manual_region(0, redact_core::Rect::new(60.0, 100.0, 200.0, 120.0), "")
        .unwrap();
    assert_eq!(app.state.row_label(leer), "S.1 (ohne Text)");
}

/// Der Export nennt die Seiten, die nie in der Hauptansicht standen — und
/// schweigt, sobald jede einmal zu sehen war.
///
/// Mutation (der Aufruf von `unseen_pages_note` in `finish_export`
/// entfernt): kein Hinweis nach dem Export — rot.
#[test]
fn zr_r2_der_export_nennt_nie_angesehene_seiten() {
    let dir = tmp("ungesehen");
    let out = dir.join("drei_geschwaerzt.pdf");
    let pdf = build_pdf(&[
        vec![TextItem::new(72.0, 700.0, 10.0, "Seite eins")],
        vec![TextItem::new(72.0, 700.0, 10.0, "Seite zwei")],
        vec![TextItem::new(72.0, 700.0, 10.0, "Seite drei")],
    ]);
    let mut app = RedactApp::silent(Config {
        no_patterns: true,
        ..Config::default()
    });
    app.open_bytes_and_analyze(&pdf, "drei.pdf");
    app.state
        .add_manual_region(0, redact_core::Rect::new(70.0, 695.0, 140.0, 712.0), "Test")
        .unwrap();
    // Seite 1 steht nach dem Öffnen da, Seite 3 wird angesehen.
    app.state.mark_page_seen(2);
    assert_eq!(app.state.unseen_pages(), vec![2]);

    app.export_to(out.clone());
    app.wait_for_export();
    app.wait_for_export_checks();
    let hinweis: Vec<&String> = app
        .state
        .warnings
        .iter()
        .filter(|w| w.contains("nie angesehen"))
        .collect();
    assert_eq!(hinweis.len(), 1, "{:?}", app.state.warnings);
    assert!(hinweis[0].starts_with("drei_geschwaerzt.pdf: Seite 2 nie angesehen"));

    // Seite 2 nachgeholt, noch einmal exportiert: der Hinweis ist weg.
    app.state.mark_page_seen(1);
    app.export_to(out.clone());
    app.wait_for_export();
    app.wait_for_export_checks();
    assert!(
        !app.state
            .warnings
            .iter()
            .any(|w| w.contains("nie angesehen")),
        "{:?}",
        app.state.warnings
    );

    std::fs::remove_dir_all(&dir).ok();
}

/// Neben dem Testprogramm liegt kein `doku/` — die Hilfe sagt dann, wo sie
/// zu finden ist, statt still nichts zu tun.
#[test]
fn zr_r2_ohne_doku_sagt_die_hilfe_wo_sie_liegt() {
    assert_eq!(help_path(), None);
    assert_eq!(open_help().unwrap_err(), HELP_MISSING);
    assert!(HELP_MISSING.contains("doku/index.html"));

    let (program, args) = open_command(std::path::Path::new("/x/doku/index.html"));
    assert_eq!(args.len(), 1);
    assert!(["open", "explorer", "xdg-open"].contains(&program));
}
