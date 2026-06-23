use crate::fix::hylo;
use crate::functor::Functor;
use std::f64::consts::PI;
use std::marker::PhantomData;

// A bare-bones complex number, so we pull in no dependencies.
#[derive(Clone, Copy, Debug)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub fn new(re: f64, im: f64) -> Self {
        Complex { re, im }
    }
    fn add(self, o: Complex) -> Complex {
        Complex::new(self.re + o.re, self.im + o.im)
    }
    fn sub(self, o: Complex) -> Complex {
        Complex::new(self.re - o.re, self.im - o.im)
    }
    fn mul(self, o: Complex) -> Complex {
        Complex::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    // e^(i*theta), a point on the unit circle.
    fn expi(theta: f64) -> Complex {
        Complex::new(theta.cos(), theta.sin())
    }
}

// Base functor for radix-2 Cooley-Tukey. A recursion tree that either bottoms out
// at a single sample (Leaf) or splits into the even-indexed and odd-indexed
// sub-sequences. Unlike TreeF, the sample sits at the leaves, not the nodes.
enum FftF<R> {
    Leaf(Complex),
    Split(R, R),
}

struct FftFunctor;
impl Functor for FftFunctor {
    type Layer<R> = FftF<R>;
    fn fmap<R, S>(layer: FftF<R>, mut g: impl FnMut(R) -> S) -> FftF<S> {
        match layer {
            FftF::Leaf(c) => FftF::Leaf(c),
            FftF::Split(even, odd) => FftF::Split(g(even), g(odd)),
        }
    }
}

// Recursive O(n log n) FFT; length must be a power of two.
// coalgebra (unfold): a one-element buffer is a Leaf; anything longer splits into
//   its even-indexed and odd-indexed samples.
// algebra (fold): a Leaf is its own one-point transform; a split whose two halves
//   are already transformed is recombined by the butterfly
//       X[k]   = E[k] + w*O[k]
//       X[k+m] = E[k] - w*O[k],   w = e^(-2*pi*i*k/n)
//   where n is recovered from the half-length, so no size needs threading.
pub fn fft(input: Vec<Complex>) -> Vec<Complex> {
    hylo(
        PhantomData::<FftFunctor>,
        &|layer: FftF<Vec<Complex>>| match layer {
            FftF::Leaf(c) => vec![c],
            FftF::Split(even, odd) => {
                let m = even.len();
                let n = 2 * m;
                let mut out = vec![Complex::new(0.0, 0.0); n];
                for k in 0..m {
                    let w = Complex::expi(-2.0 * PI * k as f64 / n as f64);
                    let t = w.mul(odd[k]);
                    out[k] = even[k].add(t);
                    out[k + m] = even[k].sub(t);
                }
                out
            }
        },
        &|buf: Vec<Complex>| {
            if buf.len() <= 1 {
                FftF::Leaf(buf[0])
            } else {
                let even = buf.iter().step_by(2).copied().collect();
                let odd = buf.iter().skip(1).step_by(2).copied().collect();
                FftF::Split(even, odd)
            }
        },
        input,
    )
}
