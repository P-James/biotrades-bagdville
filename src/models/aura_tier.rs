use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TierKind {
    Glory,
    Shame,
}

/// A named achievement a pick earns at a threshold of gain, such as +40% or -20%.
#[model]
pub struct AuraTier {
    pub id: u64,
    pub kind: TierKind,
    pub threshold: i32,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl AuraTier {
    /// Loads every tier, glory first and highest first, then shame from mildest to worst.
    pub async fn ranked() -> laravel::Result<Tiers> {
        let tiers = AuraTier::query().order_by(AuraTier::threshold.desc()).get().await?;

        Ok(Tiers(tiers))
    }
}

#[derive(Clone, Debug)]
pub struct Tiers(pub Vec<AuraTier>);

impl Tiers {
    /// The best glory tier a peak gain such as 0.62 (+62%) has reached.
    pub fn glory(&self, peak_gain: f64) -> Option<&AuraTier> {
        self.0
            .iter()
            .filter(|tier| tier.kind == TierKind::Glory)
            .find(|tier| reached(peak_gain, tier.threshold))
    }

    /// Just under the lowest glory tier's gain, where a high starts to matter, such as 0.3999 for +40%.
    pub fn first_glory(&self) -> f64 {
        self.0
            .iter()
            .filter(|tier| tier.kind == TierKind::Glory)
            .map(|tier| f64::from(tier.threshold) / 100.0 - 1e-4)
            .fold(f64::INFINITY, f64::min)
            .min(1.0)
    }

    /// The worst shame tier a lowest closing gain such as -0.4 (-40%) has reached.
    pub fn shame(&self, lowest_gain: f64) -> Option<&AuraTier> {
        self.0
            .iter()
            .rev()
            .filter(|tier| tier.kind == TierKind::Shame)
            .find(|tier| reached(lowest_gain, tier.threshold))
    }
}

/// Whether a gain has reached a threshold in whole percent, rising for glory and falling for shame...
fn reached(gain: f64, threshold: i32) -> bool {
    let percent = (gain * 100.0 * 1e6).round() / 1e6;

    if threshold >= 0 {
        percent >= f64::from(threshold)
    } else {
        percent <= f64::from(threshold)
    }
}
