use crate::{circuit::Circuit, gate::AndGate};

fn main() {
    let circuit1 = Circuit::single_gate::<AndGate>();
    let circuit2 = Circuit::single_gate::<AndGate>();
    let circuit3 = Circuit::single_gate::<AndGate>();
    // let circuit12 = Circuit::combine(circuit1, circuit2);
    // let mut circuit123 = Circuit::combine(circuit12, circuit3);
    // circuit123.io_connect(2, 0).unwrap();
    // circuit123.io_connect(2, 1).unwrap();
    // println!("{:#?}", circuit123.compute(&[true, true, true,true]));
    println!("{}", circuit1 != circuit2);
}

mod circuit;
mod gate;
mod utils;