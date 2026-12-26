use crate::{domain, dto};
use config::Config;
use std::sync::OnceLock;
use validator::Validate;

/// Retrieves the configuration for the app. May panic if
/// the configuration is invalid. Uses APP_ environment variables first (with __ as
/// a level separator), then pullsfrom app_config.toml.
/// See the [config package][crate::dto::config] for available configuration options.
pub fn config() -> &'static domain::config::Config {
    static STORED_CONFIG: OnceLock<domain::config::Config> = OnceLock::new();
    STORED_CONFIG.get_or_init(|| {
        let cfg_parser = Config::builder()
            .add_source(config::File::with_name("app_config.toml"))
            .add_source(
                config::Environment::with_prefix("APP")
                    .prefix_separator("_")
                    // Using dots as a separator (the default) makes prefix environment
                    // variables go wonky (i.e. APP_DATABASE.PASSWORD=hello ./app doesn't work)
                    .separator("__"),
            )
            .build()
            .unwrap();

        let parsed_cfg = match cfg_parser.try_deserialize::<dto::config::Config>() {
            Ok(cfg) => cfg,
            Err(err) => panic!("Failed to deserialize application config: {}", err),
        };
        if let Err(validation_err) = parsed_cfg.validate() {
            panic!("Application config was invalid: {validation_err}");
        }

        domain::config::Config::from(parsed_cfg)
    })
}
