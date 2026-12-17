//! Small 3D vector type and helpers (port of the `vector` template and the
//! `vector_cross` / `vector_dot` / `vector_normalize` functions of the C++ library).

/// A 3-component vector.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector<T> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T> Vector<T> {
    /// Creates a vector from its components.
    pub const fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }
}

impl<T: Copy + Into<f32>> Vector<T> {
    /// Converts every component to `f32`.
    pub fn to_f32(&self) -> Vector<f32> {
        Vector::new(self.x.into(), self.y.into(), self.z.into())
    }

    /// Dot product, computed in `f32` (equivalent of `vector_dot`).
    pub fn dot<U: Copy + Into<f32>>(&self, other: &Vector<U>) -> f32 {
        let (a, b) = (self.to_f32(), other.to_f32());
        a.x * b.x + a.y * b.y + a.z * b.z
    }

    /// Cross product, computed in `f32` (equivalent of `vector_cross`).
    pub fn cross<U: Copy + Into<f32>>(&self, other: &Vector<U>) -> Vector<f32> {
        let (a, b) = (self.to_f32(), other.to_f32());
        Vector::new(
            a.y * b.z - a.z * b.y,
            a.z * b.x - a.x * b.z,
            a.x * b.y - a.y * b.x,
        )
    }
}

impl Vector<f32> {
    /// Scales the vector to unit length in place (equivalent of `vector_normalize`).
    ///
    /// As in the C++ version, a zero vector yields NaN components.
    pub fn normalize(&mut self) {
        let mag = self.dot(self).sqrt();
        self.x /= mag;
        self.y /= mag;
        self.z /= mag;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_and_cross() {
        let a = Vector::<i16>::new(1, 0, 0);
        let b = Vector::<i16>::new(0, 1, 0);
        assert_eq!(a.dot(&b), 0.0);
        assert_eq!(a.cross(&b), Vector::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn normalize() {
        let mut v = Vector::new(3.0f32, 0.0, 4.0);
        v.normalize();
        assert_eq!(v, Vector::new(0.6, 0.0, 0.8));
    }
}
