//! Property-based tests for the SigmaOS config system.
//!
//! All properties use `proptest`; deterministic ones run with a fixed number
//! of iterations.

use proptest::prelude::*;
use sigmaos_config_system::{
    atomic::atomic_write,
    loader::ConfigLoader,
    schema::{Config, VALID_POWER_PROFILES, VALID_SHELLS, VALID_WINDOW_MANAGERS},
    validator::ConfigValidator,
};
use std::fs;

// ─── P1: Config TOML round-trip ──────────────────────────────────────────────
//
// For any generated Config, serialise to TOML and deserialise; assert equal.
// We generate configs by composing valid field values from the constants.

fn arb_window_manager() -> impl Strategy<Value = String> {
    proptest::sample::select(VALID_WINDOW_MANAGERS).prop_map(|s| s.to_string())
}

fn arb_shell() -> impl Strategy<Value = String> {
    proptest::sample::select(VALID_SHELLS).prop_map(|s| s.to_string())
}

fn arb_power_profile() -> impl Strategy<Value = String> {
    proptest::sample::select(VALID_POWER_PROFILES).prop_map(|s| s.to_string())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// P1 — Config TOML round-trip.
    #[test]
    fn p1_toml_round_trip(
        wm in arb_window_manager(),
        shell in arb_shell(),
        power in arb_power_profile(),
        font_size in 6u32..=72,
        gaps in 0u32..=100,
    ) {
        let mut cfg = Config::default();
        cfg.apply_defaults();
        cfg.window_manager.type_ = wm;
        cfg.shell.type_ = shell;
        cfg.power.power_profile = power;
        cfg.desktop.font_size = font_size;
        cfg.window_manager.gaps = gaps;

        let toml_str = toml::to_string_pretty(&cfg).unwrap();
        let cfg2: Config = toml::from_str(&toml_str).unwrap();
        let toml_str2 = toml::to_string_pretty(&cfg2).unwrap();

        // Two round-trips should produce the same TOML (structural equality).
        prop_assert_eq!(toml_str, toml_str2);
    }
}

// ─── P2: Default config always validates (deterministic) ─────────────────────

#[test]
fn p2_default_config_validates() {
    for _ in 0..256 {
        let mut cfg = Config::default();
        cfg.apply_defaults();
        ConfigValidator::new()
            .unwrap()
            .validate(&cfg)
            .expect("Default config must always pass validation");
    }
}

// ─── P3: atomic_write leaves no .tmp-* siblings ──────────────────────────────

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// P3 — Writing the same content twice leaves no `.tmp-*` sibling files.
    #[test]
    fn p3_no_tmp_siblings(content in ".*") {
        let dir = std::env::temp_dir().join(format!(
            "sigmaos-prop3-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");

        atomic_write(&path, &content).unwrap();
        atomic_write(&path, &content).unwrap();

        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();

        let _ = fs::remove_dir_all(&dir);
        prop_assert!(leftovers.is_empty(), "tmp files found: {:?}", leftovers);
    }
}

// ─── P4: ConfigLoader::load_str never panics ─────────────────────────────────

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// P4 — `ConfigLoader::load_str` returns `Ok` or `Err` for any input;
    /// it never panics.
    #[test]
    fn p4_no_panic_on_arbitrary_toml(s in ".*") {
        let _ = ConfigLoader::load_str(&s);
    }
}
