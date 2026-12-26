//! FPS Booster — optimiseur de performances pour jeux vidéo sous Windows 10/11.

// Pas de console dans le binaire de production ; le manifeste demande l'élévation UAC.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK, MB_TOPMOST};

mod i18n;
mod optimizer;
mod settings;
mod storage;
mod ui;

fn main() -> eframe::Result {
    let lang = i18n::load_language();

    // Une seule instance : sinon la deuxième instance lit le journal de session de la
    // première et restaurerait ses optimisations pendant qu'elle tourne encore.
    // SAFETY: nom constant et terminé par zéro ; aucune structure de sécurité n'est
    // requise ; la poignée créée reste ouverte (OwnedHandle) jusqu'à la fin de main().
    let _instance =
        match unsafe { CreateMutexW(None, false, w!("Local\\FPSBooster.SingleInstance")) } {
            Ok(handle) => {
                // SAFETY: GetLastError lit le code de la dernière erreur du thread courant.
                if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                    show_message(&i18n::mf(lang, i18n::MsgKey::AppAlreadyRunning, &[]));
                    return Ok(());
                }
                Some(optimizer::OwnedHandle::new(handle))
            }
            Err(_) => None,
        };

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("FPS Booster")
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: include_bytes!("../assets/icon_64.rgba").to_vec(),
                width: 64,
                height: 64,
            }))
            .with_inner_size(egui::vec2(1040.0, 880.0))
            .with_min_inner_size(egui::vec2(760.0, 660.0)),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    let result = eframe::run_native(
        "FPS Booster",
        native_options,
        Box::new(|cc| Ok(Box::new(ui::FpsBoosterApp::new(cc)))),
    );

    if let Err(error) = &result {
        let message = i18n::mf(
            lang,
            i18n::MsgKey::AppStartupError,
            &[("error", &error.to_string())],
        );
        show_message(&message);
    }
    result
}

/// Affiche une boîte de dialogue d'erreur Windows (le binaire n'a pas de console).
fn show_message(message: &str) {
    let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `text` est une chaîne UTF-16 terminée par zéro, valide pendant l'appel ;
    // le titre est une constante statique terminée par zéro.
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            w!("FPS Booster"),
            MB_OK | MB_ICONERROR | MB_TOPMOST,
        );
    }
}
