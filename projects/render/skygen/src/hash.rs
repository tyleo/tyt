/// A hash of `p` from `0` to below `1`, Dave Hoskins' `hash12`.
pub fn hash([x, y]: [f64; 2]) -> f64 {
    let fract = |value: f64| value - value.floor();
    let (qx, qy) = (fract(x * 0.1031), fract(y * 0.1031));
    let mut q = [qx, qy, qx];
    let d = q[0] * (q[1] + 33.33) + q[1] * (q[2] + 33.33) + q[2] * (q[0] + 33.33);
    q = q.map(|part| part + d);

    fract((q[0] + q[1]) * q[2])
}
