use proptest::prelude::*;
use sigmaos_config_system::Config;

// P1 — Config TOML round-trip: serialize then deserialize equals original.
// We use Config::default() as a valid baseline and mutate theme to exercise
// the serialiser path; proptest generates varied theme strings.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn toml_roundtrip(theme in "[a-z][a-z0-9-]{0,30}") {
        let mut cfg = Config::default();
        cfg.apply_defaults();
        cfg.desktop.theme = theme.clone();
        let serialized = toml::to_string_pretty(&cfg).unwrap();
        let deserialized: Config = toml::from_str(&serialized).unwrap();
        prop_assert_eq!(deserialized.desktop.theme, theme);
    }
}

// P2 — Default validates: Config::default() after apply_defaults() always passes validate().
// Deterministic (no random input), but kept in proptest harness as requested.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(1))]

    #[test]
    fn default_always_validates(_dummy in 0u8..1) {
        let mut cfg = Config::default();
        cfg.apply_defaults();
        let validator = sigmaos_config_system::validator::ConfigValidator::new().unwrap();
        prop_assert!(validator.validate(&cfg).is_ok());
    }
}

// P3 — atomic_write leaves no .tmp-* siblings after two writes.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(10))]

    #[test]
    fn atomic_write_no_tmp_siblings(content in "[a-zA-Z0-9 \n]{0,512}") {
        let dir = std::env::temp_dir()
            .join(format!("sigmaos-prop-atomic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("prop_config.toml");
        sigmaos_config_system::atomic::atomic_write(&path, &content).unwrap();
        sigmaos_config_system::atomic::atomic_write(&path, &content).unwrap();
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        prop_assert!(leftovers.is_empty(), "tmp files left: {:?}", leftovers);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

// P4 — No panic on arbitrary TOML: ConfigLoader::load_str equivalent via toml::from_str.
// We exercise the TOML deserialiser directly since ConfigLoader requires a file path.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn no_panic_on_arbitrary_toml(s in ".*") {
        // Must not panic — may return Ok or Err
        let _result: Result<Config, _> = toml::from_str(&s);
    }
}
