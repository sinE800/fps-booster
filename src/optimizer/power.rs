//! Modes d'alimentation Windows via l'API PowrProf.
//!
//! Le mode actif est lu avant chaque changement : la restauration remet ainsi
//! exactement le mode d'origine de l'utilisateur, même s'il s'agit d'un mode
//! personnalisé ou déjà performant.

use std::mem::size_of;

use windows::core::GUID;
use windows::Win32::Foundation::{LocalFree, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, HLOCAL};
use windows::Win32::System::Power::{
    PowerEnumerate, PowerGetActiveScheme, PowerSetActiveScheme, ACCESS_SCHEME,
};

use super::{win32_error, OptimizerError, Result};
use crate::i18n::{msg as tmsg, Language, MsgKey};

/// Mode d'alimentation Windows reconnu par son GUID stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerPlan {
    pub name: &'static str,
    pub guid: GUID,
}

/// « High performance ».
pub const HIGH_PERFORMANCE: PowerPlan = PowerPlan {
    name: "High performance",
    guid: GUID::from_u128(0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c),
};

/// « Ultimate performance ».
/// Ce mode est masqué par défaut sur certaines éditions de Windows.
pub const ULTIMATE_PERFORMANCE: PowerPlan = PowerPlan {
    name: "Ultimate performance",
    guid: GUID::from_u128(0xe9a42b02_d5df_448d_aa00_03f14749eb61),
};

/// « Balanced ».
pub const BALANCED: PowerPlan = PowerPlan {
    name: "Balanced",
    guid: GUID::from_u128(0x381b4222_f694_41f0_9685_ff5bb260df2e),
};

/// « Power saver ».
pub const POWER_SAVER: PowerPlan = PowerPlan {
    name: "Power saver",
    guid: GUID::from_u128(0xa1841308_3541_4fab_bc81_f71556f20b4a),
};

/// Mode d'alimentation actuellement actif.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivePowerPlan {
    pub guid: GUID,
    pub name: &'static str,
    /// Vrai pour « High performance » et « Ultimate performance ».
    pub optimized: bool,
}

const GUID_SIZE: usize = size_of::<GUID>();
const MAX_POWER_SCHEMES: u32 = 128;

/// Décrit un mode d'alimentation à partir de son GUID, dans la langue choisie.
pub fn describe_plan(guid: &GUID, lang: Language) -> (&'static str, bool) {
    if *guid == HIGH_PERFORMANCE.guid {
        (tmsg(lang, MsgKey::PlanHighPerformance), true)
    } else if *guid == ULTIMATE_PERFORMANCE.guid {
        (tmsg(lang, MsgKey::PlanUltimate), true)
    } else if *guid == BALANCED.guid {
        (tmsg(lang, MsgKey::PlanBalanced), false)
    } else if *guid == POWER_SAVER.guid {
        (tmsg(lang, MsgKey::PlanPowerSaver), false)
    } else {
        (tmsg(lang, MsgKey::PlanCustom), false)
    }
}

/// Nom localisé d'un mode d'alimentation.
pub fn localized_name(plan: &PowerPlan, lang: Language) -> &'static str {
    describe_plan(&plan.guid, lang).0
}

/// Lit le mode d'alimentation actif et l'évalue.
pub fn active_power_plan(lang: Language) -> Result<ActivePowerPlan> {
    let guid = active_power_scheme()?;
    let (name, optimized) = describe_plan(&guid, lang);
    Ok(ActivePowerPlan {
        guid,
        name,
        optimized,
    })
}

/// Choisit le meilleur mode de performance installé.
///
/// Préfère « High performance » ; utilise « Ultimate performance » s'il est
/// installé et que le premier est absent. Aucun mode n'est créé ni modifié.
pub fn best_performance_plan() -> Result<PowerPlan> {
    let installed = installed_power_schemes()?;
    [HIGH_PERFORMANCE, ULTIMATE_PERFORMANCE]
        .into_iter()
        .find(|plan| installed.contains(&plan.guid))
        .ok_or(OptimizerError::PowerPlanUnavailable)
}

