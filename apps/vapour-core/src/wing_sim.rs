use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// Number of trailing primary feather vanes simulated per articulated wing.
pub const FEATHER_COUNT: usize = 6;

/// Flight kinematics preset controlling stroke period, amplitude, and ember glow.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FlightMode {
    Idle,
    Hover,
    Soar,
    Flap,
}

impl FlightMode {
    /// Duration of one complete wing-stroke cycle, in seconds.
    pub fn period_secs(self) -> f32 {
        match self {
            Self::Idle => 3.6,
            Self::Hover => 1.15,
            Self::Soar => 4.4,
            Self::Flap => 0.78,
        }
    }

    /// Peak shoulder sweep angle before wind scaling, in degrees.
    pub fn amplitude_deg(self) -> f32 {
        match self {
            Self::Idle => 4.5,
            Self::Hover => 18.0,
            Self::Soar => 9.5,
            Self::Flap => 27.0,
        }
    }

    /// Baseline ember intensity at the wingtips in `0.0..=1.0`.
    pub fn base_glow(self) -> f32 {
        match self {
            Self::Idle => 0.35,
            Self::Hover => 0.68,
            Self::Soar => 0.52,
            Self::Flap => 0.92,
        }
    }
}

/// Instantaneous kinematic state for a single frame of the phoenix wing simulation.
#[derive(Debug, Clone, PartialEq)]
pub struct WingFrame {
    pub mode: FlightMode,
    pub phase: f32,
    pub shoulder_deg: f32,
    pub wrist_deg: f32,
    pub lift: f32,
    pub drag: f32,
    pub tip_glow: f32,
    pub feather_deg: [f32; FEATHER_COUNT],
}

/// Evaluates one deterministic frame of the articulated phoenix wing simulation.
pub fn evaluate_wing(mode: FlightMode, time_secs: f32, wind: f32) -> WingFrame {
    let time_secs = if time_secs.is_finite() {
        time_secs
    } else {
        0.0
    };
    let wind = if wind.is_finite() {
        wind.clamp(0.0, 2.0)
    } else {
        0.0
    };
    let period = mode.period_secs();
    let phase = (time_secs / period).rem_euclid(1.0);
    let omega = phase * TAU;
    let amp = mode.amplitude_deg() * (1.0 + wind * 0.14);

    // Asymmetric stroke: faster downstroke produces positive net lift.
    let stroke = omega.sin() + 0.18 * (2.0 * omega).sin();
    let shoulder_deg = stroke * amp;
    let wrist_deg = (omega - 0.95).sin() * (amp * 0.62);
    let velocity = omega.cos();
    let lift = (-velocity).max(0.0) * 0.92 + velocity.max(0.0) * 0.16;
    let drag = velocity.abs() * 0.34;
    let tip_glow = (mode.base_glow() + velocity.abs() * 0.14).clamp(0.0, 1.0);

    let mut feather_deg = [0.0_f32; FEATHER_COUNT];
    for (i, slot) in feather_deg.iter_mut().enumerate() {
        let idx = i as f32;
        let lag = idx * 0.24;
        *slot = wrist_deg * 0.45 + (omega - lag).sin() * (2.2 + idx * 1.9);
    }

    WingFrame {
        mode,
        phase,
        shoulder_deg,
        wrist_deg,
        lift,
        drag,
        tip_glow,
        feather_deg,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flap_exceeds_idle_amplitude_and_glow() {
        let idle = evaluate_wing(FlightMode::Idle, 0.9, 0.0);
        let flap = evaluate_wing(FlightMode::Flap, 0.195, 0.2);
        assert!(flap.shoulder_deg.abs() > idle.shoulder_deg.abs());
        assert!(flap.tip_glow > idle.tip_glow);
        assert!((0.0..=1.0).contains(&flap.tip_glow));
    }

    #[test]
    fn feather_cascade_propagates_across_all_six_vanes() {
        let f = evaluate_wing(FlightMode::Hover, 0.3, 0.5);
        assert_eq!(f.feather_deg.len(), FEATHER_COUNT);
        assert!((f.feather_deg[0] - f.feather_deg[5]).abs() > 0.5);
    }
}
