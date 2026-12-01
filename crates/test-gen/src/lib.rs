mod dataset;
mod gen_config;
mod generator;
mod name_table;
mod person;
mod typo;

pub use dataset::Dataset;
pub use gen_config::GenConfig;
pub use generator::Generator;

pub const GENERATOR_VERSION: u32 = 1;
