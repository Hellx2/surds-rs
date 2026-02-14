pub mod fractions;

/// Surd(Coefficient, Base, Body)
pub struct Surd<T, U>(
    pub fractions::Fraction<T>,
    pub u8,
    pub fractions::Fraction<U>,
)
where
    T: num::Integer + Clone + Copy,
    U: num::Integer + Clone + Copy;

impl<T, U> Surd<T, U>
where
    T: num::Integer + Clone + Copy,
    U: num::Integer + Clone + Copy,
{
    pub fn extract_squares(&mut self) {
        for i in 0..(self.2.sqrt()) {}
    }
}
