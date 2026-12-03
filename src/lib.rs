//! Two small witnesses extracted from the larger Frequence research programme.

pub const SCALE: i64 = 1_000_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Orientation {
    Lower,
    Upper,
}

fn release_field(x: [f64; 2], orientation: Orientation, bridge: bool) -> [f64; 2] {
    let h = f64::from(u8::from(bridge));
    let diagonal = 1.0 + h;
    let upper = f64::from(u8::from(orientation == Orientation::Upper)) - h;
    let lower = f64::from(u8::from(orientation == Orientation::Lower)) - h;
    let det = diagonal * diagonal - lower * upper;
    [
        (-diagonal * x[0] + upper * x[1]) / det,
        (lower * x[0] - diagonal * x[1]) / det,
    ]
}

fn shifted(x: [f64; 2], dx: [f64; 2], t: f64) -> [f64; 2] {
    std::array::from_fn(|i| x[i] + t * dx[i])
}

fn release(mut x: [f64; 2], orientation: Orientation, bridge: bool, steps: usize) -> [f64; 2] {
    let dt = 1.0 / steps as f64;
    for _ in 0..steps {
        let a = release_field(x, orientation, bridge);
        let b = release_field(shifted(x, a, dt / 2.0), orientation, bridge);
        let c = release_field(shifted(x, b, dt / 2.0), orientation, bridge);
        let d = release_field(shifted(x, c, dt), orientation, bridge);
        for i in 0..2 {
            x[i] += dt * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]) / 6.0;
        }
    }
    x
}

#[derive(Clone, Copy, Debug)]
pub struct Probe {
    pub fixed: f64,
    pub switched: f64,
}

/// Unit free release followed by a unit release with the chosen instrument.
/// The first port is read at the end; the state is not reset between segments.
pub fn probe(orientation: Orientation, steps: usize) -> Option<Probe> {
    if steps == 0 {
        return None;
    }
    let x = release([1.0, 0.0], orientation, false, steps);
    Some(Probe {
        fixed: release(x, orientation, false, steps)[0],
        switched: release(x, orientation, true, steps)[0],
    })
}

pub fn analytic_gap() -> f64 {
    (-1.5_f64).exp() / 4.0
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Guard {
    /// Bounds on the normalized geometry, in millionths.
    pub gap_micro: u32,
    pub minimum_stiffness: u16,
    pub maximum_force_micro: u32,
}

impl Guard {
    /// Exact inward margin of the normalized moving-state guard.
    pub fn margin_micro(self) -> Option<i64> {
        let gap = i64::from(self.gap_micro);
        if gap > SCALE {
            return None;
        }
        let face = i64::from(self.minimum_stiffness.min(9));
        Some(face * (SCALE - gap) - i64::from(self.maximum_force_micro))
    }
}

pub const AXIAL: Guard = Guard {
    gap_micro: 875_000,
    minimum_stiffness: 4,
    maximum_force_micro: 1_253_000,
};

pub const LATERAL: Guard = Guard {
    // g0 = 1/2, plus (1 + 29/200)/20 including the stopping overrun.
    gap_micro: 557_250,
    ..AXIAL
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_readout_cannot_tell_the_models_apart() {
        let a = probe(Orientation::Lower, 256).unwrap();
        let b = probe(Orientation::Upper, 256).unwrap();
        assert_eq!(a.fixed, b.fixed);
        assert!((a.fixed - (-2.0_f64).exp()).abs() < 1e-10);
    }

    #[test]
    fn the_bridge_exposes_the_hidden_orientation() {
        let a = probe(Orientation::Lower, 256).unwrap();
        let b = probe(Orientation::Upper, 256).unwrap();
        assert!((b.switched - a.switched - analytic_gap()).abs() < 1e-10);
    }

    #[test]
    fn reject_empty_integration_and_invalid_geometry() {
        assert!(probe(Orientation::Lower, 0).is_none());
        assert_eq!(
            Guard {
                gap_micro: 1_000_001,
                ..LATERAL
            }
            .margin_micro(),
            None
        );
    }

    #[test]
    fn a_safe_endpoint_does_not_certify_an_axial_withdrawal() {
        assert_eq!(AXIAL.margin_micro(), Some(-753_000));
        assert_eq!(LATERAL.margin_micro(), Some(518_000));
        // If the successor loses all stiffness here, axial equilibrium
        // exceeds the service limit: 4*g + F > 4 in integer micro-units.
        assert!(4 * AXIAL.gap_micro + 1_250_000 > 4_000_000);
    }

    #[test]
    fn inward_margin_is_the_minimum_of_the_piecewise_linear_face() {
        for k in [0_u16, 1, 4, 9, 15] {
            for gap in [0_u32, 250_000, 557_250, 1_000_000] {
                let face = |position: i64| {
                    i64::from(k) * (position - i64::from(gap)).max(0) + 9 * (SCALE - position)
                };
                let exact = [0, i64::from(gap), SCALE]
                    .into_iter()
                    .map(face)
                    .min()
                    .unwrap();
                let guard = Guard {
                    gap_micro: gap,
                    minimum_stiffness: k,
                    maximum_force_micro: 0,
                };
                assert_eq!(guard.margin_micro(), Some(exact));
            }
        }
    }
}
