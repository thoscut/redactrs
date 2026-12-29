//! Drei Expertenrunden (Dezember 2026), Runde 1: Ergebnis im Ordner zeigen.
//!
//! Original und Ergebnis liegen nebeneinander und unterscheiden sich nur im
//! Zusatz `_geschwaerzt`; die Verwechslung beim Verschicken nennt die Doku
//! selbst den häufigsten Fehler. Nach einem Export bietet die Statuszeile
//! deshalb „Im Ordner zeigen“ an — für die **Ausgabe**, nicht das Original,
//! und nur für das Dokument, zu dem sie gehört.
//!
//! `cargo test -p redact-gui --lib zr_runde1`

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
