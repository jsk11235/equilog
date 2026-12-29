use crate::gate::Op;

pub enum Instruction{
    NewCircuitSingleGate(Op), // args: (gate_op)
    NewCircuitFanOut(usize), // args: (fan_out)
    NewCircuitFromCopy(usize), // args: (original_circuit_idx)
    NewCircuitFromAdd(usize,usize), // args: (left_circuit_idx, right_circuit_idx)
    CircuitIOConnect(usize, usize, usize), // args: (circuit_idx, input, output)
    CircuitIOReorder(usize, Vec<usize>, Vec<usize>), // args: (circuit_idx, old_to_new_inputs, old_to_new_outputs)
    NewEqSetSingleCircuit(usize), // args: (circuit_idx)
    NewEqSetFromCopy(usize), // args: (original_eqset_idx)
    NewEqSetFromAdd(usize, usize, Vec<(usize,usize)>), // args: (left_eqset_idx, right_eqset_idx, index_pairs_to_add)
    EqSetIOConnect(usize, usize, usize), // args: (eqset_idx, input, output)
    EqSetIOReorder(usize, Vec<usize>, Vec<usize>), // args: (eqset_idx, old_to_new_inputs, old_to_new_outputs)
    EqSetAbsorbBruteForce(usize, usize), // args: (absorber_idx, absorbee_idx)
    EqSetAbsorbStructural(usize, usize), // args: (absorber_idx, absorbee_idx)
}

pub struct Proof{
    pub instructions: Vec<Instruction>
}