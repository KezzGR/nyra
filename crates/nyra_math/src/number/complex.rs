use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// A complex number with `f32` components.
///
/// # Representation
///
/// A complex number is represented as `a + bi`, where:
///
/// - `a` is the real part.
/// - `b` is the imaginary part.
/// - `i` is the imaginary unit satisfying `i² = -1`.
///
/// # Examples
///
/// ```
/// use nyra_math::Complex;
///
/// let z = Complex::new(3.0, 4.0);
///
/// assert_eq!(z.abs(), 5.0);
/// assert_eq!(z.conj(), Complex::new(3.0, -4.0));
/// ```
#[derive(Default, Debug, Copy, Clone, PartialEq)]
pub struct Complex {
    /// The real part.
    pub re: f32,

    /// The imaginary part.
    pub im: f32,
}

impl Complex {
    /// The additive identity `0 + 0i`.
    pub const ZERO: Self = Self::new(0.0, 0.0);

    /// The multiplicative identity `1 + 0i`.
    pub const ONE: Self = Self::new(1.0, 0.0);

    /// The imaginary unit `0 + 1i`.
    pub const I: Self = Self::new(0.0, 1.0);

    /// Creates a complex number from its real and imaginary parts.
    pub const fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }

    /// Creates a complex number with a zero imaginary part.
    pub const fn real(re: f32) -> Self {
        Self::new(re, 0.0)
    }

    /// Creates a complex number with a zero real part.
    pub const fn imag(im: f32) -> Self {
        Self::new(0.0, im)
    }

    /// Returns the modulus of the complex number.
    ///
    /// For `z = a + bi`, the modulus is `|z| = sqrt(a² + b²)`.
    pub fn abs(self) -> f32 {
        self.re.hypot(self.im)
    }

    /// Returns the squared modulus of the complex number.
    ///
    /// For `z = a + bi`, the squared modulus is `|z|² = a² + b²`.
    pub fn abs_squared(self) -> f32 {
        self.re * self.re + self.im * self.im
    }

    /// Returns the complex conjugate.
    ///
    /// For `z = a + bi`, its conjugate is `a - bi`.
    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }
}

/// The imaginary unit, equivalent to [`Complex::I`].
pub const I: Complex = Complex::I;

impl Add<Complex> for Complex {
    type Output = Complex;

