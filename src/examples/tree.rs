use crate::fix::{ana, cata, hylo, in_, Fix};
use crate::functor::Functor;
use std::marker::PhantomData;

// One layer of a binary tree.
pub enum TreeF<A, R> {
    LeafF,
    NodeF(A, R, R),
}

pub struct TreeFunctor<A>(PhantomData<A>);

impl<A> Functor for TreeFunctor<A> {
    type Layer<R> = TreeF<A, R>;
    fn fmap<R, S>(layer: TreeF<A, R>, mut g: impl FnMut(R) -> S) -> TreeF<A, S> {
        match layer {
            TreeF::LeafF => TreeF::LeafF,
            TreeF::NodeF(a, l, r) => TreeF::NodeF(a, g(l), g(r)),
        }
    }
}

pub type Tree<A> = Fix<TreeFunctor<A>>;

pub fn leaf<A>() -> Tree<A> {
    in_::<TreeFunctor<A>>(TreeF::LeafF)
}
pub fn node<A>(x: A, l: Tree<A>, r: Tree<A>) -> Tree<A> {
    in_::<TreeFunctor<A>>(TreeF::NodeF(x, l, r))
}

pub fn sum_tree(t: Tree<i32>) -> i32 {
    let alg = |layer: TreeF<i32, i32>| match layer {
        TreeF::LeafF => 0,
        TreeF::NodeF(a, l, r) => a + l + r,
    };
    cata(&alg, t)
}

pub fn count_tree(t: Tree<i32>) -> usize {
    let alg = |layer: TreeF<i32, usize>| match layer {
        TreeF::LeafF => 0,
        TreeF::NodeF(_, l, r) => 1 + l + r,
    };
    cata(&alg, t)
}

pub fn depth_tree(t: Tree<i32>) -> usize {
    let alg = |layer: TreeF<i32, usize>| match layer {
        TreeF::LeafF => 0,
        TreeF::NodeF(_, l, r) => 1 + l.max(r),
    };
    cata(&alg, t)
}

pub fn quicksort<T: PartialOrd>(list: Vec<T>) -> Vec<T> {
    let split = |inp: Vec<T>| {
        let mut inp = inp.into_iter();
        match inp.next() {
            Some(x) => {
                let (l, r) = inp.partition(|y| &x > y);
                TreeF::NodeF(x, l, r)
            }
            None => TreeF::LeafF,
        }
    };
    let merge = |inp: TreeF<T, Vec<T>>| match inp {
        TreeF::LeafF => vec![],
        TreeF::NodeF(x, mut l, mut r) => {
            l.push(x);
            l.append(&mut r);
            l
        }
    };
    hylo(PhantomData::<TreeFunctor<T>>, &merge, &split, list)
}

pub fn quicksort_inp<T: PartialOrd>(list: &mut [T]) {
    fn partition_inp<T: PartialOrd>(s: &mut [T]) -> usize {
        let mut store = 0;
        for j in 1..s.len() {
            if s[j] < s[0] {
                store += 1;
                s.swap(store, j);
            }
        }
        s.swap(0, store);
        store
    }

    ana(
        PhantomData::<TreeFunctor<()>>,
        &|s: &mut [T]| {
            if s.len() < 2 {
                TreeF::LeafF
            } else {
                let p = partition_inp(s);
                let (left, rest) = s.split_at_mut(p);
                let (_pivot, right) = rest.split_first_mut().unwrap();
                TreeF::NodeF((), left, right)
            }
        },
        list,
    );
}
