use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NoiseConfig {
    pub typo: f64,
    pub ocr: f64,
    pub phonetic: f64,
    pub nickname: f64,
    pub initial: f64,
    pub first_initial: Option<f64>,
    pub name_swap: f64,
    pub day_month_swap: f64,
    pub digit_transpose: f64,
}

impl NoiseConfig {
    pub(crate) fn first_initial(&self) -> f64 {
        self.first_initial.unwrap_or(self.initial / 4.0)
    }

    pub(crate) fn rates(&self) -> [(&'static str, f64); 9] {
        [
            ("typo", self.typo),
            ("ocr", self.ocr),
            ("phonetic", self.phonetic),
            ("nickname", self.nickname),
            ("initial", self.initial),
            ("first_initial", self.first_initial()),
            ("name_swap", self.name_swap),
            ("day_month_swap", self.day_month_swap),
            ("digit_transpose", self.digit_transpose),
        ]
    }
}
