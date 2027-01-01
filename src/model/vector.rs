//==================================================================================================
// Function Name: cross
//   Description: Take the cross product of two vectors.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

//==================================================================================================
// Function Name: normalize
//   Description: Scale a vector to unit length.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn normalize(v: [f64; 3]) -> [f64; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
        .sqrt()
        .max(1.0e-12);
    [v[0] / length, v[1] / length, v[2] / length]
}

//==================================================================================================
// Function Name: rotate
//   Description: Turn a vector about a unit axis by an angle using the Rodrigues formula.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn rotate(vector: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (sin, cos) = angle.sin_cos();
    let along = scale(axis, dot(axis, vector) * (1.0 - cos));
    let across = scale(cross(axis, vector), sin);
    [0, 1, 2].map(|k| vector[k] * cos + across[k] + along[k])
}

//==================================================================================================
// Function Name: dot
//   Description: Take the dot product of two vectors.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

//==================================================================================================
// Function Name: scale
//   Description: Multiply a vector by a number.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn scale(v: [f64; 3], factor: f64) -> [f64; 3] {
    v.map(|value| value * factor)
}

//==================================================================================================
// Function Name: sub
//   Description: Subtract a vector from another.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