    fn add(self, rhs: Complex) -> Self::Output {
        Self::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl Add<f32> for Complex {
    type Output = Complex;

    fn add(self, rhs: f32) -> Self::Output {
        Self::new(self.re + rhs, self.im)
    }
}

impl Add<Complex> for f32 {
    type Output = Complex;

    fn add(self, rhs: Complex) -> Self::Output {
        rhs + self
    }
}

impl Sub<Complex> for Complex {
    type Output = Complex;

    fn sub(self, rhs: Complex) -> Self::Output {
        Self::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl Sub<f32> for Complex {
    type Output = Complex;

    fn sub(self, rhs: f32) -> Self::Output {
        Self::new(self.re - rhs, self.im)
    }
}

impl Sub<Complex> for f32 {
    type Output = Complex;

    fn sub(self, rhs: Complex) -> Self::Output {
        Complex::new(self - rhs.re, -rhs.im)
    }
}

impl Neg for Complex {
    type Output = Complex;

    fn neg(self) -> Self::Output {
        Self::new(-self.re, -self.im)
    }
}

impl Mul<Complex> for Complex {
    type Output = Complex;

    fn mul(self, rhs: Complex) -> Self::Output {
        Self::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

impl Mul<f32> for Complex {
    type Output = Complex;

    fn mul(self, rhs: f32) -> Self::Output {
        Self::new(self.re * rhs, self.im * rhs)
    }
}

impl Mul<Complex> for f32 {
    type Output = Complex;

    fn mul(self, rhs: Complex) -> Self::Output {
        rhs * self
    }
}

impl Div<Complex> for Complex {
    type Output = Complex;

    fn div(self, rhs: Complex) -> Self::Output {
        (self * rhs.conj()) / rhs.abs_squared()
    }
}

impl Div<f32> for Complex {
    type Output = Complex;

    fn div(self, rhs: f32) -> Self::Output {
        Self::new(self.re / rhs, self.im / rhs)
    }
}

impl Div<Complex> for f32 {
    type Output = Complex;

    fn div(self, rhs: Complex) -> Self::Output {
        (self * rhs.conj()) / rhs.abs_squared()
    }
}

impl AddAssign<Complex> for Complex {
    fn add_assign(&mut self, rhs: Complex) {
        *self = *self + rhs
    }
}

impl AddAssign<f32> for Complex {
    fn add_assign(&mut self, rhs: f32) {
        *self = *self + rhs
    }
}

impl SubAssign<Complex> for Complex {
    fn sub_assign(&mut self, rhs: Complex) {
        *self = *self - rhs
    }
}

impl SubAssign<f32> for Complex {
    fn sub_assign(&mut self, rhs: f32) {
        *self = *self - rhs
    }
}

impl MulAssign<Complex> for Complex {
    fn mul_assign(&mut self, rhs: Complex) {
        *self = *self * rhs
    }
}

impl MulAssign<f32> for Complex {
    fn mul_assign(&mut self, rhs: f32) {
        *self = *self * rhs
    }
}

impl DivAssign<Complex> for Complex {
    fn div_assign(&mut self, rhs: Complex) {
        *self = *self / rhs
    }
}

impl DivAssign<f32> for Complex {
    fn div_assign(&mut self, rhs: f32) {
        *self = *self / rhs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-5;

    fn assert_close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < EPSILON,
            "expected {expected}, got {actual}"
        );
    }

    fn assert_complex_close(actual: Complex, expected: Complex) {
        assert_close(actual.re, expected.re);
        assert_close(actual.im, expected.im);
    }

    #[test]
    fn constants() {
        assert_eq!(Complex::ZERO, Complex::new(0.0, 0.0));
        assert_eq!(Complex::ONE, Complex::new(1.0, 0.0));
        assert_eq!(Complex::I, Complex::new(0.0, 1.0));
        assert_eq!(Complex::default(), Complex::ZERO);
        assert_eq!(I, Complex::I);
    }

    #[test]
    fn constructors() {
        let z = Complex::new(2.0, 3.0);

        assert_eq!(z.re, 2.0);
        assert_eq!(z.im, 3.0);

        assert_eq!(Complex::real(3.0), Complex::new(3.0, 0.0));
        assert_eq!(Complex::imag(4.0), Complex::new(0.0, 4.0));
    }

    #[test]
    fn addition() {
        let z = Complex::new(7.0, -3.0);
        let w = Complex::new(-4.0, 8.0);

        assert_eq!(z + w, Complex::new(3.0, 5.0));
        assert_eq!(z + 2.0, Complex::new(9.0, -3.0));
        assert_eq!(2.0 + z, Complex::new(9.0, -3.0));
    }

    #[test]
    fn subtraction() {
        let z = Complex::new(3.0, 4.0);
        let w = Complex::new(5.0, -7.0);

        assert_eq!(z - w, Complex::new(-2.0, 11.0));
        assert_eq!(z - 2.0, Complex::new(1.0, 4.0));
        assert_eq!(2.0 - z, Complex::new(-1.0, -4.0));
    }

    #[test]
    fn multiplication() {
        let z = Complex::new(4.0, -3.0);
        let w = Complex::new(-2.0, 5.0);

        assert_eq!(z * w, Complex::new(7.0, 26.0));
        assert_eq!(z * 2.0, Complex::new(8.0, -6.0));
        assert_eq!(2.0 * z, Complex::new(8.0, -6.0));
    }

    #[test]
    fn division() {
        let z = Complex::new(3.0, 7.0);
        let w = Complex::new(2.0, -5.0);

        assert_complex_close(z / w, Complex::new(-1.0, 1.0));

        assert_complex_close(z / 2.0, Complex::new(1.5, 3.5));

        assert_complex_close(
            12.0 / Complex::new(3.0, -4.0),
            Complex::new(36.0 / 25.0, 48.0 / 25.0),
        );
    }

    #[test]
    fn negation() {
        let z = Complex::new(2.0, -3.0);

        assert_eq!(-z, Complex::new(-2.0, 3.0));
    }

    #[test]
    fn assignment_operators() {
        let a = Complex::new(2.0, 3.0);
        let b = Complex::new(1.0, 2.0);

        let mut z = a;
        z += b;
        assert_eq!(z, a + b);

        let mut z = a;
        z -= b;
        assert_eq!(z, a - b);

        let mut z = a;
        z *= b;
        assert_eq!(z, a * b);

        let mut z = a;
        z /= b;
        assert_eq!(z, a / b);
    }

    #[test]
    fn scalar_assignment_operators() {
        let a = Complex::new(2.0, 3.0);

        let mut z = a;
        z += 2.0;
        assert_eq!(z, a + 2.0);

        let mut z = a;
        z -= 2.0;
        assert_eq!(z, a - 2.0);

        let mut z = a;
        z *= 2.0;
        assert_eq!(z, a * 2.0);

        let mut z = a;
        z /= 2.0;
        assert_eq!(z, a / 2.0);
    }

    #[test]
    fn absolute_value() {
        assert_close(Complex::new(3.0, 4.0).abs(), 5.0);
        assert_close(Complex::new(-3.0, -4.0).abs(), 5.0);
        assert_close(Complex::ZERO.abs(), 0.0);
        assert_close(Complex::ONE.abs(), 1.0);
        assert_close(Complex::I.abs(), 1.0);
    }

    #[test]
    fn absolute_value_squared() {
        assert_close(Complex::new(3.0, 4.0).abs_squared(), 25.0);
        assert_close(Complex::new(-3.0, -4.0).abs_squared(), 25.0);
        assert_close(Complex::ZERO.abs_squared(), 0.0);
        assert_close(Complex::ONE.abs_squared(), 1.0);
        assert_close(Complex::I.abs_squared(), 1.0);
    }

    #[test]
    fn conjugation() {
        assert_eq!(Complex::new(2.0, 3.0).conj(), Complex::new(2.0, -3.0));
        assert_eq!(Complex::new(2.0, -3.0).conj(), Complex::new(2.0, 3.0));
        assert_eq!(Complex::ONE.conj(), Complex::ONE);
        assert_eq!(Complex::I.conj(), -Complex::I);
    }

    #[test]
    fn imaginary_unit_powers() {
        assert_eq!(I * I, -Complex::ONE);
        assert_eq!(I * I * I, -I);
        assert_eq!(I * I * I * I, Complex::ONE);
    }

    #[test]
    fn double_conjugation() {
        let z = Complex::new(2.0, 3.0);

        assert_eq!(z.conj().conj(), z);
    }

    #[test]
    fn conjugate_of_sum() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, 2.0);

        assert_complex_close((z + w).conj(), z.conj() + w.conj());
    }

    #[test]
    fn conjugate_of_difference() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, 2.0);

        assert_complex_close((z - w).conj(), z.conj() - w.conj());
    }

    #[test]
    fn conjugate_of_product() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, 2.0);

