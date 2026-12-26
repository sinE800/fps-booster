//! Intègre le manifeste Windows (élévation UAC, DPI, compatibilité Windows 10/11).
//!
//! Sur un hôte Windows, l'échec de l'intégration du manifeste est une erreur de build :
//! le binaire ne doit jamais être produit sans la demande de privilèges administrateur.
//! En compilation croisée depuis un autre système, l'absence d'outil de ressources
//! (`windres` ou `llvm-rc`) produit seulement un avertissement.

use std::env;
use std::process;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/app.ico");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let result = embed_resource::compile("assets/app.rc", embed_resource::NONE);

    if let Err(error) = result.manifest_required() {
        let host = env::var("HOST").unwrap_or_default();
        let target = env::var("TARGET").unwrap_or_default();

        if host == target {
            eprintln!(
                "Error: could not embed the Windows manifest (administrator UAC required): {error}"
            );
            process::exit(1);
        }

        println!(
            "cargo:warning=Cross-compiling without a Windows resource tool: manifest not embedded ({error})."
        );
    }
}
