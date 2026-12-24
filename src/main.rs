use crate::{circuit::Circuit, gate::AndGate};

fn main() {
    let circuit1 = Circuit::single_gate::<AndGate>();
    let circuit2 = Circuit::single_gate::<AndGate>();
    let circuit12 = Circuit::combine(circuit1, circuit2);
    println!("{:#?}", circuit12.compute(&[true,false,true,true]));
}

mod circuit;
mod gate;