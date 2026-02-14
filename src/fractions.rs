use num::Integer;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy)]
pub struct Fraction<T>(T, T)
where
    T: Integer + Clone + Copy;

impl<T> Fraction<T>
where
    T: Integer + Clone + Copy,
{
    pub fn new(num: T, den: T) -> Fraction<T> {
        Fraction(num, den)
    }

    pub fn simplify(self) -> Fraction<T> {
        let x = self.0.gcd(&self.1);
        Fraction(self.0 / x, self.1 / x)
    }
}

impl<T> Add for Fraction<T>
where
    T: Integer + Clone + Copy,
{
    type Output = Fraction<T>;

    fn add(self, rhs: Self) -> Self::Output {
        Fraction::new(self.0 * rhs.1 + self.1 * rhs.0, self.1 * rhs.1).simplify()
    }
}

impl<T> Sub for Fraction<T>
where
    T: Integer + Clone + Copy,
{
    type Output = Fraction<T>;

    fn sub(self, rhs: Self) -> Self::Output {
        Fraction::new(self.0 * rhs.1 - self.1 * rhs.0, self.1 * rhs.1).simplify()
    }
}

impl<T> Mul for Fraction<T>
where
    T: Integer + Clone + Copy,
{
    type Output = Fraction<T>;

    fn mul(self, rhs: Self) -> Self::Output {
        Fraction::new(self.0 * rhs.0, self.1 * rhs.1).simplify()
    }
}

impl<T> Div for Fraction<T>
where
    T: Integer + Clone + Copy,
{
    type Output = Fraction<T>;

    fn div(self, rhs: Self) -> Self::Output {
        Fraction::new(self.0 * rhs.1, self.1 * rhs.0).simplify()
    }
}
