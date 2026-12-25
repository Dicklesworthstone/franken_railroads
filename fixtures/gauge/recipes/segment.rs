//! BDX-0020 fixture wire format. Gauge decodes the address as a digest,
//! Waybill as its own transparent recipe pin. Neither imports the other.
use frr_core::{ContentHash, lane::SrcId, time::CivilDate};
use serde::Deserialize;

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Segment<Pin = ContentHash> {
    pub source: Option<SrcId>,
    pub source_label: Option<String>,
    pub series: String,
    pub definition_version: String,
    pub valid_from: String,
    pub period: String,
    pub publisher_label: Option<String>,
    pub period_mapping: Option<String>,
    pub recipe: Pin,
    pub predecessor: Option<ContentHash>,
    pub predecessor_key: Option<String>,
    pub continuity: Option<ContentHash>,
}

impl<Pin> Segment<Pin> {
    pub fn start(&self) -> CivilDate {
        let [y, m, d]: [&str; 3] = self
            .valid_from
            .split('-')
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        CivilDate::new(y.parse().unwrap(), m.parse().unwrap(), d.parse().unwrap()).unwrap()
    }
}
