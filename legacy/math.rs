// The XP system CRT exports double-precision C89 math functions.
extern "C" {
    fn sin(x: f64) -> f64;
    fn cos(x: f64) -> f64;
    fn floor(x: f64) -> f64;
    fn ceil(x: f64) -> f64;
    fn sqrt(x: f64) -> f64;
    fn exp(x: f64) -> f64;
    fn pow(x: f64, y: f64) -> f64;
    fn atan2(y: f64, x: f64) -> f64;
}
pub trait FloatOps: Sized {
    fn sin(self) -> Self;
    fn cos(self) -> Self;
    fn sin_cos(self) -> (Self, Self);
    fn sqrt(self) -> Self;
    fn floor(self) -> Self;
    fn ceil(self) -> Self;
    fn round(self) -> Self;
    fn exp(self) -> Self;
    fn powf(self, y: Self) -> Self;
    fn powi(self, y: i32) -> Self;
    fn atan2(self, x: Self) -> Self;
    fn hypot(self, x: Self) -> Self;
    fn rem_euclid(self, x: Self) -> Self;
    fn fract(self) -> Self;
}

impl FloatOps for f32 {
    fn sin(self) -> Self {
        unsafe { sin(self.into()) as f32 }
    }
    fn cos(self) -> Self {
        unsafe { cos(self.into()) as f32 }
    }
    fn sin_cos(self) -> (Self, Self) {
        (self.sin(), self.cos())
    }
    fn sqrt(self) -> Self {
        unsafe { sqrt(self.into()) as f32 }
    }
    fn floor(self) -> Self {
        unsafe { floor(self.into()) as f32 }
    }
    fn ceil(self) -> Self {
        unsafe { ceil(self.into()) as f32 }
    }
    fn round(self) -> Self {
        if self < 0.0 {
            (self - 0.5).ceil()
        } else {
            (self + 0.5).floor()
        }
    }
    fn exp(self) -> Self {
        unsafe { exp(self.into()) as f32 }
    }
    fn powf(self, y: Self) -> Self {
        unsafe { pow(self.into(), y.into()) as f32 }
    }
    fn powi(self, y: i32) -> Self {
        match y {
            2 => self * self,
            3 => self * self * self,
            5 => self * self * self * self * self,
            _ => self.powf(y as f32),
        }
    }
    fn atan2(self, x: Self) -> Self {
        unsafe { atan2(self.into(), x.into()) as f32 }
    }
    fn hypot(self, x: Self) -> Self {
        (self * self + x * x).sqrt()
    }
    fn rem_euclid(self, x: Self) -> Self {
        let r = self % x;
        if r < 0.0 {
            r + x.abs()
        } else {
            r
        }
    }
    fn fract(self) -> Self {
        self % 1.0
    }
}
