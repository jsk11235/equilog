mod circuit;
mod equivalence_set;
mod gate;
mod utils;
mod proof;

#[cfg(test)]
mod test {
    use crate::{
        circuit::Circuit,
        equivalence_set::EquivalenceSet,
        gate::Op::{And, Not},
        proof::{Instruction::*, Proof},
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
    fn test_empty_compute() {
        let dead_end = Circuit::dead_end();
        let result = dead_end.compute(&[true]).unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn three_nots_equals_fanout_and_not() {
        // We prove that a chain of 3 nots is the same as an and gate
        // connected at both inputs feeding into a not

        let not1 = Circuit::single_gate(Not);
        let not2 = Circuit::single_gate(Not);
        let mut not_not = not1 + not2;
        not_not.io_connect(0, 1).unwrap();

        let mut fanout_to_and = Circuit::fanout(2) + Circuit::single_gate(And);
        fanout_to_and.io_connect(2, 1).unwrap();
        fanout_to_and.io_connect(1, 0).unwrap();

        let wire = Circuit::single_wire();

        let equal_to_not_not = EquivalenceSet::single_circuit(not_not);
        let equal_to_fanout_and = EquivalenceSet::single_circuit(fanout_to_and);
        let mut equal_to_wire = EquivalenceSet::single_circuit(wire);
        equal_to_wire
            .try_absorb_brute_force(equal_to_not_not)
            .unwrap();
        equal_to_wire
            .try_absorb_brute_force(equal_to_fanout_and)
            .unwrap();

        let equal_to_not = EquivalenceSet::single_circuit(Circuit::single_gate(Not));

        let mut equal_to_not_plus_wire =
            EquivalenceSet::from_addition(&equal_to_wire, &equal_to_not, vec![(1, 0), (2, 0)])
                .unwrap();
        equal_to_not_plus_wire.io_connect(1, 0).unwrap();
        let equal_to_not_attached_to_wire = equal_to_not_plus_wire;

        let mut not_not_not =
            Circuit::single_gate(Not) + Circuit::single_gate(Not) + Circuit::single_gate(Not);
        not_not_not.io_connect(2, 1).unwrap();
        not_not_not.io_connect(1, 0).unwrap();

        let equal_to_not_not_not = EquivalenceSet::single_circuit(not_not_not);

        let mut fanout_and_not =
            Circuit::fanout(2) + Circuit::single_gate(And) + Circuit::single_gate(Not);
        fanout_and_not.io_connect(3, 2).unwrap();
        fanout_and_not.io_connect(2, 1).unwrap();
        fanout_and_not.io_connect(1, 0).unwrap();

        let mut equal_to_fanout_and_not = EquivalenceSet::single_circuit(fanout_and_not);

        println!("constructed eqset{:?}",equal_to_not_attached_to_wire);


        equal_to_fanout_and_not.try_absorb_structural_eq(equal_to_not_attached_to_wire, (0,1)).unwrap();
        equal_to_fanout_and_not.try_absorb_structural_eq(equal_to_not_not_not, (1,0)).unwrap();

    }

    #[test]
    fn three_nots_equals_fanout_and_not_with_proof() {
        let mut not_not_not =
            Circuit::single_gate(Not) + Circuit::single_gate(Not) + Circuit::single_gate(Not);
        not_not_not.io_connect(2, 1).unwrap();
        not_not_not.io_connect(1, 0).unwrap();

        let mut fanout_and_not =
            Circuit::fanout(2) + Circuit::single_gate(And) + Circuit::single_gate(Not);
        fanout_and_not.io_connect(3, 2).unwrap();
        fanout_and_not.io_connect(2, 1).unwrap();
        fanout_and_not.io_connect(1, 0).unwrap();

        let proof = Proof {
            instructions: vec![
                NewEqSetSingleGateCircuit(Not), // 0: NOT
                NewEqSetFromAdd(0, 0, vec![(0, 0)]), // 1: double NOT
                EqSetIOConnect(1, 0, 1),
                NewEqSetFanOutCircuit(2), // 2: fanout
                NewEqSetSingleGateCircuit(And), // 3: AND
                NewEqSetFromAdd(2, 3, vec![(0, 0)]), // 4: fanout into AND
                EqSetIOConnect(4, 2, 1),
                EqSetIOConnect(4, 1, 0),
                NewEqSetFanOutCircuit(1), // 5: wire = double NOT = fanout into AND
                EqSetAbsorbBruteForce(5, 1),
                EqSetAbsorbBruteForce(5, 4),
                NewEqSetFromAdd(5, 0, vec![(1, 0), (2, 0)]), // 6: append NOT to both
                EqSetIOConnect(6, 1, 0),
                NewEqSetFromAdd(1, 0, vec![(0, 0)]), // 7: triple NOT
                EqSetIOConnect(7, 1, 0),
                NewEqSetFromAdd(4, 0, vec![(0, 0)]), // 8: fanout into AND into NOT
                EqSetIOConnect(8, 1, 0),
                EqSetAbsorbStructural(8, 6, (0, 1)),
                EqSetAbsorbStructural(8, 7, (1, 0)),
            ],
            eqset_idx: 8,
            left_circuit_idx: 1,
            right_circuit_idx: 0,
        };

        proof.verify_eq(not_not_not, fanout_and_not).unwrap();
    }
}
