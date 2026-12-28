use crate::{circuit::Circuit, gate::AndGate};

fn main() {
    let circuit1 = Circuit::single_gate::<AndGate>();
    let circuit2 = Circuit::single_gate::<AndGate>();
    let circuit3 = Circuit::single_gate::<AndGate>();
    let circuit12 = Circuit::combine(circuit1, circuit2);
    println!("{}", circuit12 == circuit3);
    let circuit4 = Circuit::single_gate::<AndGate>();
    let mut circuit34 = Circuit::combine(circuit3, circuit4);
    println!("{}", circuit12 == circuit34);
    circuit34.io_reorder(&[1, 0, 3, 2], &[0, 1]).unwrap();
    println!("{}", circuit12 == circuit34);
    circuit34.io_reorder(&[1, 0, 3, 2], &[0, 1]).unwrap();
    println!("{}", circuit12 == circuit34);
}

mod circuit;
mod gate;
mod utils;

#[cfg(test)]
mod test {
    use crate::{circuit::Circuit, gate::AndGate};
    #[test]
    fn io_connect_fails_on_cycle(){
        let circuit1 = Circuit::single_gate::<AndGate>();
        let circuit2 = Circuit::single_gate::<AndGate>();
        let circuit3 = Circuit::single_gate::<AndGate>();
        let circuit12 = Circuit::combine(circuit1, circuit2);
        let mut circuit123 = Circuit::combine(circuit12, circuit3);

        circuit123.io_connect(4, 1).unwrap();
        circuit123.io_connect(2, 0).unwrap();

        // compute 4-way AND
        let result_t = circuit123.compute(&[true,true,true,true]).unwrap();
        let result_f = circuit123.compute(&[true,false,true,true]).unwrap();
        assert!(result_t[0]);
        assert!(!result_f[0]);

        circuit123.io_connect(0, 0).unwrap_err();
    }

    #[test]
    fn test_structural_equality_under_reordering() {
        let circuit1 = Circuit::single_gate::<AndGate>();
        let circuit2 = Circuit::single_gate::<AndGate>();
        let circuit3 = Circuit::single_gate::<AndGate>();
        let circuit12 = Circuit::combine(circuit1, circuit2);
        assert_ne!(circuit12, circuit3);
        let circuit4 = Circuit::single_gate::<AndGate>();
        let mut circuit34 = Circuit::combine(circuit3, circuit4);
        assert_eq!(circuit12, circuit34);
        circuit34.io_reorder(&[1, 0, 3, 2], &[0, 1]).unwrap();
        assert_ne!(circuit12, circuit34);

        circuit34.io_reorder(&[1, 0, 3, 2], &[0, 1]).unwrap();
        assert_eq!(circuit12, circuit34);
    }
}
