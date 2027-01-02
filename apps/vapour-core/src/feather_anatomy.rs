//! Anatomically grounded avian feather & phoenix wing topology simulation.
//!
//! Mirrors `packages/vapour-render/feather_anatomy.blood` and
//! `ship/vapour-rice/apps/vapour-rice/feather-anatomy.sexp`, based on
//! USFWS Feather Atlas, Cornell Lab Bird Academy, and HawkWatch International.

use crate::wing_sim::{FlightMode, WingFrame};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

pub const PRIMARY_COUNT: usize = 10;
pub const SECONDARY_COUNT: usize = 12;
pub const TERTIAL_COUNT: usize = 4;
pub const ALULA_COUNT: usize = 3;
pub const COVERT_COUNT: usize = 18;
pub const RECTRIX_COUNT: usize = 12;

/// Bone-anchored avian feather tract.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FeatherTract {
    /// Ten outer remiges anchored to the manus ("hand") — thrust & steering.
    Primary,
    /// Inner remiges anchored to the ulna ("forearm") — lift airfoil.
    Secondary,
    /// Innermost remiges anchored to the humerus — body bridge.
    Tertial,
    /// Three short leading-edge thumb feathers preventing stall in slow flight.
    Alula,
    /// Layered lesser/median/greater contour shingles over the feather bases.
    Covert,
    /// Tail feathers (rectrices); central pair extended into phoenix streamers.
    Rectrix,
}

impl FeatherTract {
    /// Feather count per tract (per wing for wing tracts; total for `Rectrix`).
    pub const fn count(self) -> usize {
        match self {
            Self::Primary => PRIMARY_COUNT,
            Self::Secondary => SECONDARY_COUNT,
            Self::Tertial => TERTIAL_COUNT,
            Self::Alula => ALULA_COUNT,
            Self::Covert => COVERT_COUNT,
            Self::Rectrix => RECTRIX_COUNT,
        }
    }
}

/// Physical geometry of one feather vane and rachis.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct FeatherSpec {
    pub tract: FeatherTract,
    pub index: usize,
    pub length_mm: f32,
    pub calamus_ratio: f32,
    pub anterior_vane_mm: f32,
    pub posterior_vane_mm: f32,
    /// Leading-vane narrowing (`0.0` smooth, `1.0` deep raptor-finger notch).
    pub emargination: f32,
    pub camber_deg: f32,
    pub barbs_per_side: usize,
}

impl FeatherSpec {
    /// Returns `true` when the trailing (posterior) vane is wider than the leading vane.
    pub fn has_aerodynamic_asymmetry(&self) -> bool {
        self.posterior_vane_mm > self.anterior_vane_mm
    }
}

/// Total feather count on one articulated wing.
pub const fn total_wing_feathers() -> usize {
    PRIMARY_COUNT + SECONDARY_COUNT + TERTIAL_COUNT + ALULA_COUNT + COVERT_COUNT
}

/// Total feather count on the full phoenix (both wings + 12 rectrices).
pub const fn total_phoenix_feathers() -> usize {
    total_wing_feathers() * 2 + RECTRIX_COUNT
}

/// Emargination ratio (`0.0..=1.0`) for primary index `0..=9` (`P1..=P10`).
pub fn primary_emargination(idx: usize) -> f32 {
    match idx {
        0..=5 => 0.0,
        6 => 0.22,
        7 => 0.42,
        8 => 0.56,
        _ => 0.64,
    }
}

/// Returns the anatomical specification for a feather within a tract.
pub fn feather_spec(tract: FeatherTract, raw_idx: usize) -> FeatherSpec {
    let idx = raw_idx.min(tract.count().saturating_sub(1));
    match tract {
        FeatherTract::Primary => FeatherSpec {
            tract,
            index: idx,
            length_mm: 240.0 + (idx as f32) * 22.0,
            calamus_ratio: 0.16,
            anterior_vane_mm: 9.0 + (idx as f32) / 3.0,
            posterior_vane_mm: 24.0 - (idx as f32) / 2.0,
            emargination: primary_emargination(idx),
            camber_deg: -4.5 - (idx as f32) * 0.6,
            barbs_per_side: 36 + idx * 2,
        },
        FeatherTract::Secondary => FeatherSpec {
            tract,
            index: idx,
            length_mm: 210.0 - (idx as f32) * 4.0,
            calamus_ratio: 0.145,
            anterior_vane_mm: 12.0,
            posterior_vane_mm: 28.0,
            emargination: 0.0,
            camber_deg: -6.2,
            barbs_per_side: 30,
        },
        FeatherTract::Tertial => FeatherSpec {
            tract,
            index: idx,
            length_mm: 145.0 - (idx as f32) * 12.0,
            calamus_ratio: 0.14,
            anterior_vane_mm: 13.0,
            posterior_vane_mm: 22.0,
            emargination: 0.0,
            camber_deg: -3.5,
            barbs_per_side: 22,
        },
        FeatherTract::Alula => FeatherSpec {
            tract,
            index: idx,
            length_mm: 52.0 + (idx as f32) * 14.0,
            calamus_ratio: 0.19,
            anterior_vane_mm: 5.0,
            posterior_vane_mm: 11.0,
            emargination: 0.18,
            camber_deg: -2.8,
            barbs_per_side: 14,
        },
        FeatherTract::Covert => FeatherSpec {
            tract,
            index: idx,
            length_mm: 48.0 + ((idx % 6) as f32) * 10.0,
            calamus_ratio: 0.15,
            anterior_vane_mm: 10.0,
            posterior_vane_mm: 15.0,
            emargination: 0.0,
            camber_deg: -2.0,
            barbs_per_side: 14,
        },
        FeatherTract::Rectrix => {
            let is_streamer = idx == 5 || idx == 6;
            FeatherSpec {
                tract,
                index: idx,
                length_mm: if is_streamer {
                    540.0
                } else {
                    290.0 + ((idx % 4) as f32) * 24.0
                },
                calamus_ratio: 0.13,
                anterior_vane_mm: 11.0,
                posterior_vane_mm: 20.0,
                emargination: 0.0,
                camber_deg: -1.8,
                barbs_per_side: if is_streamer { 48 } else { 28 },
            }
        }
    }
}

