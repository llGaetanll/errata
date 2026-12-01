pub fn is_agent() -> bool {
    std::env::var_os("ERRATA_AGENT").is_some()
}