        assert_complex_close((z * w).conj(), z.conj() * w.conj());
    }

    #[test]
    fn conjugate_of_inverse() {
        let z = Complex::new(2.0, 3.0);

        assert_complex_close((1.0 / z).conj(), 1.0 / z.conj());
    }

    #[test]
    fn conjugate_of_quotient() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, 2.0);

        assert_complex_close((z / w).conj(), z.conj() / w.conj());
    }

    #[test]
    fn conjugation_preserves_abs() {
        let z = Complex::new(2.0, 3.0);

        assert_close(z.conj().abs(), z.abs());
    }

    #[test]
    fn conjugate_product() {
        let z = Complex::new(2.0, 3.0);

        assert_complex_close(z * z.conj(), Complex::real(z.abs_squared()));
    }

    // Место под свойства модуля комплексного числа.

    #[test]
    fn additive_identity() {
        let z = Complex::new(2.0, 3.0);

        assert_eq!(z + Complex::ZERO, z);
        assert_eq!(Complex::ZERO + z, z);
    }

    #[test]
    fn multiplicative_identity() {
        let z = Complex::new(2.0, 3.0);

        assert_eq!(z * Complex::ONE, z);
        assert_eq!(Complex::ONE * z, z);
    }

    #[test]
    fn additive_inverse() {
        let z = Complex::new(2.0, 3.0);

        assert_eq!(z + (-z), Complex::ZERO);
        assert_eq!((-z) + z, Complex::ZERO);
    }

    #[test]
    fn multiplicative_inverse() {
        let z = Complex::new(2.0, 3.0);

        assert_complex_close(z * (1.0 / z), Complex::ONE);

        assert_complex_close((1.0 / z) * z, Complex::ONE);
    }

    #[test]
    fn addition_is_commutative() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, -2.0);

        assert_complex_close(z + w, w + z);
    }

    #[test]
    fn multiplication_is_commutative() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, -2.0);

        assert_complex_close(z * w, w * z);
    }

    #[test]
    fn addition_is_associative() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, -2.0);
        let v = Complex::new(-4.0, 5.0);

        assert_complex_close((z + w) + v, z + (w + v));
    }

    #[test]
    fn multiplication_is_associative() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, -2.0);
        let v = Complex::new(-4.0, 5.0);

        assert_complex_close((z * w) * v, z * (w * v));
    }

    #[test]
    fn multiplication_is_distributive() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, -2.0);
        let v = Complex::new(-4.0, 5.0);

        assert_complex_close(z * (w + v), z * w + z * v);

        assert_complex_close((w + v) * z, w * z + v * z);
    }

    #[test]
    fn multiplication_by_zero() {
        let z = Complex::new(2.0, 3.0);

        assert_eq!(z * Complex::ZERO, Complex::ZERO);
        assert_eq!(Complex::ZERO * z, Complex::ZERO);
    }
}