/// Active un mode d'alimentation par son GUID.
pub fn activate_plan(guid: &GUID) -> Result<()> {
    // SAFETY: `guid` reste en vie pendant l'appel; `None` utilise l'utilisateur courant.
    let status = unsafe { PowerSetActiveScheme(None, Some(guid)) };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(win32_error("PowerSetActiveScheme", status.0))
    }
}

/// Restaure le mode d'alimentation actif avant le boost.
///
/// Sans mode mémorisé (journal de session ancien), revient par sécurité au mode « Balanced ».
pub fn restore_power_scheme(previous: Option<GUID>) -> Result<()> {
    match previous {
        Some(guid) => activate_plan(&guid),
        None => activate_plan(&BALANCED.guid),
    }
}

/// Lit le GUID du mode d'alimentation actif de l'utilisateur.
pub fn active_power_scheme() -> Result<GUID> {
    let mut raw: *mut GUID = std::ptr::null_mut();

    // SAFETY: `raw` est un pointeur valide vers un pointeur nul ; Windows l'alloue en cas de succès.
    let status = unsafe { PowerGetActiveScheme(None, &mut raw) };
    if status != ERROR_SUCCESS {
        return Err(win32_error("PowerGetActiveScheme", status.0));
    }
    if raw.is_null() {
        return Err(OptimizerError::PowerPlanLookupFailed);
    }

    // SAFETY: `raw` pointe vers un GUID valide alloué par Windows.
    let guid = unsafe { *raw };
    // SAFETY: la mémoire allouée par PowerGetActiveScheme se libère avec LocalFree.
    let _ = unsafe { LocalFree(Some(HLOCAL(raw.cast()))) };

    Ok(guid)
}

/// Liste les GUID des modes d'alimentation installés (schémas).
fn installed_power_schemes() -> Result<Vec<GUID>> {
    let mut schemes = Vec::new();

    for index in 0..MAX_POWER_SCHEMES {
        let mut buffer = [0u8; GUID_SIZE];
        let mut size = GUID_SIZE as u32;

        // SAFETY: le tampon fait exactement la taille d'un GUID et `size` est initialisé.
        let status = unsafe {
            PowerEnumerate(
                None,
                None,
                None,
                ACCESS_SCHEME,
                index,
                Some(buffer.as_mut_ptr()),
                &mut size,
            )
        };

        if status == ERROR_NO_MORE_ITEMS {
            return Ok(schemes);
        }
        if status != ERROR_SUCCESS {
            return Err(win32_error("PowerEnumerate", status.0));
        }
        if size as usize != GUID_SIZE {
            return Err(OptimizerError::UnexpectedGuidSize { size });
        }

        // SAFETY: le tampon contient GUID_SIZE octets; read_unaligned gère l'alignement.
        let guid = unsafe { std::ptr::read_unaligned(buffer.as_ptr().cast::<GUID>()) };
        schemes.push(guid);
    }

    Err(OptimizerError::TooManyPowerSchemes {
        limit: MAX_POWER_SCHEMES,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_plans_are_described_and_flagged() {
        assert_eq!(
            describe_plan(&HIGH_PERFORMANCE.guid, Language::En),
            ("High performance", true)
        );
        assert_eq!(
            describe_plan(&ULTIMATE_PERFORMANCE.guid, Language::En),
            ("Ultimate performance", true)
        );
        assert_eq!(
            describe_plan(&BALANCED.guid, Language::En),
            ("Balanced", false)
        );
        assert_eq!(
            describe_plan(&POWER_SAVER.guid, Language::En),
            ("Power saver", false)
        );
        let custom = GUID::from_u128(0x1234_5678_9abc_def0_1234_5678_9abc_def0);
        assert_eq!(describe_plan(&custom, Language::En), ("Custom plan", false));
        assert!(!describe_plan(&custom, Language::En).1);
    }

    #[test]
    fn plan_names_follow_the_selected_language() {
        assert_eq!(
            localized_name(&HIGH_PERFORMANCE, Language::En),
            "High performance"
        );
        assert_eq!(
            localized_name(&HIGH_PERFORMANCE, Language::Fr),
            "Performances élevées"
        );
        assert_ne!(
            localized_name(&HIGH_PERFORMANCE, Language::En),
            localized_name(&HIGH_PERFORMANCE, Language::De)
        );
    }
}