/// Alula leading-edge deployment angle (degrees) for a given flight mode.
pub const fn alula_deploy_deg(mode: FlightMode) -> f32 {
    match mode {
        FlightMode::Idle => 2.0,
        FlightMode::Soar => 4.0,
        FlightMode::Hover => 28.0,
        FlightMode::Flap => 19.0,
    }
}

/// Instantaneous deflected pose of a single feather during a wing stroke.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeatherPose {
    pub spec: FeatherSpec,
    pub deflection_deg: f32,
    pub barb_flutter: f32,
}

/// Evaluates an individual feather's deflection and barb flutter from a `WingFrame`.
pub fn evaluate_feather(frame: &WingFrame, spec: FeatherSpec, wind: f32) -> FeatherPose {
    let wind = if wind.is_finite() {
        wind.clamp(0.0, 2.0)
    } else {
        0.0
    };
    let omega = frame.phase * TAU;
    let lag = (spec.index as f32) * 0.24;
    let stiffness = match spec.tract {
        FeatherTract::Primary => 2.2 + (spec.index as f32) * 0.9,
        FeatherTract::Secondary => 1.8,
        FeatherTract::Tertial => 1.2,
        FeatherTract::Alula => 0.9,
        FeatherTract::Covert => 0.6,
        FeatherTract::Rectrix => 3.1,
    };
    let base = match spec.tract {
        FeatherTract::Alula => alula_deploy_deg(frame.mode),
        _ => frame.wrist_deg * 0.33,
    };
    let deflection_deg = base + spec.camber_deg + (omega - lag).sin() * stiffness;
    let barb_flutter = (wind * 0.55 + frame.drag * 0.45).clamp(0.0, 1.0);
    FeatherPose {
        spec,
        deflection_deg,
        barb_flutter,
    }
}

/// Evaluates all 10 primary remiges for a single frame (inner P1 to outer P10).
pub fn evaluate_primaries(frame: &WingFrame, wind: f32) -> [FeatherPose; PRIMARY_COUNT] {
    std::array::from_fn(|i| evaluate_feather(frame, feather_spec(FeatherTract::Primary, i), wind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wing_sim::evaluate_wing;

    #[test]
    fn feather_totals_match_avian_anatomy() {
        assert_eq!(total_wing_feathers(), 47);
        assert_eq!(total_phoenix_feathers(), 106);
        assert_eq!(FeatherTract::Primary.count(), 10);
        assert_eq!(FeatherTract::Alula.count(), 3);
        assert_eq!(FeatherTract::Rectrix.count(), 12);
    }

    #[test]
    fn outer_primaries_emarginate_and_vanes_are_asymmetric() {
        let p2 = feather_spec(FeatherTract::Primary, 2);
        let p9 = feather_spec(FeatherTract::Primary, 9);
        assert_eq!(p2.emargination, 0.0);
        assert!(p9.emargination > 0.5);
        assert!(p9.length_mm > p2.length_mm);
        assert!(p2.has_aerodynamic_asymmetry());
        assert!(p9.has_aerodynamic_asymmetry());
        assert!(feather_spec(FeatherTract::Secondary, 0).has_aerodynamic_asymmetry());
        assert!(feather_spec(FeatherTract::Alula, 0).has_aerodynamic_asymmetry());
    }

    #[test]
    fn alula_deploys_highest_in_hover_and_primaries_cascade() {
        assert!(alula_deploy_deg(FlightMode::Hover) > alula_deploy_deg(FlightMode::Soar));
        let frame = evaluate_wing(FlightMode::Flap, 0.18, 0.4);
        let primaries = evaluate_primaries(&frame, 0.4);
        assert!((primaries[0].deflection_deg - primaries[9].deflection_deg).abs() > 2.0);
        assert!(primaries[9].barb_flutter > 0.0);
        assert!(
            feather_spec(FeatherTract::Rectrix, 5).length_mm
                > feather_spec(FeatherTract::Rectrix, 0).length_mm
        );
    }
}
