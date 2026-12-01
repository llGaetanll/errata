use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PopulationConfig {
    pub middle_name_rate: f64,
    pub filler_middle_rate: f64,
    pub double_middle_rate: f64,
    pub partner_rate: f64,
    pub single_head_female_rate: f64,
    pub shared_surname_rate: f64,
    pub compound_surname_rate: f64,
    pub roommate_rate: f64,
    pub extra_roommate_rate: f64,
    pub children_mean: f64,
    pub other_parent_rate: f64,
    pub twin_rate: f64,
    pub junior_rate: f64,
    pub suffix_rate: f64,
    pub landline_rate: f64,
    pub move_rate: f64,
    pub unit_rate: f64,
    pub unit_move_rate: f64,
    pub street_move_rate: f64,
    pub directional_rate: f64,
    pub phone_change_rate: f64,
    pub clipped_name_rate: f64,
}

impl PopulationConfig {
    pub(crate) fn rates(&self) -> [(&'static str, f64); 21] {
        [
            ("middle_name_rate", self.middle_name_rate),
            ("filler_middle_rate", self.filler_middle_rate),
            ("double_middle_rate", self.double_middle_rate),
            ("partner_rate", self.partner_rate),
            ("single_head_female_rate", self.single_head_female_rate),
            ("shared_surname_rate", self.shared_surname_rate),
            ("compound_surname_rate", self.compound_surname_rate),
            ("roommate_rate", self.roommate_rate),
            ("extra_roommate_rate", self.extra_roommate_rate),
            ("other_parent_rate", self.other_parent_rate),
            ("twin_rate", self.twin_rate),
            ("junior_rate", self.junior_rate),
            ("suffix_rate", self.suffix_rate),
            ("landline_rate", self.landline_rate),
            ("move_rate", self.move_rate),
            ("unit_rate", self.unit_rate),
            ("unit_move_rate", self.unit_move_rate),
            ("street_move_rate", self.street_move_rate),
            ("directional_rate", self.directional_rate),
            ("phone_change_rate", self.phone_change_rate),
            ("clipped_name_rate", self.clipped_name_rate),
        ]
    }
}
