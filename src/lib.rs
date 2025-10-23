use std::fmt;
use std::ops::{Add, AddAssign};

const SCALE: f32 = f32::from_bits(1 << 24);
const BIAS: u32 = 1f32.to_bits();

#[derive(Copy, Clone, Default)]
pub struct MorrisF32(f32);

impl MorrisF32 {
    pub const fn zero() -> Self {
        Self(0.0)
    }
    
    pub fn from_u32(value: u32) -> Self {
        let s = value as f32;
        let e = value.wrapping_sub(s as u32) as i32;

        let mut s = s.to_bits() - BIAS;
        if e != 0 {
            let exp = s >> 23;
            let r = rand::random::<u32>() & ((1 << exp) - 1);
            if r < (e.abs() as u32) {
                if e < 0 {
                    s -= 1;
                } else {
                    s += 1;
                }
            }
        }

        Self(f32::from_bits(s))
    }

    pub fn from_u64(value: u64) -> Self {
        let s = value as f32;
        let e = value.wrapping_sub(s as u64) as i64;

        let mut s = s.to_bits() - BIAS;
        if e != 0 {
            let exp = s >> 23;
            let r = rand::random::<u32>() & ((1 << exp) - 1);
            if r < (e.abs() as u32) {
                if e < 0 {
                    s -= 1;
                } else {
                    s += 1;
                }
            }
        }

        Self(f32::from_bits(s))
    }

    pub const fn from_u32_trunc(value: u32) -> Self {
        Self((value as f32) * SCALE)
    }
}

impl Add for MorrisF32 {
    type Output = MorrisF32;

    fn add(self, rhs: Self) -> Self::Output {
        let (mut s, e) = twosum(self.0, rhs.0);
        if e == 0.0 {
            return Self(s);
        }

        let r = rand::random_range(0.0..=e.abs());
        if r < e.abs() {
            if e >= 0.0 {
                s = s.next_up();
            } else {
                s = s.next_down();
            }
        }

        return Self(s);
    }
}

impl Add<u32> for MorrisF32 {
    type Output = MorrisF32;

    fn add(self, rhs: u32) -> Self::Output {
        self + Self::from_u32(rhs)
    }
}

impl AddAssign for MorrisF32 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl AddAssign<u32> for MorrisF32 {
    fn add_assign(&mut self, rhs: u32) {
        *self = *self + rhs;
    }
}

impl fmt::Debug for MorrisF32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("MorrisF32")
            .field(&std::format_args!("{self}"))
            .finish()
    }
}

impl fmt::Display for MorrisF32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unbiased = f32::from_bits(f32::to_bits(self.0) + BIAS);
        unbiased.fmt(f)
    }
}

// Returns the sum of two floats and their residual
fn twosum(a: f32, b: f32) -> (f32, f32) {
    let s = a + b;
    let e = b - (s - a);

    (s, e)
}
