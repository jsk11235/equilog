use crate::{circuit::Circuit, gate::AndGate};

fn main() {
    let circuit1 = Circuit::single_gate::<AndGate>();
    let circuit2 = Circuit::single_gate::<AndGate>();
    let mut circuit12 = Circuit::combine(circuit1, circuit2);
    circuit12.io_connect(2, 0);
    println!("{:#?}", circuit12.compute(&[true, true, true]));
}

mod circuit;
mod gate;
