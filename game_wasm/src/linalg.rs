use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }

    pub fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }

    pub fn scale(self, s: f32) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }

    /// Hasil kali titik: x1*x2 + y1*y2.
    pub fn dot(self, o: Vec2) -> f32 {
        self.x * o.x + self.y * o.y
    }

    /// Panjang (norm Euclidean) vektor.
    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Vektor satuan searah; vektor nol dikembalikan apa adanya.
    pub fn normalize(self) -> Vec2 {
        let n = self.norm();
        if n < 1e-6 {
            self
        } else {
            self.scale(1.0 / n)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn add_sub_scale_work_componentwise() {
        let a = Vec2::new(1.0, 2.0);
        let b = Vec2::new(3.0, -4.0);
        assert_eq!(a.add(b), Vec2::new(4.0, -2.0));
        assert_eq!(a.sub(b), Vec2::new(-2.0, 6.0));
        assert_eq!(a.scale(-2.0), Vec2::new(-2.0, -4.0));
    }

    #[test]
    fn dot_product_matches_hand_calculation() {
        assert_eq!(Vec2::new(1.0, 2.0).dot(Vec2::new(3.0, 4.0)), 11.0);
        assert_eq!(Vec2::new(1.0, 0.0).dot(Vec2::new(0.0, 7.0)), 0.0);
    }

    #[test]
    fn norm_of_3_4_is_5() {
        assert_eq!(Vec2::new(3.0, 4.0).norm(), 5.0);
        assert_eq!(Vec2::new(0.0, 0.0).norm(), 0.0);
    }

    #[test]
    fn normalize_gives_unit_vector_and_keeps_zero() {
        let u = Vec2::new(3.0, 4.0).normalize();
        assert!(close(u.x, 0.6) && close(u.y, 0.8));
        assert!(close(u.norm(), 1.0));
        assert_eq!(Vec2::new(0.0, 0.0).normalize(), Vec2::new(0.0, 0.0));
    }
}
