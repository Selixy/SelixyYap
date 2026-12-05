//! Critically damped spring on the distance left to scroll, in lines.
//! A new notch adds to the distance and keeps the speed, so nothing jerks.

const STIFFNESS: f32 = 26.0;

pub(super) fn add_notch(remaining: &mut f32, speed: &mut f32, notch: f32) {
    if notch != 0.0 && remaining.signum() != notch.signum() {
        *remaining = 0.0;
        *speed = 0.0;
    }
    *remaining += notch;
}

pub(super) fn spring(remaining: f32, speed: f32, dt: f32) -> (f32, f32) {
    let decay = (-STIFFNESS * dt).exp();
    let carry = speed + STIFFNESS * remaining;
    let next = (remaining + carry * dt) * decay;
    if next.signum() != remaining.signum() {
        return (0.0, 0.0);
    }
    (next, (speed - STIFFNESS * carry * dt) * decay)
}
