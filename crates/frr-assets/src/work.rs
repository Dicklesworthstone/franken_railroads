//! Physical categories for Section Gang. Paymaster owns all account and
//! valuation decisions. A property seed deliberately contains no money.
use super::*;
use frr_claim::EvidenceRead;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MowCategory {
    Rail,
    Ties,
    Surfacing,
    Ballast,
    Turnout,
    Bridge,
    Signal,
    Inspection,
    Vegetation,
    Other,
}

impl From<AssetKind> for MowCategory {
    fn from(kind: AssetKind) -> Self {
        use AssetKind::*;
        match kind {
            Rail | Weld | Fastening => Self::Rail,
            TieCohort => Self::Ties,
            Ballast => Self::Ballast,
            Turnout | Frog => Self::Turnout,
            Bridge | Culvert => Self::Bridge,
            Signal | PtcWayside => Self::Signal,
            Subgrade | GradeCrossing | FreightCar | Locomotive | Wheel | Bearing | Brake => {
                Self::Other
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PropertyUnit {
    pub installation: InstallationId,
    pub asset: AssetId,
    pub in_service: TimeBound,
    pub kind: AssetKind,
    pub category: MowCategory,
}

impl AssetRegistryView<'_> {
    /// The original installation anchors the property unit. Splitting its
    /// surviving material must not multiply its value or restart its age.
    pub fn opening_register(
        &self,
        at: UtcMillis,
        proof: &dyn EvidenceRead,
    ) -> Result<Vec<PropertyUnit>> {
        let mut active = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for row in self.assets.iter().rev() {
            if seen.insert(row.asset)
                && row.installation.is_some()
                && let Some(id) = self
                    .resolve_at(row.asset, at, proof)?
                    .and_then(|v| v.installation)
            {
                active.insert(id);
            }
        }
        Ok(active
            .into_iter()
            .map(|installation| {
                let origin = &self.assets[self.registry.origins[&installation]];
                PropertyUnit {
                    installation,
                    asset: origin.asset,
                    in_service: origin.valid.start(),
                    kind: origin.record.kind,
                    category: origin.record.kind.into(),
                }
            })
            .collect())
    }
}
