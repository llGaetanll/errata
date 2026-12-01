#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct City {
    pub(crate) name: &'static str,
    pub(crate) state: &'static str,
    pub(crate) zip_prefix: &'static str,
    pub(crate) first_zip: u32,
    pub(crate) zip_count: u32,
}
