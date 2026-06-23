// Recursion schemes in Rust. functor: the abstraction. fix: cata/ana/hylo.
// iter: tail recursion. list/tree/nat: the classic instances. search and fft
// are just algorithms written as (co)algebras.
#![allow(dead_code)]

mod examples;
mod fix;
mod functor;
mod iter;

use examples::fft::{fft, Complex};
use examples::list::{cons, nil, sum_list};
use examples::nat::{succ, to_int, zero};
use examples::search::binary_search;
use examples::tree::{count_tree, leaf, node, quicksort_inp, sum_tree};

fn main() {
    let xs = cons(1, cons(2, cons(3, nil())));
    println!("sum_list [1,2,3] = {}", sum_list(xs));

    let t = node(
        1,
        node(2, leaf(), leaf()),
        node(3, leaf(), node(4, leaf(), leaf())),
    );
    println!("sum_tree = {}", sum_tree(t));

    let t = node(
        1,
        node(2, leaf(), leaf()),
        node(3, leaf(), node(4, leaf(), leaf())),
    );
    println!("count_tree = {}", count_tree(t));

    let three = succ(succ(succ(zero())));
    println!("to_int (S S S Z) = {}", to_int(three));

    let mut list = vec![99i32, 88, 12, 45968, 3, -2];
    quicksort_inp(&mut list);
    println!("Sorted: {:?}", list);

    // list is now sorted: [-2, 3, 12, 88, 99, 45968]
    println!("binary_search 88 = {:?}", binary_search(&list, 88));
    println!("binary_search -2 = {:?}", binary_search(&list, -2));
    println!("binary_search 45968 = {:?}", binary_search(&list, 45968));
    println!("binary_search 7 = {:?}", binary_search(&list, 7));

    // FFT of [1, 2, 3, 4] is [10, -2+2i, -2, -2-2i].
    let signal: Vec<Complex> = [1.0, 2.0, 3.0, 4.0]
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();
    let spectrum: Vec<(f64, f64)> = fft(signal)
        .iter()
        .map(|c| ((c.re * 1e6).round() / 1e6, (c.im * 1e6).round() / 1e6))
        .collect();
    println!("fft [1,2,3,4] = {:?}", spectrum);
}
