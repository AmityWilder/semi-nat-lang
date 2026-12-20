#![deny(internal_features)]
#![feature(
    const_trait_impl,
    step_trait,
    const_param_ty_trait,
    const_destruct,
    const_clone,
    const_cmp,
    const_default,
    derive_const,
    const_option_ops,
    // min_adt_const_params,
    unsized_const_params,
    adt_const_params,
    const_ops,
    control_flow_into_value,
    option_into_flat_iter,
    const_try,
    ascii_char,
    const_array,
    const_closures,
    const_iter,
    const_range,
)]

use crate::{lex::tokenize, parse::parse};

mod dict;
mod lex;
mod math;
mod parse;
mod span;
mod ternary;

fn main() {
    println!("input some text:");
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("failed to read");
    #[cfg(all(debug_assertions, true))]
    for token in tokenize(input.chars()) {
        println!("{:?}: {token:?}", &input[token.span.into_bounds()]);
    }
    match parse(tokenize(input.chars())).document() {
        Ok(doc) => println!("I understood: {doc:#?}"),
        Err(e) => panic!("invalid grammar: {e:?}"),
    }
}
