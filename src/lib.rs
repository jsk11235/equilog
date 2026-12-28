mod circuit;
mod equivalence_set;
mod gate;
mod utils;

#[cfg(test)]
mod test {
    use crate::{
        circuit::Circuit,
        equivalence_set::EquivalenceSet,
        gate::Op::{And, Not},
    };
    #[test]
    fn io_connect_fails_on_cycle() {
        let circuit1 = Circuit::single_gate(And);
        let circuit2 = Circuit::single_gate(And);
        let circuit3 = Circuit::single_gate(And);
        let circuit12 = circuit1 + circuit2;
        let mut circuit123 = circuit12 + circuit3;

        circuit123.io_connect(4, 1).unwrap();
        circuit123.io_connect(2, 0).unwrap();

        // compute 4-way AND
        let result_t = circuit123.compute(&[true, true, true, true]).unwrap();
        let result_f = circuit123.compute(&[true, false, true, true]).unwrap();
        assert!(result_t[0]);
        assert!(!result_f[0]);

        circuit123.io_connect(0, 0).unwrap_err();
    }

    #[test]
    fn test_structural_equality_under_reordering() {
        let circuit1 = Circuit::single_gate(And);
        let circuit2 = Circuit::single_gate(And);
        let circuit3 = Circuit::single_gate(And);
        let circuit12 = circuit1 + circuit2;
        assert_ne!(circuit12, circuit3);
        let circuit4 = Circuit::single_gate(And);
        let mut circuit34 = circuit3 + circuit4;
        assert_eq!(circuit12, circuit34);
        circuit34.io_reorder(&[1, 0, 3, 2], &[0, 1]).unwrap();
        assert_ne!(circuit12, circuit34);

        circuit34.io_reorder(&[1, 0, 3, 2], &[0, 1]).unwrap();
        assert_eq!(circuit12, circuit34);
    }

    #[test]
    fn test_double_not() {
        let not1 = Circuit::single_gate(Not);
        let not2 = Circuit::single_gate(Not);
        let mut not_not = not1 + not2;
        not_not.io_connect(0, 1).unwrap();

        let wire = Circuit::single_wire();

        let mut equiv_set = EquivalenceSet::single_circuit(wire);
        equiv_set
            .try_absorb_brute_force(EquivalenceSet::single_circuit(not_not))
            .unwrap();

        equiv_set
            .try_absorb_brute_force(EquivalenceSet::single_circuit(Circuit::single_gate(Not)))
            .unwrap_err();
    }

    #[test]
    fn test_empty_compute(){
        let dead_end = Circuit::dead_end();
        let result = dead_end.compute(&[true]).unwrap();
        assert_eq!(result.len(),0);
    }
}
